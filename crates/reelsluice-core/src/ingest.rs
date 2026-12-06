//! Local file → ContentManifest (ingest local videos into manifest catalogs).

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::content_manifest::{
    manifest_json_path_for_video, ContentAssets, ContentManifest, ContentPolicy, ContentProvenance,
    ContentSource, VideoAsset,
};

pub struct IngestOptions {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub source_url: Option<String>,
    pub referer: Option<String>,
    pub capture_method: String,
    pub title: Option<String>,
    pub series_id: Option<String>,
    pub episode_num: Option<u32>,
    pub policy_license: Option<String>,
}

pub fn ingest_from_file(opts: IngestOptions) -> Result<ContentManifest> {
    let input = opts
        .input
        .canonicalize()
        .with_context(|| format!("input file {}", opts.input.display()))?;
    if !input.is_file() {
        bail!("input is not a file: {}", input.display());
    }

    let bytes = std::fs::metadata(&input)
        .with_context(|| format!("stat {}", input.display()))?
        .len();

    let content_id = format!("ingest-{}", Uuid::new_v4());
    let source_url = opts
        .source_url
        .unwrap_or_else(|| format!("file://{}", input.display()));

    let mut manifest = ContentManifest {
        content_id: content_id.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        source: ContentSource {
            url: source_url,
            capture_method: opts.capture_method,
            referer: opts.referer,
        },
        duration_sec: None,
        assets: ContentAssets {
            video: VideoAsset {
                uri: input.display().to_string(),
                bytes,
                sha256: None,
                codec: None,
            },
            poster: None,
        },
        provenance: ContentProvenance {
            worker_version: format!("reelsluice-core {}", env!("CARGO_PKG_VERSION")),
            completed_at: chrono::Utc::now().to_rfc3339(),
        },
        series: None,
        policy: opts.policy_license.map(|license| ContentPolicy {
            license: Some(license),
        }),
    };

    if opts.title.is_some() || opts.series_id.is_some() || opts.episode_num.is_some() {
        manifest.series = Some(crate::content_manifest::ContentSeries {
            series_id: opts.series_id,
            episode_num: opts.episode_num,
            title: opts.title,
        });
    }

    let out = opts
        .output
        .unwrap_or_else(|| manifest_json_path_for_video(&input));
    manifest.write_json(&out)?;
    Ok(manifest)
}

pub fn find_manifest_entry(
    catalog_root: &Path,
    content_id: Option<&str>,
    asset_id: Option<&str>,
) -> Result<serde_json::Value> {
    let manifest_path = catalog_root.join("meta").join("manifest.jsonl");
    if manifest_path.is_file() {
        return find_jsonl_row(&manifest_path, content_id, asset_id);
    }
    if let Some(id) = content_id {
        let cm = catalog_root.join(format!("{}.content-manifest.json", id));
        if cm.is_file() {
            let m = ContentManifest::read_json(&cm)?;
            return Ok(serde_json::to_value(m)?);
        }
        let cm2 = catalog_root.join(format!("{}.json", id));
        if cm2.is_file() {
            let text = std::fs::read_to_string(&cm2)?;
            return serde_json::from_str(&text).context("parse manifest json");
        }
    }
    bail!(
        "no manifest at {} (pass content_id or asset_id)",
        manifest_path.display()
    );
}

