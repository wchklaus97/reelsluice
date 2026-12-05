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
    let re =
        Regex::new(r#"(https?://[^"'\s<>]+\.m3u8(?:\?[^"'\s<>]*)?)"#).context("m3u8 regex")?;
    let mut urls: Vec<String> = re
        .captures_iter(&html)
        .map(|c| decode_html_entities(&c[1]))
        .collect();
    if urls.is_empty() {
        let re2 = Regex::new(r#"(https?://[^"'\s<>]+/playlist[^"'\s<>]*\.m3u8)"#)?;
        urls = re2
            .captures_iter(&html)
            .map(|c| decode_html_entities(&c[1]))
            .collect();
    }
  urls
        .into_iter()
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
