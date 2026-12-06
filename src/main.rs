mod mcp;

use reelsluice_core::{hls, proxy};
use reelsluice_core::ingest::{ingest_from_file, IngestOptions};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::Arc;

const DEFAULT_UA: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Parser)]
#[command(name = "reelsluice", about = "ReelSluice — resolve m3u8 and download HLS to MP4")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Resolve a watch page or m3u8 URL and download MP4
    Hls {
        /// Watch page URL or direct .m3u8 playlist URL
        url: String,
        /// Output file (default: downloads/open_hls.mp4)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Referer header (defaults to page URL when input is a page)
        #[arg(long)]
        referer: Option<String>,
        /// Cookie header value
        #[arg(long)]
        cookie: Option<String>,
        /// Only print resolved m3u8 URL, do not download
        #[arg(long)]
        resolve_only: bool,
        /// Download via local HLS reverse proxy (rewrites segment URLs)
        #[arg(long)]
        via_proxy: bool,
        /// Proxy bind address (with --via-proxy)
        #[arg(long, default_value = "127.0.0.1:3033")]
        proxy_bind: String,
    },
    /// Run HLS reverse proxy (rewrite m3u8 + segment URLs through this host)
    Proxy {
        /// Local bind address (keep on loopback such as 127.0.0.1:3033)
        #[arg(long, default_value = "127.0.0.1:3033")]
        bind: String,
        /// Referer header forwarded to upstream CDN requests
        #[arg(long)]
        referer: Option<String>,
        /// Cookie header forwarded to upstream CDN requests
        #[arg(long)]
        cookie: Option<String>,
    },
    /// Run MCP server (JSON-RPC over stdio) for AI agents and MCP hosts
    Mcp {
        /// Run JSON-RPC server over stdin/stdout
        #[arg(long)]
        stdio: bool,
    },
    /// Write ContentManifest JSON from a local video file
    Ingest {
        /// Local video file path
        #[arg(long)]
        from_file: PathBuf,
        /// ContentManifest output path (default: alongside video)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Original source URL (default: file://<path>)
        #[arg(long)]
        source_url: Option<String>,
        /// Original Referer header URL
        #[arg(long)]
        referer: Option<String>,
        /// Capture method recorded in manifest source metadata
        #[arg(long, default_value = "file_ingest")]
        capture_method: String,
        /// Optional title recorded in series metadata
        #[arg(long)]
        title: Option<String>,
        /// Optional series identifier recorded in series metadata
        #[arg(long)]
        series_id: Option<String>,
        /// Optional episode number recorded in series metadata
        #[arg(long)]
        episode_num: Option<u32>,
        /// Optional license/policy tag recorded in policy metadata
        #[arg(long)]
        policy_license: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Hls {
            url,
            output,
            referer,
            cookie,
            resolve_only,
            via_proxy,
            proxy_bind,
        } => run_hls(
            &url,
            output,
            referer,
            cookie,
            resolve_only,
            via_proxy,
            &proxy_bind,
        ),
        Commands::Proxy { bind, referer, cookie } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(run_proxy(&bind, referer, cookie))
        }
        Commands::Mcp { stdio } => {
            if !stdio {
                anyhow::bail!("use: reelsluice mcp --stdio");
            }
            mcp::run_stdio()
        }
        Commands::Ingest {
            from_file,
            output,
            source_url,
            referer,
            capture_method,
            title,
            series_id,
            episode_num,
            policy_license,
        } => {
            let manifest = ingest_from_file(IngestOptions {
                input: from_file,
                output,
                source_url,
                referer,
                capture_method,
                title,
                series_id,
                episode_num,
                policy_license,
            })?;
            println!("content_id: {}", manifest.content_id);
            println!("{}", serde_json::to_string_pretty(&manifest)?);
            Ok(())
        }
    }
}

async fn run_proxy(bind: &str, referer: Option<String>, cookie: Option<String>) -> Result<()> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()?;
    let state = proxy::ProxyState {
        ctx: hls::FetchContext {
            user_agent: DEFAULT_UA.to_string(),
            referer,
            cookie,
        },
        bind: bind.to_string(),
        client,
    };
    proxy::serve(state).await
}

fn run_hls(
    url: &str,
    output: Option<PathBuf>,
    referer: Option<String>,
    cookie: Option<String>,
    resolve_only: bool,
    via_proxy: bool,
    proxy_bind: &str,
) -> Result<()> {
    let referer = referer.or_else(|| {
        if hls::looks_like_m3u8(url) {
            None
        } else {
            Some(url.to_string())
        }
    });

    let ctx = hls::FetchContext {
        user_agent: DEFAULT_UA.to_string(),
        referer,
        cookie,
    };

    let playlist = hls::resolve_playlist_url(url, &ctx).context("resolve m3u8")?;
    println!("playlist: {}", playlist);

    if resolve_only {
        return Ok(());
    }

    let out = output.unwrap_or_else(|| hls::default_output_path(url));
    let ffmpeg = hls::find_ffmpeg()?;

    if via_proxy {
        return run_hls_via_proxy(&playlist, &out, &ctx, &ffmpeg, proxy_bind);
    }

    hls::hls_to_mp4(&playlist, &out, &ctx, &ffmpeg).context("download HLS")?;
    println!("saved: {}", out.display());
    Ok(())
}

fn run_hls_via_proxy(
    playlist: &str,
    out: &PathBuf,
    ctx: &hls::FetchContext,
    ffmpeg: &PathBuf,
    proxy_bind: &str,
) -> Result<()> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()?;
    let state = proxy::ProxyState {
        ctx: ctx.clone(),
        bind: proxy_bind.to_string(),
        client,
    };
    let state = Arc::new(state);

    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind(proxy_bind)
            .await
            .with_context(|| format!("bind {}", proxy_bind))?;
        let local = hls::proxy_playlist_url(proxy_bind, playlist);
        println!("local playlist: {}", local);

        let server = tokio::spawn(async move {
            axum::serve(listener, proxy::router(state)).await
        });

        // Proxy headers are applied server-side; ffmpeg only talks to localhost.
        let empty_ctx = hls::FetchContext {
            user_agent: DEFAULT_UA.to_string(),
            referer: None,
            cookie: None,
        };
        hls::hls_to_mp4(&local, out, &empty_ctx, ffmpeg).context("download via proxy")?;
        server.abort();
        println!("saved: {}", out.display());
        Ok(())
    })
}