fn find_jsonl_row(
    path: &Path,
    content_id: Option<&str>,
    asset_id: Option<&str>,
) -> Result<serde_json::Value> {
    use std::io::{BufRead, BufReader};
    let needle_c = content_id.map(|s| s.to_string());
    let needle_a = asset_id.map(|s| s.to_string());
    let file = std::fs::File::open(path)?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(trimmed)?;
        if let Some(ref c) = needle_c {
            if v.get("content_id").and_then(|x| x.as_str()) == Some(c.as_str()) {
                return Ok(v);
            }
        }
        if let Some(ref a) = needle_a {
            if v.get("asset_id").and_then(|x| x.as_str()) == Some(a.as_str()) {
                return Ok(v);
            }
        }
    }
    bail!("no matching row in {}", path.display());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("reelsluice-ingest-{label}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn ingest_from_file_writes_manifest_with_metadata() {
        let dir = temp_dir("metadata");
        let video = dir.join("demo.mp4");
        let payload = b"fake-mp4-content-bytes";
        fs::write(&video, payload).unwrap();

        let manifest = ingest_from_file(IngestOptions {
            input: video.clone(),
            output: None,
            source_url: Some("https://example.com/watch/42".to_string()),
            referer: Some("https://example.com/".to_string()),
            capture_method: "file_ingest".to_string(),
            title: Some("Demo Episode".to_string()),
            series_id: Some("demo-series".to_string()),
            episode_num: Some(7),
            policy_license: Some("MIT".to_string()),
        })
        .unwrap();

        assert!(manifest.content_id.starts_with("ingest-"));
        assert_eq!(manifest.source.url, "https://example.com/watch/42");
        assert_eq!(manifest.source.referer.as_deref(), Some("https://example.com/"));
        assert_eq!(manifest.assets.video.bytes, payload.len() as u64);
        assert_eq!(manifest.series.as_ref().and_then(|s| s.episode_num), Some(7));
        assert_eq!(
            manifest.policy.as_ref().and_then(|p| p.license.as_deref()),
            Some("MIT")
        );

        let expected_manifest_path = manifest_json_path_for_video(&video.canonicalize().unwrap());
        assert!(expected_manifest_path.is_file());
        let reread = ContentManifest::read_json(&expected_manifest_path).unwrap();
        assert_eq!(reread.content_id, manifest.content_id);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ingest_from_file_defaults_source_url_and_rejects_missing() {
        let dir = temp_dir("defaults");
        let video = dir.join("local.mp4");
        fs::write(&video, b"abc").unwrap();

        let out_path = dir.join("custom-out.content-manifest.json");
        let manifest = ingest_from_file(IngestOptions {
            input: video.clone(),
            output: Some(out_path.clone()),
            source_url: None,
            referer: None,
            capture_method: "file_ingest".to_string(),
            title: None,
            series_id: None,
            episode_num: None,
            policy_license: None,
        })
        .unwrap();

        assert!(manifest.source.url.starts_with("file://"));
        assert!(manifest.series.is_none());
        assert!(manifest.policy.is_none());
        assert!(out_path.is_file());

        let missing = ingest_from_file(IngestOptions {
            input: dir.join("missing.mp4"),
            output: None,
            source_url: None,
            referer: None,
            capture_method: "file_ingest".to_string(),
            title: None,
            series_id: None,
            episode_num: None,
            policy_license: None,
        });
        assert!(missing.is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_manifest_entry_resolves_standalone_json_files() {
        let dir = temp_dir("standalone");
        let video = dir.join("clip.mp4");
        fs::write(&video, b"video-data").unwrap();

        let cm_path = dir.join("clip-1.content-manifest.json");
        let mut manifest = ingest_from_file(IngestOptions {
            input: video,
            output: Some(cm_path.clone()),
            source_url: None,
            referer: None,
            capture_method: "file_ingest".to_string(),
            title: Some("Clip One".to_string()),
            series_id: None,
            episode_num: None,
            policy_license: None,
        })
        .unwrap();
        manifest.content_id = "clip-1".to_string();
        manifest.write_json(&cm_path).unwrap();

        let found = find_manifest_entry(&dir, Some("clip-1"), None).unwrap();
        assert_eq!(found["content_id"], "clip-1");
        assert_eq!(found["series"]["title"], "Clip One");

        // Fallback to <content_id>.json
        fs::write(
            dir.join("legacy-2.json"),
            r#"{"content_id":"legacy-2","note":"ok"}"#,
        )
        .unwrap();
        let found_legacy = find_manifest_entry(&dir, Some("legacy-2"), None).unwrap();
        assert_eq!(found_legacy["note"], "ok");

        assert!(find_manifest_entry(&dir, Some("unknown"), None).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_manifest_entry_resolves_jsonl_by_content_or_asset_id() {
        let dir = temp_dir("jsonl");
        let meta_dir = dir.join("meta");
        fs::create_dir_all(&meta_dir).unwrap();
        let jsonl = meta_dir.join("manifest.jsonl");
        fs::write(
            &jsonl,
            "\n{\"content_id\":\"c-100\",\"asset_id\":\"a-100\",\"title\":\"First\"}\n\n{\"content_id\":\"c-200\",\"asset_id\":\"a-200\",\"title\":\"Second\"}\n",
        )
        .unwrap();

        let by_content = find_manifest_entry(&dir, Some("c-200"), None).unwrap();
        assert_eq!(by_content["title"], "Second");

        let by_asset = find_manifest_entry(&dir, None, Some("a-100")).unwrap();
        assert_eq!(by_asset["title"], "First");

        assert!(find_manifest_entry(&dir, Some("c-999"), None).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
