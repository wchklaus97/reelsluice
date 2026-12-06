use anyhow::{anyhow, Context, Result};
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::resolve::FetchContext;

fn ffmpeg_use_faststart(output: &Path) -> bool {
    match std::env::var("REELSLUICE_FFMPEG_FASTSTART").as_deref() {
        Ok("0") | Ok("false") | Ok("no") => false,
        Ok("1") | Ok("true") | Ok("yes") => true,
        _ => !output.starts_with("/Volumes/"),
    }
}

fn meta_cache_dir() -> Option<PathBuf> {
    std::env::var_os("REELSLUICE_CACHE_DIR")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(std::env::temp_dir().join("reelsluice")))
}

fn ffmpeg_stage_volume() -> bool {
    match std::env::var("REELSLUICE_FFMPEG_STAGE_VOLUME").as_deref() {
        Ok("0") | Ok("false") | Ok("no") => false,
        Ok("1") | Ok("true") | Ok("yes") => true,
        _ => true,
    }
}

/// When the catalog lives on `/Volumes/`, ffmpeg writes to local disk first, then copies over.
fn ffmpeg_work_output(final_output: &Path) -> Result<(PathBuf, bool)> {
    if !final_output.starts_with("/Volumes/") || !ffmpeg_stage_volume() {
        return Ok((final_output.to_path_buf(), false));
    }
    let cache = meta_cache_dir().ok_or_else(|| anyhow!("HOME unset; cannot stage ffmpeg output"))?;
    let stage_dir = cache.join("ffmpeg-stage");
    std::fs::create_dir_all(&stage_dir)?;
    let mut hasher = DefaultHasher::new();
    final_output.hash(&mut hasher);
    let staged = stage_dir.join(format!("{:016x}.mp4", hasher.finish()));
    Ok((staged, true))
}

fn ffmpeg_timeout_secs() -> u64 {
    std::env::var("REELSLUICE_FFMPEG_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7200)
}

fn ffmpeg_no_output_secs() -> u64 {
    std::env::var("REELSLUICE_FFMPEG_NO_OUTPUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(120)
}

fn ffmpeg_stall_secs() -> u64 {
    std::env::var("REELSLUICE_FFMPEG_STALL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(180)
}

fn ffmpeg_size_progress_pct(bytes: u64) -> u8 {
    // Heuristic until we parse ffmpeg time= (no duration in API). ~10% at start, up to 99% by ~500MB.
    let mb = bytes / (1024 * 1024);
    let extra = mb.min(89) as u8;
    (10 + extra).min(99)
}

fn run_ffmpeg(
    mut cmd: Command,
    work_output: &Path,
    cancel: Option<&AtomicBool>,
    on_progress: Option<&Arc<dyn Fn(u8) + Send + Sync>>,
) -> Result<()> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().context("spawn ffmpeg")?;

    let started = Instant::now();
    let mut last_size = 0u64;
    let mut last_growth = Instant::now();
    let poll = Duration::from_secs(2);
    let no_output_limit = Duration::from_secs(ffmpeg_no_output_secs());
    let stall_limit = Duration::from_secs(ffmpeg_stall_secs());
    let hard_limit = Duration::from_secs(ffmpeg_timeout_secs());

    while child.try_wait()?.is_none() {
        thread::sleep(poll);
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow!("download cancelled"));
        }
        if started.elapsed() > hard_limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow!(
                "ffmpeg exceeded REELSLUICE_FFMPEG_TIMEOUT_SECS ({})",
                ffmpeg_timeout_secs()
            ));
        }
        if work_output.is_file() {
            let size = work_output.metadata().map(|m| m.len()).unwrap_or(0);
            if size > last_size {
                last_size = size;
                last_growth = Instant::now();
                if let Some(p) = on_progress {
                    p(ffmpeg_size_progress_pct(size));
                }
            } else if last_growth.elapsed() > stall_limit {
                let _ = child.kill();
                let _ = child.wait();
                return Err(anyhow!(
                    "ffmpeg stalled (no output growth for {}s)",
                    ffmpeg_stall_secs()
                ));
            }
        } else if started.elapsed() > no_output_limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow!(
                "ffmpeg produced no output file within {}s",
                ffmpeg_no_output_secs()
            ));
        }
    }

    let status = child.wait().context("wait ffmpeg")?;
    if !status.success() {
        return Err(anyhow!("ffmpeg exited with {:?}", status.code()));
    }
    Ok(())
}

/// Parallel copies to `/Volumes/` often stall; serialize them and prefer `/bin/cp` over `std::fs::copy`.
static VOLUME_FILE_COPY: Mutex<()> = Mutex::new(());

