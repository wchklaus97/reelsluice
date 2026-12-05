//! ContentManifest (draft v0) — see docs/CONTENT_MANIFEST.md.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentManifest {
    pub content_id: String,
    pub created_at: String,
    pub source: ContentSource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_sec: Option<f64>,
    pub assets: ContentAssets,
    pub provenance: ContentProvenance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<ContentSeries>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<ContentPolicy>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSource {
    pub url: String,
    pub capture_method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentAssets {
    pub video: VideoAsset,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster: Option<ImageAssetRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoAsset {
    pub uri: String,
    pub bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAssetRef {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentProvenance {
    pub worker_version: String,
    pub completed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSeries {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode_num: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentPolicy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

impl ContentManifest {
    pub fn write_json(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).context("serialize ContentManifest")?;
        std::fs::write(path, text).with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }

    pub fn read_json(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("read ContentManifest {}", path.display()))?;
        serde_json::from_str(&text).context("parse ContentManifest JSON")
    }
}

pub fn manifest_json_path_for_video(video: &Path) -> PathBuf {
    video.with_extension("content-manifest.json")
}
