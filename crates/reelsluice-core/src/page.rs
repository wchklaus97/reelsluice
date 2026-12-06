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

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    #[test]
    fn manifest_from_data_uri_decodes_base64_playlist() {
        let playlist = "#EXTM3U\n#EXT-X-TARGETDURATION:10\nseg0.ts\n#EXT-X-ENDLIST\n";
        let encoded = base64::engine::general_purpose::STANDARD.encode(playlist);
        let uri = format!("data:application/x-mpegURL;base64,{encoded}");
        assert_eq!(manifest_from_data_uri(&uri).unwrap(), playlist);
    }

    #[test]
    fn manifest_from_data_uri_rejects_invalid_inputs() {
        assert!(manifest_from_data_uri("data:application/x-mpegURL,not-base64").is_err());
        assert!(manifest_from_data_uri("data:application/x-mpegURL;base64,!!!invalid!!!").is_err());
    }

    #[test]
    fn normalize_candidate_resolves_relative_and_decodes_entities() {
        let base = Url::parse("https://watch.example.com/episodes/1").unwrap();
        assert_eq!(
            normalize_candidate(r#""/hls/master.m3u8?a=1&amp;b=2""#, &base).unwrap(),
            "https://watch.example.com/hls/master.m3u8?a=1&b=2"
        );
        assert_eq!(
            normalize_candidate("https://cdn.example.com/v.m3u8?x=1&amp;y=2", &base).unwrap(),
            "https://cdn.example.com/v.m3u8?x=1&y=2"
        );
        assert_eq!(
            normalize_candidate("data:application/x-mpegURL;base64,QUJD", &base).unwrap(),
            "data:application/x-mpegURL;base64,QUJD"
        );
    }
}