fn volume_mkdir_timeout_secs() -> u64 {
    std::env::var("REELSLUICE_VOLUME_WRITE_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(90)
}

fn create_dir_all_timed(path: &Path) -> Result<()> {
    if !path.starts_with("/Volumes/") {
        std::fs::create_dir_all(path)?;
        return Ok(());
    }
    let dest = path.to_path_buf();
    let display = dest.display().to_string();
    let secs = volume_mkdir_timeout_secs();
    let mut last_err: Option<anyhow::Error> = None;
    for attempt in 0..3u32 {
        if attempt > 0 {
            thread::sleep(Duration::from_secs(2));
        }
        let (tx, rx) = sync_channel(1);
        let dest_attempt = dest.clone();
        thread::spawn(move || {
            let result = std::fs::create_dir_all(&dest_attempt);
            let _ = tx.send(result);
        });
        match rx.recv_timeout(Duration::from_secs(secs)) {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(e)) => last_err = Some(e.into()),
            Err(_) => {
                last_err = Some(anyhow!(
                    "mkdir timed out after {}s for {} (attempt {})",
                    secs,
                    display,
                    attempt + 1
                ));
            }
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow!("mkdir failed for {}", display)))
}

fn file_len(path: &Path) -> Option<u64> {
    path.metadata().ok().map(|m| m.len())
}

fn destination_matches_staged(staged: &Path, final_output: &Path) -> bool {
    match (file_len(staged), file_len(final_output)) {
        (Some(a), Some(b)) => a == b && a > 0,
        _ => false,
    }
}

fn volume_copy_timeout_secs() -> u64 {
    std::env::var("REELSLUICE_VOLUME_COPY_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3600)
}

fn volume_copy_stall_secs() -> u64 {
    std::env::var("REELSLUICE_VOLUME_COPY_STALL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(180)
}

/// macOS `std::fs::copy` to external volumes can hang indefinitely; `cp` is reliable here.
fn run_volume_cp(staged: &Path, final_output: &Path) -> Result<()> {
    let parent = final_output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| anyhow!("no parent for {}", final_output.display()))?;
    create_dir_all_timed(parent)?;
    let tmp = parent.join(format!(
        ".reelsluice-{:x}.part",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let mut child = Command::new("/bin/cp")
        .arg("-f")
        .arg(staged)
        .arg(&tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("spawn cp")?;

    let target_len = file_len(staged).unwrap_or(0);
    let started = Instant::now();
    let poll = Duration::from_secs(5);
    let hard_limit = Duration::from_secs(volume_copy_timeout_secs());
    let stall_secs = if target_len < 1_048_576 {
        std::env::var("REELSLUICE_VOLUME_COPY_STALL_SECS_SMALL")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(45)
    } else {
        volume_copy_stall_secs()
    };
    let stall_limit = Duration::from_secs(stall_secs);
    let no_output_limit = Duration::from_secs(60);
    let mut last_size = 0u64;
    let mut last_growth = Instant::now();

    while child.try_wait()?.is_none() {
        thread::sleep(poll);
        if started.elapsed() > hard_limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow!(
                "volume cp exceeded REELSLUICE_VOLUME_COPY_TIMEOUT_SECS ({})",
                volume_copy_timeout_secs()
            ));
        }
        if !tmp.is_file() {
            if started.elapsed() > no_output_limit {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&tmp);
                return Err(anyhow!(
                    "volume cp produced no output file within {}s",
                    no_output_limit.as_secs()
                ));
            }
        } else if tmp.is_file() {
            let size = file_len(&tmp).unwrap_or(0);
            if size > last_size {
                last_size = size;
                last_growth = Instant::now();
            } else if target_len > 0 && size >= target_len {
                let _ = child.kill();
                let _ = child.wait();
                std::fs::rename(&tmp, final_output).with_context(|| {
                    format!("rename {} to {}", tmp.display(), final_output.display())
                })?;
                return Ok(());
            } else if last_growth.elapsed() > stall_limit {
                let _ = child.kill();
                let _ = child.wait();
                return Err(anyhow!(
                    "volume cp stalled (no destination growth for {}s)",
                    volume_copy_stall_secs()
                ));
            }
        }
    }

    let status = child.wait().context("wait cp")?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(anyhow!("cp exited with {:?}", status.code()));
    }
    if !destination_matches_staged(staged, &tmp) {
        let _ = std::fs::remove_file(&tmp);
        return Err(anyhow!(
            "cp finished but {} size does not match staged file",
            tmp.display()
        ));
    }
    if final_output.is_file() {
        std::fs::remove_file(final_output).ok();
    }
    std::fs::rename(&tmp, final_output).with_context(|| {
        format!("rename {} to {}", tmp.display(), final_output.display())
    })?;
    Ok(())
}

fn copy_file(staged: &Path, final_output: &Path) -> Result<()> {
    if destination_matches_staged(staged, final_output) {
        return Ok(());
    }
    if final_output.starts_with("/Volumes/") {
        run_volume_cp(staged, final_output)?;
    } else {
        std::fs::copy(staged, final_output).with_context(|| {
            format!("copy staged mp4 to {}", final_output.display())
        })?;
    }
    Ok(())
}

/// Copy a local staging file into the catalog (uses `/bin/cp` on `/Volumes/`).
pub fn install_staged_file(staged: &Path, final_output: &Path) -> Result<()> {
    copy_to_destination(staged, final_output)
}

