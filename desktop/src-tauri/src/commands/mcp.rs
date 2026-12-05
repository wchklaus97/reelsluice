use serde::Serialize;

use super::reelsluice_cli_path;

#[derive(Serialize)]
pub struct ReelSluiceCliInfo {
    pub command: String,
    pub resolved_path: String,
    pub bundled: bool,
    pub mcp_stdio_args: Vec<String>,
}

#[tauri::command]
pub fn reelsluice_cli_info() -> ReelSluiceCliInfo {
    let path = reelsluice_cli_path();
    let bundled = std::env::var("REELSLUICE_CLI").is_ok();
    ReelSluiceCliInfo {
        command: path.display().to_string(),
        resolved_path: path.display().to_string(),
        bundled,
        mcp_stdio_args: vec!["mcp".into(), "--stdio".into()],
    }
}
