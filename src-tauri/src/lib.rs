use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use winby_core::apps::{
    add_custom_app, load_custom_apps, merge_apps, remove_custom_app, save_custom_apps, WinApp,
};
use winby_core::config::{
    default_config_dir, load_config, save_config, validate_config, WinbyConfig,
};
use winby_core::env::{check_env, detect_freerdp_bin, EnvReport};
use winby_core::freerdp::{build_desktop_args, build_remoteapp_args};
use winby_core::podman::{
    build_inspect_state_args, build_logs_args, build_run_args, build_start_args, build_stop_args,
    parse_container_state, ContainerState,
};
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

fn config_file_path() -> Result<PathBuf, String> {
    default_config_dir()
        .map(|d| d.join("config.json"))
        .ok_or_else(|| "could not determine config directory (HOME unset)".to_string())
}

fn apps_file_path() -> Result<PathBuf, String> {
    default_config_dir()
        .map(|d| d.join("apps.json"))
        .ok_or_else(|| "could not determine config directory (HOME unset)".to_string())
}

fn home_dir() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.trim().is_empty())
        .map(PathBuf::from)
}

fn run_podman(args: &[String]) -> Result<std::process::Output, String> {
    Command::new(ContainerRuntime::Podman.binary_name())
        .args(args)
        .output()
        .map_err(|e| format!("failed to execute podman: {e}"))
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    build_app_info()
}

#[tauri::command]
fn check_environment() -> EnvReport {
    check_env()
}

#[tauri::command]
fn get_config() -> Result<WinbyConfig, String> {
    let path = config_file_path()?;
    load_config(&path)
}

#[tauri::command]
fn save_config_cmd(config: WinbyConfig) -> Result<(), String> {
    let path = config_file_path()?;
    save_config(&path, &config)
}

#[tauri::command]
fn install_windows(config: WinbyConfig) -> Result<String, String> {
    validate_config(&config).map_err(|e| e.to_string())?;
    let cfg_path = config_file_path()?;
    save_config(&cfg_path, &config)?;

    let data_dir = PathBuf::from(&config.data_dir);
    fs::create_dir_all(data_dir.join("storage"))
        .map_err(|e| format!("failed to create storage directory: {e}"))?;
    fs::create_dir_all(data_dir.join("oem"))
        .map_err(|e| format!("failed to create oem directory: {e}"))?;

    let home = home_dir();
    let args = build_run_args(&config, home.as_deref()).map_err(|e| e.to_string())?;
    let output = run_podman(&args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("podman run failed: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[tauri::command]
fn start_windows() -> Result<(), String> {
    let cfg = load_config(&config_file_path()?)?;
    let args = build_start_args(&cfg.container_name);
    let output = run_podman(&args)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[tauri::command]
fn stop_windows() -> Result<(), String> {
    let cfg = load_config(&config_file_path()?)?;
    let args = build_stop_args(&cfg.container_name);
    let output = run_podman(&args)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[tauri::command]
fn get_container_status() -> Result<ContainerState, String> {
    let cfg = load_config(&config_file_path()?)?;
    let args = build_inspect_state_args(&cfg.container_name);
    match run_podman(&args) {
        Ok(output) => Ok(parse_container_state(
            &String::from_utf8_lossy(&output.stdout),
            output.status.success(),
        )),
        Err(_) => Ok(ContainerState::Unknown),
    }
}

#[tauri::command]
fn get_container_logs(tail: Option<u32>) -> Result<String, String> {
    let cfg = load_config(&config_file_path()?)?;
    let args = build_logs_args(&cfg.container_name, tail.unwrap_or(80));
    let output = run_podman(&args)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stdout.is_empty() {
        Ok(stderr.trim().to_string())
    } else {
        Ok(stdout.trim().to_string())
    }
}

#[tauri::command]
fn launch_desktop() -> Result<(), String> {
    let cfg = load_config(&config_file_path()?)?;
    let bin = detect_freerdp_bin()
        .ok_or_else(|| "FreeRDP (xfreerdp3 / xfreerdp) not found on system".to_string())?;
    let args = build_desktop_args(&cfg).map_err(|e| e.to_string())?;
    Command::new(bin)
        .args(args)
        .spawn()
        .map_err(|e| format!("failed to launch FreeRDP desktop: {e}"))?;
    Ok(())
}

#[tauri::command]
fn list_apps() -> Result<Vec<WinApp>, String> {
    let custom = load_custom_apps(&apps_file_path()?)?;
    Ok(merge_apps(&custom))
}

#[tauri::command]
fn add_app(name: String, path: String, args: String, portable: bool) -> Result<WinApp, String> {
    let apps_path = apps_file_path()?;
    let mut custom = load_custom_apps(&apps_path)?;
    let app = add_custom_app(&mut custom, name, path, args, portable).map_err(|e| e.to_string())?;
    save_custom_apps(&apps_path, &custom)?;
    Ok(app)
}

#[tauri::command]
fn remove_app(id: String) -> Result<bool, String> {
    let apps_path = apps_file_path()?;
    let mut custom = load_custom_apps(&apps_path)?;
    let removed = remove_custom_app(&mut custom, &id);
    if removed {
        save_custom_apps(&apps_path, &custom)?;
    }
    Ok(removed)
}

#[tauri::command]
fn launch_app(id: String) -> Result<(), String> {
    let cfg = load_config(&config_file_path()?)?;
    let custom = load_custom_apps(&apps_file_path()?)?;
    let all = merge_apps(&custom);
    let app = all
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| format!("app not found: {id}"))?;
    let bin = detect_freerdp_bin()
        .ok_or_else(|| "FreeRDP (xfreerdp3 / xfreerdp) not found on system".to_string())?;
    let args = build_remoteapp_args(&cfg, &app).map_err(|e| e.to_string())?;
    Command::new(bin)
        .args(args)
        .spawn()
        .map_err(|e| format!("failed to launch RemoteApp: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            check_environment,
            get_config,
            save_config_cmd,
            install_windows,
            start_windows,
            stop_windows,
            get_container_status,
            get_container_logs,
            launch_desktop,
            list_apps,
            add_app,
            remove_app,
            launch_app
        ])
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

    #[test]
    fn config_and_apps_paths_end_with_expected_filenames() {
        if let Ok(p) = config_file_path() {
            assert_eq!(p.file_name().and_then(|n| n.to_str()), Some("config.json"));
        }
        if let Ok(p) = apps_file_path() {
            assert_eq!(p.file_name().and_then(|n| n.to_str()), Some("apps.json"));
        }
    }
}
