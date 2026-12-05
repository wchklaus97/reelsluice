use anyhow::{anyhow, Context, Result};
use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use m3u8_rs::{parse_playlist_res, MediaPlaylist, MasterPlaylist, Playlist};
use serde::Deserialize;
use std::sync::Arc;
use url::Url;

use crate::hls::FetchContext;

#[derive(Clone)]
pub struct ProxyState {
    pub ctx: FetchContext,
    pub bind: String,
    pub client: reqwest::Client,
}

#[derive(Deserialize)]
pub struct PlaylistQuery {
    url: String,
}

#[derive(Deserialize)]
pub struct SegmentQuery {
    u: String,
}

pub fn router(state: Arc<ProxyState>) -> Router {
    Router::new()
        .route("/playlist.m3u8", get(playlist_handler))
        .route("/seg/{*path}", get(segment_handler))
        .with_state(state)
}

pub async fn serve(state: ProxyState) -> Result<()> {
    let bind = state.bind.clone();
    let app = router(Arc::new(state));
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .with_context(|| format!("bind {}", bind))?;
    println!("HLS proxy listening on http://{}", bind);
    println!("playlist URL: http://{}/playlist.m3u8?url=<origin-m3u8>", bind);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn playlist_handler(
    State(state): State<Arc<ProxyState>>,
    Query(q): Query<PlaylistQuery>,
) -> Result<Response, AppError> {
    let origin = Url::parse(&q.url).map_err(|e| AppError::bad_request(e.to_string()))?;
    let body = fetch_text(&state, &q.url).await?;
    let rewritten = rewrite_playlist(&state, &origin, &body)?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/vnd.apple.mpegurl")],
        rewritten,
    )
        .into_response())
}

async fn segment_handler(
    State(state): State<Arc<ProxyState>>,
    Query(q): Query<SegmentQuery>,
) -> Result<Response, AppError> {
    let bytes = fetch_bytes(&state, &q.u).await?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/octet-stream")],
        bytes,
    )
        .into_response())
}

fn rewrite_playlist(state: &ProxyState, base: &Url, raw: &str) -> Result<String> {
    let playlist = parse_playlist_res(raw.as_bytes())
        .map_err(|e| anyhow!("parse m3u8: {:?}", e))?;
    match playlist {
        Playlist::MasterPlaylist(master) => rewrite_master(state, base, master),
        Playlist::MediaPlaylist(media) => rewrite_media(state, base, media),
    }
}

fn rewrite_master(state: &ProxyState, base: &Url, mut master: MasterPlaylist) -> Result<String> {
    for variant in &mut master.variants {
        let abs = resolve_uri(base, &variant.uri)?;
        variant.uri = proxy_playlist_url(state, &abs)?;
    }
    playlist_to_string(&Playlist::MasterPlaylist(master))
}

fn rewrite_media(state: &ProxyState, base: &Url, mut media: MediaPlaylist) -> Result<String> {
    for segment in &mut media.segments {
        let abs = resolve_uri(base, &segment.uri)?;
        segment.uri = proxy_segment_url(state, &abs);
    }
    playlist_to_string(&Playlist::MediaPlaylist(media))
}

fn playlist_to_string(playlist: &Playlist) -> Result<String> {
    let mut buf = Vec::new();
    playlist
        .write_to(&mut buf)
        .map_err(|e| anyhow!("write m3u8: {}", e))?;
    Ok(String::from_utf8(buf)?)
}

fn proxy_playlist_url(state: &ProxyState, abs: &Url) -> Result<String> {
    Ok(format!(
        "http://{}/playlist.m3u8?url={}",
        state.bind,
        urlencoding::encode(abs.as_str())
    ))
}

fn proxy_segment_url(state: &ProxyState, abs: &Url) -> String {
    let ext = segment_ext(abs.as_str());
    format!(
        "http://{}/seg/s.{}?u={}",
        state.bind,
        ext,
        urlencoding::encode(abs.as_str())
    )
}

fn segment_ext(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let ext = path.rsplit('.').next().unwrap_or("ts");
    match ext {
        "ts" | "m4s" | "mp4" | "aac" | "m3u8" | "key" => ext.to_string(),
        _ => "ts".to_string(),
    }
}

fn resolve_uri(base: &Url, uri: &str) -> Result<Url> {
    Url::parse(uri)
        .or_else(|_| base.join(uri))
        .map_err(|e| anyhow!("resolve uri {} against {}: {}", uri, base, e))
}

async fn fetch_text(state: &Arc<ProxyState>, url: &str) -> Result<String> {
    let resp = build_request(state, url)
        .send()
        .await
        .context("fetch playlist")?
        .error_for_status()
        .context("playlist status")?
        .text()
        .await
        .context("playlist body")?;
    Ok(resp)
}

async fn fetch_bytes(state: &Arc<ProxyState>, url: &str) -> Result<Vec<u8>> {
    let resp = build_request(state, url)
        .send()
        .await
        .context("fetch segment")?
        .error_for_status()
        .context("segment status")?
        .bytes()
        .await
        .context("segment body")?;
    Ok(resp.to_vec())
}

fn build_request(state: &Arc<ProxyState>, url: &str) -> reqwest::RequestBuilder {
    let mut req = state
        .client
        .get(url)
        .header(header::USER_AGENT, &state.ctx.user_agent);
    if let Some(r) = &state.ctx.referer {
        req = req.header(header::REFERER, r);
    }
    if let Some(c) = &state.ctx.cookie {
        req = req.header(header::COOKIE, c);
    }
    req
}

pub struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn bad_request(msg: String) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: msg,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.status,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            self.message,
        )
            .into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(value: anyhow::Error) -> Self {
        Self {
            status: StatusCode::BAD_GATEWAY,
            message: value.to_string(),
        }
    }
}
