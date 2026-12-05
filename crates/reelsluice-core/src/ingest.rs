//! Local file → ContentManifest (ingest from Captae or other downloaders).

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
