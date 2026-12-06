//! ContentManifest (draft v0) — see docs/content-manifest.md.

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use uuid::Uuid;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("reelsluice-cm-{label}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn manifest_json_path_replaces_extension() {
        let p = manifest_json_path_for_video(Path::new("/tmp/videos/episode01.mp4"));
        assert_eq!(p, PathBuf::from("/tmp/videos/episode01.content-manifest.json"));
    }

    #[test]
    fn manifest_roundtrip_full_and_optional_fields() {
        let dir = temp_dir("roundtrip");
        let full_path = dir.join("nested").join("full.content-manifest.json");
        let full = ContentManifest {
            content_id: "clip-001".to_string(),
            created_at: "2025-05-01T12:00:00Z".to_string(),
            source: ContentSource {
                url: "https://example.com/watch/1".to_string(),
                capture_method: "hls".to_string(),
                referer: Some("https://example.com/".to_string()),
            },
            duration_sec: Some(95.25),
            assets: ContentAssets {
                video: VideoAsset {
                    uri: "/tmp/clip-001.mp4".to_string(),
                    bytes: 123_456,
                    sha256: Some("deadbeef".to_string()),
                    codec: Some("h264".to_string()),
                },
                poster: Some(ImageAssetRef {
                    uri: "/tmp/clip-001.jpg".to_string(),
                    remote_url: Some("https://cdn.example.com/poster.jpg".to_string()),
                    asset_type: Some("poster".to_string()),
                }),
            },
            provenance: ContentProvenance {
                worker_version: "reelsluice-core 0.1.1".to_string(),
                completed_at: "2025-05-01T12:00:05Z".to_string(),
            },
            series: Some(ContentSeries {
                series_id: Some("s-1".to_string()),
                episode_num: Some(3),
                title: Some("Episode 3".to_string()),
            }),
            policy: Some(ContentPolicy {
                license: Some("CC-BY-4.0".to_string()),
            }),
        };

        full.write_json(&full_path).unwrap();
        let loaded = ContentManifest::read_json(&full_path).unwrap();
        assert_eq!(loaded.content_id, "clip-001");
        assert_eq!(loaded.duration_sec, Some(95.25));
        assert_eq!(loaded.assets.video.bytes, 123_456);
        assert_eq!(
            loaded.assets.poster.as_ref().and_then(|p| p.asset_type.as_deref()),
            Some("poster")
        );
        assert_eq!(
            loaded.series.as_ref().and_then(|s| s.episode_num),
            Some(3)
        );
        assert_eq!(
            loaded.policy.as_ref().and_then(|p| p.license.as_deref()),
            Some("CC-BY-4.0")
        );

        let minimal = ContentManifest {
            content_id: "clip-min".to_string(),
            created_at: "2025-05-01T12:00:00Z".to_string(),
            source: ContentSource {
                url: "file:///tmp/min.mp4".to_string(),
                capture_method: "file_ingest".to_string(),
                referer: None,
            },
            duration_sec: None,
            assets: ContentAssets {
                video: VideoAsset {
                    uri: "/tmp/min.mp4".to_string(),
                    bytes: 42,
                    sha256: None,
                    codec: None,
                },
                poster: None,
            },
            provenance: ContentProvenance {
                worker_version: "reelsluice-core 0.1.1".to_string(),
                completed_at: "2025-05-01T12:00:01Z".to_string(),
            },
            series: None,
            policy: None,
        };
        let raw = serde_json::to_value(&minimal).unwrap();
        assert!(raw.get("duration_sec").is_none());
        assert!(raw.get("series").is_none());
        assert!(raw.get("policy").is_none());
        assert!(raw["source"].get("referer").is_none());
        assert!(raw["assets"].get("poster").is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
