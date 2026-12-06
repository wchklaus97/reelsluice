//! Minimal MCP server (JSON-RPC over stdio) for AI agents and MCP hosts.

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
    if let Some(version) = req.jsonrpc.as_deref() {
        if version != "2.0" {
            return Ok(Some(rpc_error(
                id,
                -32600,
                &format!("unsupported jsonrpc version: {version}"),
            )));
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use reelsluice_core::content_manifest::{
        ContentAssets, ContentManifest, ContentProvenance, ContentSource, VideoAsset,
    };
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "reelsluice-mcp-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    fn parse_req(v: Value) -> RpcRequest {
        serde_json::from_value(v).expect("parse RpcRequest")
    }

    #[test]
    fn initialize_returns_server_info_and_capabilities() {
        let req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }));
        let resp = handle_request(&req).unwrap().expect("response expected");
        assert_eq!(resp.jsonrpc, "2.0");
        assert_eq!(resp.id, json!(1));
        assert!(resp.error.is_none());
        let result = resp.result.expect("result expected");
        assert_eq!(result["protocolVersion"], "2024-11-05");
        assert_eq!(result["serverInfo"]["name"], "reelsluice");
        assert_eq!(result["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(result["capabilities"]["tools"].is_object());
    }

    #[test]
    fn tools_list_exposes_all_expected_tools() {
        let req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": "list-1",
            "method": "tools/list"
        }));
        let resp = handle_request(&req).unwrap().expect("response expected");
        assert!(resp.error.is_none());
        let tools = resp.result.unwrap()["tools"]
            .as_array()
            .expect("tools array")
            .clone();
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert_eq!(names, vec!["capture_hls", "proxy_status", "get_manifest"]);
        for tool in &tools {
            assert!(tool["description"].as_str().is_some_and(|d| !d.is_empty()));
            assert_eq!(tool["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn ping_returns_empty_object() {
        let req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": 42,
            "method": "ping"
        }));
        let resp = handle_request(&req).unwrap().expect("response expected");
        assert!(resp.error.is_none());
        assert_eq!(resp.id, json!(42));
        assert_eq!(resp.result, Some(json!({})));
    }

    #[test]
    fn notification_without_id_returns_none() {
        let req = parse_req(json!({
            "jsonrpc": "2.0",
            "method": "ping"
        }));
        let resp = handle_request(&req).unwrap();
        assert!(resp.is_none());
    }

    #[test]
    fn unknown_method_returns_jsonrpc_method_not_found() {
        let req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "nonexistent/method"
        }));
        let resp = handle_request(&req).unwrap().expect("response expected");
        assert!(resp.result.is_none());
        let err = resp.error.expect("error expected");
        assert_eq!(err.code, -32601);
        assert!(err.message.contains("unknown method: nonexistent/method"));
    }

    #[test]
    fn invalid_jsonrpc_version_returns_invalid_request() {
        let req = parse_req(json!({
            "jsonrpc": "1.0",
            "id": 10,
            "method": "ping"
        }));
        let resp = handle_request(&req).unwrap().expect("response expected");
        assert!(resp.result.is_none());
        let err = resp.error.expect("error expected");
        assert_eq!(err.code, -32600);
        assert!(err.message.contains("unsupported jsonrpc version: 1.0"));
    }

    #[test]
    fn tools_call_get_manifest_reads_standalone_and_reports_missing() {
        let dir = unique_temp_dir("get-manifest");
        let manifest = ContentManifest {
            content_id: "sample-clip".to_string(),
            created_at: "2025-01-01T00:00:00Z".to_string(),
            source: ContentSource {
                url: "https://example.com/watch/1".to_string(),
                capture_method: "file_ingest".to_string(),
                referer: Some("https://example.com/".to_string()),
            },
            duration_sec: Some(12.5),
            assets: ContentAssets {
                video: VideoAsset {
                    uri: "/tmp/sample-clip.mp4".to_string(),
                    bytes: 4096,
                    sha256: None,
                    codec: Some("h264".to_string()),
                },
                poster: None,
            },
            provenance: ContentProvenance {
                worker_version: "reelsluice-core 0.1.1".to_string(),
                completed_at: "2025-01-01T00:00:01Z".to_string(),
            },
            series: None,
            policy: None,
        };
        let manifest_path = dir.join("sample-clip.content-manifest.json");
        manifest.write_json(&manifest_path).unwrap();

        let ok_req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "get_manifest",
                "arguments": {
                    "catalog_root": dir.to_string_lossy(),
                    "content_id": "sample-clip"
                }
            }
        }));
        let ok_resp = handle_request(&ok_req).unwrap().expect("response expected");
        let ok_res = ok_resp.result.expect("result expected");
        assert_eq!(ok_res["isError"], false);
        let text = ok_res["content"][0]["text"].as_str().expect("text content");
        let parsed: Value = serde_json::from_str(text).expect("valid JSON manifest text");
        assert_eq!(parsed["content_id"], "sample-clip");
        assert_eq!(parsed["assets"]["video"]["bytes"], 4096);

        let missing_req = parse_req(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "get_manifest",
                "arguments": {
                    "catalog_root": dir.to_string_lossy(),
                    "content_id": "does-not-exist"
                }
            }
        }));
        let missing_resp = handle_request(&missing_req).unwrap().expect("response expected");
        let missing_res = missing_resp.result.expect("result expected");
        assert_eq!(missing_res["isError"], true);

        let _ = fs::remove_dir_all(&dir);
    }
}
