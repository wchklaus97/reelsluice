use reelsluice_core::hls::{self, FetchContext};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};

#[derive(Clone, serde::Serialize)]
pub struct JobView {
    pub id: String,
    pub url: String,
    pub status: String,
    pub progress: u8,
    pub output_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone)]
struct JobState {
    url: String,
    status: String,
    progress: u8,
    output_path: Option<String>,
    error: Option<String>,
    cancel: Arc<AtomicBool>,
}

#[derive(Clone)]
pub struct DownloadJobManager {
    jobs: Arc<Mutex<HashMap<String, JobState>>>,
}

impl DownloadJobManager {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn list(&self) -> Vec<JobView> {
        let guard = self.jobs.lock().unwrap();
        guard
            .iter()
            .map(|(id, j)| JobView {
                id: id.clone(),
                url: j.url.clone(),
                status: j.status.clone(),
                progress: j.progress,
                output_path: j.output_path.clone(),
                error: j.error.clone(),
            })
            .collect()
    }

    pub fn cancel(&self, id: &str) -> bool {
        let guard = self.jobs.lock().unwrap();
        if let Some(job) = guard.get(id) {
            job.cancel.store(true, Ordering::Relaxed);
            return true;
        }
        false
    }

    fn patch(&self, id: &str, f: impl FnOnce(&mut JobState)) {
        let mut guard = self.jobs.lock().unwrap();
        if let Some(j) = guard.get_mut(id) {
            f(j);
        }
    }

    fn emit(&self, app: &AppHandle) {
        let _ = app.emit("download-jobs", self.list());
    }

    pub fn start(
        &self,
        app: AppHandle,
        url: String,
        referer: Option<String>,
        downloads_dir: PathBuf,
        ingest_after_download: bool,
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        self.jobs.lock().unwrap().insert(
            id.clone(),
            JobState {
                url: url.clone(),
                status: "queued".into(),
                progress: 0,
                output_path: None,
                error: None,
                cancel: cancel.clone(),
            },
        );
        self.emit(&app);

        let job_id_return = id.clone();
        let job_id_err = id.clone();
        let mgr = self.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(e) = mgr
                .run_one(
                    app.clone(),
                    id,
                    url,
                    referer,
                    downloads_dir,
                    cancel,
                    ingest_after_download,
                )
                .await
            {
                mgr.patch(&job_id_err, |j| {
                    j.status = "failed".into();
                    j.error = Some(e);
                });
                mgr.emit(&app);
            }
        });

        Ok(job_id_return)
    }

    async fn run_one(
        &self,
        app: AppHandle,
        id: String,
        url: String,
        referer: Option<String>,
        downloads_dir: PathBuf,
        cancel: Arc<AtomicBool>,
        ingest_after_download: bool,
    ) -> Result<(), String> {
        self.patch(&id, |j| {
            j.status = "starting".into();
            j.progress = 1;
        });
        self.emit(&app);

        let referer_for_ingest = referer.clone();
        let referer = referer.or_else(|| {
            if hls::looks_like_m3u8(&url) {
                None
            } else {
                Some(url.clone())
            }
        });
        let ctx = FetchContext {
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".into(),
            referer,
            cookie: None,
        };

        std::fs::create_dir_all(&downloads_dir).map_err(|e| e.to_string())?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let out = downloads_dir.join(format!("reelsluice_{}_{}.mp4", ts, &id[..8.min(id.len())]));
        let out_display = out.display().to_string();

        let mgr = self.clone();
        let app_p = app.clone();
        let id_p = id.clone();
        let progress_fn: Arc<dyn Fn(u8) + Send + Sync> = Arc::new(move |p| {
            mgr.patch(&id_p, |j| {
                j.status = "downloading".into();
                j.progress = p;
            });
            mgr.emit(&app_p);
        });

        let url_copy = url.clone();
        let id2 = id.clone();
        let mgr2 = self.clone();
        let app2 = app.clone();

        let result = tauri::async_runtime::spawn_blocking(move || {
            mgr2.patch(&id2, |j| {
                j.status = "resolving".into();
                j.progress = 5;
            });
            mgr2.emit(&app2);
            let playlist = hls::resolve_playlist_url(&url_copy, &ctx).map_err(|e| e.to_string())?;
            let ffmpeg = hls::find_ffmpeg().map_err(|e| e.to_string())?;
            hls::hls_to_mp4_with_progress(
                &playlist,
                &out,
                &ctx,
                &ffmpeg,
                Some(cancel),
                Some(progress_fn),
            )
            .map_err(|e| e.to_string())?;
            Ok(out_display)
        })
        .await
        .map_err(|e| e.to_string())?;

        match result {
            Ok(path) => {
                if ingest_after_download {
                    let input = PathBuf::from(&path);
                    let ingest_opts = reelsluice_core::ingest::IngestOptions {
                        input,
                        output: None,
                        source_url: Some(url.clone()),
                        referer: referer_for_ingest,
                        capture_method: "hls".into(),
                        title: None,
                        series_id: None,
                        episode_num: None,
                        policy_license: None,
                    };
                    if let Err(e) = reelsluice_core::ingest::ingest_from_file(ingest_opts) {
                        log::warn!("post-download ingest: {}", e);
                    }
                }
                self.patch(&id, |j| {
                    j.status = "done".into();
                    j.progress = 100;
                    j.output_path = Some(path);
                });
                self.emit(&app);
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}
