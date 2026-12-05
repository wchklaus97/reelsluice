use std::process::Command;

use tauri::{AppHandle, State};

use crate::download_jobs::{DownloadJobManager, JobView};

use super::{load_desktop_settings, resolve_download_dir};

#[tauri::command]
pub fn start_download_job(
    app: AppHandle,
    jobs: State<'_, DownloadJobManager>,
    url: String,
    referer: Option<String>,
) -> Result<String, String> {
    let settings = load_desktop_settings().unwrap_or_default();
    let referer = referer
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            if !settings.default_referer.trim().is_empty() {
                Some(settings.default_referer.clone())
            } else {
                None
            }
        });
    jobs.start(
        app,
        url,
        referer,
        resolve_download_dir(),
        settings.ingest_after_download,
    )
}

#[tauri::command]
pub fn list_download_jobs(jobs: State<'_, DownloadJobManager>) -> Vec<JobView> {
    jobs.list()
}

#[tauri::command]
pub fn cancel_download_job(
    jobs: State<'_, DownloadJobManager>,
    job_id: String,
) -> Result<bool, String> {
    Ok(jobs.cancel(&job_id))
}

#[tauri::command]
pub fn reveal_in_finder(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", &path])
            .status()
            .map_err(|e| e.to_string())?
            .success()
            .then_some(())
            .ok_or_else(|| "open -R failed".to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path))
            .status()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = path;
    }
    Ok(())
}
