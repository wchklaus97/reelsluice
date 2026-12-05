#[derive(serde::Serialize)]
pub struct BuildInfo {
    version: &'static str,
    product_name: &'static str,
}

#[tauri::command]
pub fn build_info() -> BuildInfo {
    BuildInfo {
        version: env!("CARGO_PKG_VERSION"),
        product_name: "ReelSluice",
    }
}