fn copy_to_destination(staged: &Path, final_output: &Path) -> Result<()> {
    if final_output.starts_with("/Volumes/") {
        let _guard = VOLUME_FILE_COPY
            .lock()
            .map_err(|e| anyhow!("volume copy lock: {}", e))?;
        copy_file(staged, final_output)?;
    } else {
        copy_file(staged, final_output)?;
    }
    Ok(())
}

fn finalize_staged_output(staged: &Path, final_output: &Path) -> Result<()> {
    if let Some(parent) = final_output.parent() {
        if !parent.as_os_str().is_empty() {
            create_dir_all_timed(parent)?;
        }
    }
    if staged == final_output {
        return Ok(());
    }
    copy_to_destination(staged, final_output)?;
    std::fs::remove_file(staged).ok();
    Ok(())
}


pub fn proxy_playlist_url(bind: &str, origin_m3u8: &str) -> String {
    format!(
        "http://{}/playlist.m3u8?url={}",
        bind,
        urlencoding::encode(origin_m3u8)
    )
}

const MIN_HLS_OUTPUT_BYTES: u64 = 100_000;

/// Optional cancel flag and progress callback (0–100).
pub fn hls_to_mp4_with_progress(
    playlist_url: &str,
    output: &Path,
    ctx: &FetchContext,
    ffmpeg: &Path,
    cancel: Option<Arc<AtomicBool>>,
    on_progress: Option<Arc<dyn Fn(u8) + Send + Sync>>,
) -> Result<()> {
    hls_to_mp4_inner(
        playlist_url,
        output,
        ctx,
        ffmpeg,
        cancel.as_deref(),
        on_progress.as_ref(),
    )
}

pub fn hls_to_mp4(
    playlist_url: &str,
    output: &Path,
    ctx: &FetchContext,
    ffmpeg: &Path,
) -> Result<()> {
    hls_to_mp4_inner(playlist_url, output, ctx, ffmpeg, None, None)
}

fn hls_to_mp4_inner(
    playlist_url: &str,
    output: &Path,
    ctx: &FetchContext,
    ffmpeg: &Path,
    cancel: Option<&AtomicBool>,
    on_progress: Option<&Arc<dyn Fn(u8) + Send + Sync>>,
) -> Result<()> {
    let (work_output, staged) = ffmpeg_work_output(output)?;
    if output.is_file() {
        let len = file_len(output).unwrap_or(0);
        if len >= MIN_HLS_OUTPUT_BYTES {
            if staged && work_output.is_file() {
                std::fs::remove_file(&work_output).ok();
            }
            return Ok(());
        }
    }
    if !staged {
        if let Some(parent) = output.parent() {
            if !parent.as_os_str().is_empty() {
                create_dir_all_timed(parent)?;
            }
        }
    } else if work_output.is_file() {
        std::fs::remove_file(&work_output).ok();
    }

    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-rw_timeout")
        .arg("30000000");

    for arg in ctx.header_args() {
        cmd.arg(arg);
    }

    cmd.arg("-i")
        .arg(playlist_url)
        .arg("-c")
        .arg("copy")
        .arg("-bsf:a")
        .arg("aac_adtstoasc");
    if ffmpeg_use_faststart(output) {
        cmd.arg("-movflags").arg("+faststart");
    }
    cmd.arg(&work_output);

    if let Some(f) = on_progress {
        f(5);
    }
    run_ffmpeg(cmd, &work_output, cancel, on_progress)?;
    finalize_staged_output(&work_output, output)?;
    if let Some(p) = on_progress {
        p(100);
    }
    Ok(())
}

pub fn default_output_path(_input: &str) -> PathBuf {
    PathBuf::from("downloads").join("open_hls.mp4")
}

pub fn find_ffmpeg() -> Result<PathBuf> {
    if let Ok(p) = std::env::var("FFMPEG") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Ok(path);
        }
    }
    if let Some(path) = ffmpeg_on_path("ffmpeg") {
        return Ok(path);
    }
    #[cfg(windows)]
    if let Some(path) = ffmpeg_on_path("ffmpeg.exe") {
        return Ok(path);
    }
    Err(anyhow!(
        "ffmpeg not found; install ffmpeg, add it to PATH, or set FFMPEG=/path/to/ffmpeg"
    ))
}

fn ffmpeg_on_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_playlist_url_encodes_origin() {
        let got = proxy_playlist_url(
            "127.0.0.1:3033",
            "https://cdn.example.com/hls/master.m3u8?a=1&b=2",
        );
        assert_eq!(
            got,
            "http://127.0.0.1:3033/playlist.m3u8?url=https%3A%2F%2Fcdn.example.com%2Fhls%2Fmaster.m3u8%3Fa%3D1%26b%3D2"
        );
    }

    #[test]
    fn default_output_path_points_to_downloads_open_hls() {
        assert_eq!(
            default_output_path("https://example.com/watch"),
            PathBuf::from("downloads").join("open_hls.mp4")
        );
    }
}
