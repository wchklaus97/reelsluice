use anyhow::{Context, Result};
use regex::Regex;
use url::Url;

use crate::fetch::FetchContext;

/// Pull the first usable HLS playlist URL from a watch page HTML.
pub async fn discover_m3u8_from_page(page_url: &str, ctx: &FetchContext) -> Result<String> {
    let html = ctx.get_text(page_url).await.context("fetch page")?;
    let base = Url::parse(page_url).context("parse page URL")?;

    let patterns = [
        r#"https?://[^"'\s<>]+\.m3u8[^"'\s<>]*"#,
        r#"data:application/x-mpegURL[^"']+"#,
        r#"data:application/vnd\.apple\.mpegurl[^"']+"#,
    ];

    for pat in patterns {
        let re = Regex::new(pat).context("regex")?;
        for m in re.find_iter(&html) {
            let raw = m.as_str();
            let candidate = normalize_candidate(raw, &base)?;
            if candidate.contains(".m3u8") || candidate.starts_with("data:") {
                return Ok(candidate);
            }
        }
    }

    anyhow::bail!("no .m3u8 URL found in page HTML");
}

fn normalize_candidate(raw: &str, base: &Url) -> Result<String> {
    let trimmed = decode_html_entities(
        raw.trim_matches(|c| c == '"' || c == '\'' || c == '\\'),
    );
    if trimmed.starts_with("data:") {
        return Ok(trimmed.to_string());
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Ok(trimmed.to_string());
    }
    base.join(&trimmed)
        .map(|u| u.to_string())
        .context("resolve relative m3u8 URL")
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

/// If the playlist is inline base64 (`data:application/x-mpegURL;base64,...`), decode to text.
pub fn manifest_from_data_uri(data_uri: &str) -> Result<String> {
    let prefix = "base64,";
    let idx = data_uri
        .find(prefix)
        .context("data URI missing base64 payload")?;
    let b64 = data_uri[idx + prefix.len()..].trim();
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .context("decode base64 manifest")?;
    String::from_utf8(bytes).context("manifest is not UTF-8")
}
