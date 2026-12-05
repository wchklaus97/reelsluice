mod commands;
mod download_jobs;


use tauri::Manager;

use commands::*;
use download_jobs::DownloadJobManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .manage(DownloadJobManager::new())
        .manage(commands::proxy::ProxyManager::new())
        .setup(|app| {
            let cli_name = if cfg!(windows) { "reelsluice.exe" } else { "reelsluice" };
            let resource_dir = app.path().resource_dir()?;
            let bundled_cli = resource_dir.join("bin").join(cli_name);
            if bundled_cli.is_file() && std::env::var_os("REELSLUICE_CLI").is_none() {
                std::env::set_var("REELSLUICE_CLI", bundled_cli);
            }
            if cfg!(target_os = "macos") && std::env::var_os("FFMPEG").is_none() {
                for candidate in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"] {
                    if std::path::Path::new(candidate).is_file() {
                        std::env::set_var("FFMPEG", candidate);
                        break;
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            build_info,
            start_download_job,
            list_download_jobs,
            cancel_download_job,
            reveal_in_finder,
            list_manifests,
            read_manifest_file,
            load_desktop_settings,
            save_desktop_settings,
            proxy_start,
            proxy_stop,
            proxy_status,
            reelsluice_cli_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
