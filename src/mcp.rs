//! Minimal MCP server (JSON-RPC over stdio) for Cursor agents.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

use reelsluice_core::hls::{self, FetchContext};
use reelsluice_core::ingest::find_manifest_entry;

const DEFAULT_UA: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const TOOLS: &[(&str, &str)] = &[
    (
        "capture_hls",
        "Resolve or download HLS from a watch page or m3u8 URL (url, referer?, output?, resolve_only?)",
    ),
    (
        "proxy_status",
        "Check if the ReelSluice HLS reverse proxy is reachable (bind?, default 127.0.0.1:3033)",
    ),
    (
        "get_manifest",
        "Read manifest.jsonl row or ContentManifest JSON (catalog_root, content_id?, asset_id?)",
    ),
];

pub fn run_stdio() -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line.context("read stdin")?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: RpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let err = rpc_error(None, -32700, &format!("parse error: {e}"));
                writeln!(stdout, "{}", serde_json::to_string(&err)?)?;
                stdout.flush()?;
                continue;
            }
        };
        if req.method.starts_with("notifications/") {
            continue;
        }
        let resp = handle_request(&req)?;
        if let Some(resp) = resp {
            writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct RpcRequest {
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcErrorObj>,
}

#[derive(Debug, Serialize)]
struct RpcErrorObj {
    code: i32,
    message: String,
}

fn rpc_ok(id: Option<Value>, result: Value) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        id: id.unwrap_or(Value::Null),
        result: Some(result),
        error: None,
    }
}

fn rpc_error(id: Option<Value>, code: i32, message: &str) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        id: id.unwrap_or(Value::Null),
        result: None,
        error: Some(RpcErrorObj {
            code,
            message: message.to_string(),
        }),
    }
}

fn handle_request(req: &RpcRequest) -> Result<Option<RpcResponse>> {
    let id = req.id.clone();
    if req.id.is_none() {
        return Ok(None);
    }
    let result = match req.method.as_str() {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "reelsluice", "version": env!("CARGO_PKG_VERSION") }
        }),
        "tools/list" => json!({
            "tools": TOOLS.iter().map(|(name, desc)| json!({
                "name": name,
                "description": desc,
                "inputSchema": tool_schema(name)
            })).collect::<Vec<_>>()
        }),
        "tools/call" => match tool_call(&req.params) {
            Ok(content) => json!({
                "content": [{ "type": "text", "text": content }],
                "isError": false
            }),
            Err(e) => json!({
                "content": [{ "type": "text", "text": e.to_string() }],
                "isError": true
            }),
        },
        "ping" => json!({}),
        _ => {
            return Ok(Some(rpc_error(id, -32601, &format!("unknown method: {}", req.method))));
        }
    };
    Ok(Some(rpc_ok(id, result)))
}

fn tool_schema(name: &str) -> Value {
    match name {
        "capture_hls" => json!({
            "type": "object",
            "properties": {
                "url": { "type": "string" },
                "referer": { "type": "string" },
                "output": { "type": "string" },
                "resolve_only": { "type": "boolean" }
            },
            "required": ["url"]
        }),
        "proxy_status" => json!({
            "type": "object",
            "properties": {
                "bind": { "type": "string", "description": "host:port, default 127.0.0.1:3033" }
            }
        }),
        "get_manifest" => json!({
            "type": "object",
            "properties": {
                "catalog_root": { "type": "string" },
                "content_id": { "type": "string" },
                "asset_id": { "type": "string" }
            },
            "required": ["catalog_root"]
        }),
        _ => json!({ "type": "object" }),
    }
}

fn tool_call(params: &Value) -> Result<String> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .context("tools/call missing name")?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    match name {
        "capture_hls" => capture_hls_tool(&args),
        "proxy_status" => proxy_status_tool(&args),
        "get_manifest" => get_manifest_tool(&args),
        _ => anyhow::bail!("unknown tool: {name}"),
    }
}

fn capture_hls_tool(args: &Value) -> Result<String> {
    let url = args
        .get("url")
        .and_then(|v| v.as_str())
        .context("url required")?;
    let referer = args
        .get("referer")
        .and_then(|v| v.as_str())
        .map(String::from);
    let resolve_only = args
        .get("resolve_only")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let referer = referer.or_else(|| {
        if hls::looks_like_m3u8(url) {
            None
        } else {
            Some(url.to_string())
        }
    });
    let ctx = FetchContext {
        user_agent: DEFAULT_UA.to_string(),
        referer,
        cookie: None,
    };
    let playlist = hls::resolve_playlist_url(url, &ctx).context("resolve m3u8")?;
    if resolve_only {
        return Ok(format!("playlist: {playlist}"));
    }
    let out: PathBuf = args
        .get("output")
        .and_then(|v| v.as_str())
        .map(PathBuf::from)
        .unwrap_or_else(|| hls::default_output_path(url));
    let ffmpeg = hls::find_ffmpeg()?;
    hls::hls_to_mp4(&playlist, &out, &ctx, &ffmpeg).context("download HLS")?;
    Ok(format!("saved: {} (playlist: {playlist})", out.display()))
}

fn proxy_status_tool(args: &Value) -> Result<String> {
    let bind = args
        .get("bind")
        .and_then(|v| v.as_str())
        .unwrap_or("127.0.0.1:3033");
    let addr = bind.parse::<std::net::SocketAddr>()
        .or_else(|_| format!("{bind}").parse())
        .with_context(|| format!("invalid bind address: {bind}"))?;
    match TcpStream::connect_timeout(&addr, Duration::from_millis(800)) {
        Ok(_) => Ok(format!(
            "proxy reachable at {bind}. Start with: reelsluice proxy --bind {bind} --referer <origin>"
        )),
        Err(e) => anyhow::bail!(
            "proxy not running at {bind} ({e}). Run: reelsluice proxy --bind {bind} --referer <site-origin>"
        ),
    }
}

fn get_manifest_tool(args: &Value) -> Result<String> {
    let root = args
        .get("catalog_root")
        .and_then(|v| v.as_str())
        .context("catalog_root required")?;
    let content_id = args.get("content_id").and_then(|v| v.as_str());
    let asset_id = args.get("asset_id").and_then(|v| v.as_str());
    let v = find_manifest_entry(PathBuf::from(root).as_path(), content_id, asset_id)?;
    Ok(serde_json::to_string_pretty(&v)?)
}
