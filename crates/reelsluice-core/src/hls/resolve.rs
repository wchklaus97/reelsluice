use anyhow::{anyhow, Context, Result};
use regex::Regex;
use url::Url;

#[derive(Debug, Clone)]
pub struct FetchContext {
    pub user_agent: String,
    pub referer: Option<String>,
    pub cookie: Option<String>,
}

impl FetchContext {
    pub fn header_args(&self) -> Vec<String> {
        let mut headers = String::new();
        if let Some(r) = &self.referer {
            headers.push_str(&format!("Referer: {r}\r\n"));
            if let Ok(u) = Url::parse(r) {
                if let Some(host) = u.host_str() {
                    headers.push_str(&format!("Origin: {}://{}\r\n", u.scheme(), host));
                }
            }
        }
        if let Some(c) = &self.cookie {
            headers.push_str(&format!("Cookie: {c}\r\n"));
        }
        let mut args = vec!["-user_agent".to_string(), self.user_agent.clone()];
        if !headers.is_empty() {
            args.push("-headers".to_string());
            args.push(headers);
        }
        args
    }
}

pub fn resolve_playlist_url(input: &str, ctx: &FetchContext) -> Result<String> {
    if looks_like_m3u8(input) {
        return Ok(input.to_string());
    }
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()?;
    let mut req = client.get(input).header("User-Agent", &ctx.user_agent);
    if let Some(r) = &ctx.referer {
        req = req.header("Referer", r);
    }
    if let Some(c) = &ctx.cookie {
        req = req.header("Cookie", c);
    }
    let resp = req.send().with_context(|| format!("GET {}", input))?;
    let html = resp.text().with_context(|| format!("read body {}", input))?;
    extract_m3u8_from_html(&html)
}

pub(crate) fn extract_m3u8_from_html(html: &str) -> Result<String> {
    let re =
        Regex::new(r#"(https?://[^"'\s<>]+\.m3u8(?:\?[^"'\s<>]*)?)"#).context("m3u8 regex")?;
    let mut urls: Vec<String> = re
        .captures_iter(html)
        .map(|c| decode_html_entities(&c[1]))
        .collect();
    if urls.is_empty() {
        let re2 = Regex::new(r#"(https?://[^"'\s<>]+/playlist[^"'\s<>]*\.m3u8)"#)?;
        urls = re2
            .captures_iter(html)
            .map(|c| decode_html_entities(&c[1]))
            .collect();
    }
    urls.into_iter()
        .next()
        .ok_or_else(|| anyhow!("no .m3u8 URL found in page HTML"))
}

pub fn looks_like_m3u8(s: &str) -> bool {
    s.contains(".m3u8")
}

pub(crate) fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("\\u0026", "&")
        .replace("\u{0026}", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_like_m3u8_detects_playlists() {
        assert!(looks_like_m3u8("https://cdn.example.com/live/master.m3u8"));
        assert!(looks_like_m3u8(
            "https://cdn.example.com/video/index.m3u8?token=abc&exp=123"
        ));
        assert!(!looks_like_m3u8("https://example.com/watch/episode-1"));
    }

    #[test]
    fn resolve_playlist_url_short_circuits_direct_m3u8() {
        let ctx = FetchContext {
            user_agent: "test-agent".to_string(),
            referer: None,
            cookie: None,
        };
        let url = "https://cdn.example.com/hls/master.m3u8?sig=1";
        assert_eq!(resolve_playlist_url(url, &ctx).unwrap(), url);
    }

    #[test]
    fn extract_m3u8_from_html_finds_and_decodes_url() {
        let html = r#"
            <html><body>
            <script>
            var cfg = { src: "https://cdn.example.com/stream/index.m3u8?a=1&amp;b=2\u0026c=3" };
            </script>
            </body></html>
        "#;
        let found = extract_m3u8_from_html(html).unwrap();
        assert_eq!(
            found,
            "https://cdn.example.com/stream/index.m3u8?a=1&b=2&c=3"
        );
    }

    #[test]
    fn extract_m3u8_from_html_errors_when_absent() {
        let html = "<html><body><p>No stream here</p></body></html>";
        assert!(extract_m3u8_from_html(html).is_err());
    }

    #[test]
    fn fetch_context_header_args_formats_referer_origin_and_cookie() {
        let ctx = FetchContext {
            user_agent: "CustomUA/1.0".to_string(),
            referer: Some("https://watch.example.com/video/9".to_string()),
            cookie: Some("sid=xyz".to_string()),
        };
        let args = ctx.header_args();
        assert_eq!(args[0], "-user_agent");
        assert_eq!(args[1], "CustomUA/1.0");
        assert_eq!(args[2], "-headers");
        assert!(args[3].contains("Referer: https://watch.example.com/video/9\r\n"));
        assert!(args[3].contains("Origin: https://watch.example.com\r\n"));
        assert!(args[3].contains("Cookie: sid=xyz\r\n"));

        let bare = FetchContext {
            user_agent: "BareUA".to_string(),
            referer: None,
            cookie: None,
        };
        assert_eq!(bare.header_args(), vec!["-user_agent", "BareUA"]);
    }
}
