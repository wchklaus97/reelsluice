use serde::Serialize;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::State;

use super::reelsluice_cli_path;

pub struct ProxyManager {
    inner: Mutex<ProxyInner>,
}

struct ProxyInner {
    child: Option<Child>,
    bind: String,
    referer: Option<String>,
}

impl ProxyManager {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(ProxyInner {
                child: None,
                bind: String::new(),
                referer: None,
            }),
        }
    }
}

#[derive(Serialize, Clone)]
pub struct ProxyStatus {
    pub running: bool,
    pub bind: String,
    pub referer: Option<String>,
    pub url: Option<String>,
}

#[tauri::command]
pub fn proxy_start(
    proxy: State<'_, ProxyManager>,
    bind: String,
    referer: Option<String>,
) -> Result<ProxyStatus, String> {
    let bind = bind.trim();
    if bind.is_empty() {
        return Err("bind address required".into());
    }
    let mut guard = proxy.inner.lock().map_err(|e| e.to_string())?;
    if guard.child.is_some() {
        return Err("proxy already running".into());
    }
    let address: std::net::SocketAddr = bind.parse().map_err(|_| "Use a loopback IP and port, such as 127.0.0.1:3033")?;
    if !address.ip().is_loopback() {
        return Err("Use a loopback IP and port, such as 127.0.0.1:3033".into());
    }
    let cli = reelsluice_cli_path();
    let mut cmd = Command::new(&cli);
    cmd.arg("proxy").arg("--bind").arg(bind);
    if let Some(ref r) = referer {
        let r = r.trim();
        if !r.is_empty() {
            cmd.arg("--referer").arg(r);
        }
    }
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    let child = cmd.spawn().map_err(|e| format!("spawn {}: {}", cli.display(), e))?;
    guard.child = Some(child);
    guard.bind = bind.to_string();
    guard.referer = referer.filter(|s| !s.trim().is_empty());
    Ok(proxy_status_inner(&guard))
}

#[tauri::command]
pub fn proxy_stop(proxy: State<'_, ProxyManager>) -> Result<ProxyStatus, String> {
    let mut guard = proxy.inner.lock().map_err(|e| e.to_string())?;
    if let Some(mut child) = guard.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    guard.bind.clear();
    guard.referer = None;
    Ok(proxy_status_inner(&guard))
}

#[tauri::command]
pub fn proxy_status(proxy: State<'_, ProxyManager>) -> Result<ProxyStatus, String> {
    let mut guard = proxy.inner.lock().map_err(|e| e.to_string())?;
    if let Some(ref mut child) = guard.child {
        match child.try_wait() {
            Ok(Some(_)) => {
                guard.child = None;
                guard.bind.clear();
                guard.referer = None;
            }
            Ok(None) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(proxy_status_inner(&guard))
}

fn proxy_status_inner(guard: &ProxyInner) -> ProxyStatus {
    let running = guard.child.is_some();
    let url = if running {
        Some(format!("http://{}", guard.bind))
    } else {
        None
    };
    ProxyStatus {
        running,
        bind: guard.bind.clone(),
        referer: guard.referer.clone(),
        url,
    }
}
