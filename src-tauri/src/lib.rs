use serde::Serialize;
use winby_core::{app_version, ContainerRuntime};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub default_runtime: &'static str,
}

/// Builds the application metadata returned to the frontend.
pub fn build_app_info() -> AppInfo {
    AppInfo {
        name: "Winby",
        version: app_version(),
        default_runtime: ContainerRuntime::default().as_str(),
    }
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    build_app_info()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_app_info])
        .run(tauri::generate_context!())
        .expect("error while running winby application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_app_info_returns_expected_defaults() {
        let info = build_app_info();
        assert_eq!(info.name, "Winby");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.default_runtime, "podman");
    }
}
