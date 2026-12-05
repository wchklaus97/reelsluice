use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::{expand_tilde, home_dir, load_desktop_settings};

#[derive(Serialize)]
pub struct ManifestEntry {
    pub path: String,
    pub name: String,
    pub modified_ms: u64,
    pub size_bytes: u64,
}

fn manifest_scan_root(dir: Option<String>) -> PathBuf {
    dir.map(|d| expand_tilde(&d))
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| {
            load_desktop_settings()
                .map(|s| expand_tilde(&s.manifest_scan_dir))
                .unwrap_or_else(|_| home_dir().join("Downloads"))
        })
}

fn push_json_file(out: &mut Vec<ManifestEntry>, path: &Path) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    let modified_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    out.push(ManifestEntry {
        path: path.display().to_string(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string()),
        modified_ms,
        size_bytes: meta.len(),
    });
}

#[tauri::command]
pub fn list_manifests(dir: Option<String>) -> Result<Vec<ManifestEntry>, String> {
    let root = manifest_scan_root(dir);
    if !root.is_dir() {
        let _ = fs::create_dir_all(&root);
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for item in fs::read_dir(&root).map_err(|e| e.to_string())? {
        let Ok(entry) = item else { continue };
        let path = entry.path();
        if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                push_json_file(&mut entries, &path);
            }
            continue;
        }
        if path.is_dir() {
            if let Ok(sub) = fs::read_dir(&path) {
                for child in sub.flatten() {
                    let p = child.path();
                    if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("json") {
                        push_json_file(&mut entries, &p);
                    }
                }
            }
        }
    }
    entries.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    Ok(entries)
}

#[tauri::command]
pub fn read_manifest_file(path: String) -> Result<String, String> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err("not a file".into());
    }
    let root = manifest_scan_root(None);
    let canon_root = root.canonicalize().unwrap_or(root);
    let canon = p.canonicalize().map_err(|e| e.to_string())?;
    let dl = super::resolve_download_dir();
    let dl_canon = dl.canonicalize().unwrap_or(dl);
    let allowed = canon.starts_with(&canon_root) || canon.starts_with(&dl_canon);
    if !allowed {
        return Err("path outside manifest scan or download dir".into());
    }
    fs::read_to_string(canon).map_err(|e| e.to_string())
}
