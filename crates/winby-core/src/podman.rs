use crate::config::{validate_config, WinbyConfig};
use crate::{format_bind_mount, SelinuxLabel};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerState {
    NotCreated,
    Running,
    Stopped,
    Unknown,
}

/// Builds safe argument vector for `podman create` / `podman run -d` using `dockur/windows`.
///
/// Uses SELinux labels (`:Z` for container-private storage/oem, `:z` for shared home)
/// and binds all host ports strictly to `127.0.0.1`.
pub fn build_run_args(
    cfg: &WinbyConfig,
    home_dir: Option<&Path>,
) -> Result<Vec<String>, &'static str> {
    validate_config(cfg)?;

    let storage_dir = format!("{}/storage", cfg.data_dir.trim_end_matches('/'));
    let oem_dir = format!("{}/oem", cfg.data_dir.trim_end_matches('/'));
    let storage_mount = format_bind_mount(&storage_dir, "/storage", SelinuxLabel::Private)?;
    let oem_mount = format_bind_mount(&oem_dir, "/oem", SelinuxLabel::Private)?;

    let mut args = vec![
        "run".to_string(),
        "-d".to_string(),
        "--name".to_string(),
        cfg.container_name.clone(),
        "--device".to_string(),
        "/dev/kvm".to_string(),
        "--cap-add".to_string(),
        "NET_ADMIN".to_string(),
        "--stop-timeout".to_string(),
        "120".to_string(),
        "--restart".to_string(),
        "no".to_string(),
        "-p".to_string(),
        format!("127.0.0.1:{}:8006", cfg.novnc_port),
        "-p".to_string(),
        format!("127.0.0.1:{}:3389/tcp", cfg.rdp_port),
        "-p".to_string(),
        format!("127.0.0.1:{}:3389/udp", cfg.rdp_port),
        "-v".to_string(),
        storage_mount,
        "-v".to_string(),
        oem_mount,
    ];

    if cfg.share_home {
        if let Some(home) = home_dir {
            let home_str = home.to_string_lossy();
            if !home_str.is_empty() && !home_str.contains(':') {
                args.push("-v".to_string());
                args.push(format_bind_mount(
                    &home_str,
                    "/shared",
                    SelinuxLabel::Shared,
                )?);
            }
        }
    }

    args.extend([
        "-e".to_string(),
        format!("VERSION={}", cfg.windows_version.as_dockur_value()),
        "-e".to_string(),
        format!("RAM_SIZE={}G", cfg.ram_gb),
        "-e".to_string(),
        format!("CPU_CORES={}", cfg.cpu_cores),
        "-e".to_string(),
        format!("DISK_SIZE={}G", cfg.disk_gb),
        "-e".to_string(),
        format!("USERNAME={}", cfg.username.trim()),
        "-e".to_string(),
        format!("PASSWORD={}", cfg.password),
        "-e".to_string(),
        format!("LANGUAGE={}", cfg.language.trim()),
        cfg.image.clone(),
    ]);

    Ok(args)
}

pub fn build_start_args(container_name: &str) -> Vec<String> {
    vec!["start".to_string(), container_name.to_string()]
}

pub fn build_stop_args(container_name: &str) -> Vec<String> {
    vec![
        "stop".to_string(),
        "-t".to_string(),
        "120".to_string(),
        container_name.to_string(),
    ]
}

pub fn build_inspect_state_args(container_name: &str) -> Vec<String> {
    vec![
        "inspect".to_string(),
        "--format".to_string(),
        "{{.State.Status}}".to_string(),
        container_name.to_string(),
    ]
}

pub fn build_logs_args(container_name: &str, tail: u32) -> Vec<String> {
    vec![
        "logs".to_string(),
        "--tail".to_string(),
        tail.to_string(),
        container_name.to_string(),
    ]
}

pub fn parse_container_state(stdout: &str, exit_success: bool) -> ContainerState {
    if !exit_success {
        return ContainerState::NotCreated;
    }
    match stdout.trim().to_ascii_lowercase().as_str() {
        "running" => ContainerState::Running,
        "exited" | "created" | "stopped" | "paused" => ContainerState::Stopped,
        "" => ContainerState::NotCreated,
        _ => ContainerState::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> WinbyConfig {
        WinbyConfig {
            password: "TestPassword123!".to_string(),
            data_dir: "/home/tester/.local/share/winby".to_string(),
            ..WinbyConfig::default()
        }
    }

    #[test]
    fn build_run_args_binds_localhost_and_uses_selinux_labels() {
        let cfg = test_config();
        let args = build_run_args(&cfg, Some(Path::new("/home/tester"))).unwrap();

        assert!(args.contains(&"127.0.0.1:47270:8006".to_string()));
        assert!(args.contains(&"127.0.0.1:47273:3389/tcp".to_string()));
        assert!(args.contains(&"127.0.0.1:47273:3389/udp".to_string()));
        assert!(args.contains(&"/home/tester/.local/share/winby/storage:/storage:Z".to_string()));
        assert!(args.contains(&"/home/tester/.local/share/winby/oem:/oem:Z".to_string()));
        assert!(args.contains(&"/home/tester:/shared:z".to_string()));
        assert!(args.contains(&"/dev/kvm".to_string()));
        assert_eq!(args.last().map(String::as_str), Some(cfg.image.as_str()));
    }

    #[test]
    fn build_run_args_skips_home_mount_when_disabled() {
        let mut cfg = test_config();
        cfg.share_home = false;
        let args = build_run_args(&cfg, Some(Path::new("/home/tester"))).unwrap();
        assert!(!args.iter().any(|a| a.ends_with(":/shared:z")));
    }

    #[test]
    fn build_lifecycle_args_are_correct() {
        assert_eq!(
            build_start_args("winby-windows"),
            vec!["start", "winby-windows"]
        );
        assert_eq!(
            build_stop_args("winby-windows"),
            vec!["stop", "-t", "120", "winby-windows"]
        );
        assert_eq!(
            build_inspect_state_args("winby-windows"),
            vec!["inspect", "--format", "{{.State.Status}}", "winby-windows"]
        );
        assert_eq!(
            build_logs_args("winby-windows", 50),
            vec!["logs", "--tail", "50", "winby-windows"]
        );
    }

    #[test]
    fn parse_container_state_maps_expected_values() {
        assert_eq!(
            parse_container_state("running\n", true),
            ContainerState::Running
        );
        assert_eq!(
            parse_container_state("exited", true),
            ContainerState::Stopped
        );
        assert_eq!(
            parse_container_state("created", true),
            ContainerState::Stopped
        );
        assert_eq!(parse_container_state("", false), ContainerState::NotCreated);
        assert_eq!(
            parse_container_state("weird-state", true),
            ContainerState::Unknown
        );
    }
}
