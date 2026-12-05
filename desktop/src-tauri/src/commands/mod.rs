mod build;
mod jobs;
mod manifest;
mod mcp;
pub mod proxy;
mod settings;

pub use build::build_info;
pub use jobs::{
    cancel_download_job, list_download_jobs, reveal_in_finder, start_download_job,
};
pub use manifest::{list_manifests, read_manifest_file};
pub use mcp::reelsluice_cli_info;
pub use proxy::{proxy_start, proxy_status, proxy_stop};
pub use settings::{load_desktop_settings, save_desktop_settings};

use std::path::PathBuf;

pub(crate) fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn expand_tilde(path: &str) -> PathBuf {
    let trimmed = path.trim();
    if trimmed.starts_with("~/") {
        home_dir().join(trimmed.trim_start_matches("~/"))
    } else {
        PathBuf::from(trimmed)
    }
}

fn default_download_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(p) = std::env::var("USERPROFILE") {
            return PathBuf::from(p).join("Downloads");
        }
    }
    home_dir().join("Downloads")
}

pub(crate) fn resolve_download_dir() -> PathBuf {
    let Ok(settings) = load_desktop_settings() else {
        return default_download_dir();
    };
    let p = expand_tilde(&settings.download_dir);
    if p.as_os_str().is_empty() {
        default_download_dir()
    } else {
        p
    }
}

pub(crate) fn reelsluice_cli_path() -> PathBuf {
    if let Ok(p) = std::env::var("REELSLUICE_CLI") {
        let pb = PathBuf::from(&p);
        if pb.is_file() {
            return pb;
        }
    }
    let binary = if cfg!(windows) { "reelsluice.exe" } else { "reelsluice" };
    let installed = home_dir().join(".cargo").join("bin").join(binary);
    if installed.is_file() {
        return installed;
    }
    PathBuf::from(binary)
}
