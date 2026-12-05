use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, REFERER, USER_AGENT};
use std::str::FromStr;
use std::time::Duration;
use url::Url;

#[derive(Clone)]
pub struct FetchContext {
    pub client: reqwest::Client,
    pub referer: Option<String>,
    pub user_agent: String,
}

impl FetchContext {
    pub fn new(referer: Option<String>, user_agent: Option<String>) -> Result<Self> {
        let ua = user_agent.unwrap_or_else(|| {
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string()
        });
        let client = reqwest::Client::builder()
            .user_agent(&ua)
            .redirect(reqwest::redirect::Policy::limited(10))
            .connect_timeout(Duration::from_secs(30))
            .timeout(Duration::from_secs(180))
            .build()
            .context("build HTTP client")?;
        Ok(Self {
            client,
            referer,
            user_agent: ua,
        })
    }

    /// Referer + Origin from the media page.
    pub fn headers_for_page_asset(&self, page_url: &str) -> HeaderMap {
        let mut map = HeaderMap::new();
        map.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.user_agent).unwrap_or(HeaderValue::from_static("reelsluice")),
        );
        if let Ok(v) = HeaderValue::from_str(page_url) {
            map.insert(REFERER, v);
        }
        if let Ok(page) = Url::parse(page_url) {
            if let Some(host) = page.host_str() {
                let origin = format!("{}://{}", page.scheme(), host);
                if let Ok(name) = HeaderName::from_str("Origin") {
                    if let Ok(v) = HeaderValue::from_str(&origin) {
                        map.insert(name, v);
                    }
                }
            }
        }
        map
    }

    pub fn headers_for(&self, target: &Url) -> HeaderMap {
        let mut map = HeaderMap::new();
        map.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.user_agent).unwrap_or(HeaderValue::from_static("reelsluice")),
        );
        if let Some(ref referer) = self.referer {
            if let Ok(v) = HeaderValue::from_str(referer) {
                map.insert(REFERER, v);
            }
        }
        if let Some(host) = target.host_str() {
            if let Ok(name) = HeaderName::from_str("Origin") {
                let scheme = target.scheme();
                if let Ok(v) = HeaderValue::from_str(&format!("{}://{}", scheme, host)) {
                    map.insert(name, v);
                }
            }
        }
        map
    }

    pub async fn get_text(&self, url: &str) -> Result<String> {
        let parsed = Url::parse(url).context("parse URL")?;
        let resp = self
            .client
            .get(url)
            .headers(self.headers_for(&parsed))
            .send()
            .await
            .context("GET request")?
            .error_for_status()
            .context("HTTP error status")?;
        resp.text().await.context("read response body")
    }

    pub async fn get_bytes(&self, url: &str) -> Result<Vec<u8>> {
        self.get_bytes_with_referer(url, None).await
    }

    /// Optional per-request referer (e.g. episode page for CDN images).
    pub async fn get_bytes_with_referer(
        &self,
        url: &str,
        referer: Option<&str>,
    ) -> Result<Vec<u8>> {
        let parsed = Url::parse(url).context("parse URL")?;
        let headers = if let Some(r) = referer {
            self.headers_for_page_asset(r)
        } else {
            self.headers_for(&parsed)
        };
        let resp = self
            .client
            .get(url)
            .headers(headers)
            .send()
            .await
            .context("GET request")?
            .error_for_status()
            .context("HTTP error status")?;
        resp.bytes().await.context("read response body").map(|b| b.to_vec())
    }
}
