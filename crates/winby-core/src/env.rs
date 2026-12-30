use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvReport {
    pub podman_available: bool,
    pub docker_available: bool,
    pub freerdp_bin: Option<String>,
    pub kvm_available: bool,
    pub selinux_mode: String,
    pub ready_for_mvp: bool,
}

pub fn build_env_report(
    podman_available: bool,
    docker_available: bool,
    freerdp_bin: Option<String>,
    kvm_available: bool,
    selinux_mode: String,
) -> EnvReport {
    let ready_for_mvp = podman_available && freerdp_bin.is_some() && kvm_available;
    EnvReport {
        podman_available,
        docker_available,
        freerdp_bin,
        kvm_available,
        selinux_mode,
        ready_for_mvp,
    }
}

/// Filters AppImage-bundled paths out of `LD_LIBRARY_PATH` so spawned host binaries
/// (such as `podman` and `xfreerdp3`) load the host's own shared libraries instead of
/// older libraries bundled inside the AppImage (e.g. `libseccomp.so.2`).
pub fn filter_ld_library_path(ld_library_path: &str, appdir: Option<&str>) -> Option<String> {
    let kept: Vec<&str> = ld_library_path
        .split(':')
        .filter(|entry| {
            let e = entry.trim();
            if e.is_empty() {
                return false;
            }
            if let Some(dir) = appdir {
                if !dir.is_empty() && e.starts_with(dir) {
                    return false;
                }
            }
            !e.contains("/.mount_")
        })
        .collect();

    if kept.is_empty() {
        None
    } else {
        Some(kept.join(":"))
    }
}

/// Returns a `Command` configured to run a host system binary cleanly even when
/// Winby itself is running from inside an AppImage.
pub fn host_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    let appdir = std::env::var("APPDIR").ok();
    let in_appimage = appdir.is_some() || std::env::var_os("APPIMAGE").is_some();

    if let Ok(ld_path) = std::env::var("LD_LIBRARY_PATH") {
        match filter_ld_library_path(&ld_path, appdir.as_deref()) {
            Some(cleaned) => {
                cmd.env("LD_LIBRARY_PATH", cleaned);
            }
            None => {
                cmd.env_remove("LD_LIBRARY_PATH");
            }
        }
    }

    if in_appimage {
        cmd.env_remove("LD_PRELOAD")
            .env_remove("GTK_PATH")
            .env_remove("GIO_MODULE_DIR")
            .env_remove("GDK_PIXBUF_MODULEDIR")
            .env_remove("GDK_PIXBUF_MODULE_FILE");
    }

    cmd
}

fn command_exists(bin: &str) -> bool {
    host_command("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn detect_freerdp_bin() -> Option<String> {
    if command_exists("xfreerdp3") {
        return Some("xfreerdp3".to_string());
    }
    if command_exists("xfreerdp") {
        return Some("xfreerdp".to_string());
    }
    None
}

fn detect_selinux_mode() -> String {
    host_command("getenforce")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

pub fn check_env() -> EnvReport {
    build_env_report(
        command_exists("podman"),
        command_exists("docker"),
        detect_freerdp_bin(),
        Path::new("/dev/kvm").exists(),
        detect_selinux_mode(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_env_report_marks_ready_only_when_all_required_present() {
        let ready = build_env_report(
            true,
            false,
            Some("xfreerdp3".into()),
            true,
            "Enforcing".into(),
        );
        assert!(ready.ready_for_mvp);

        let missing_podman = build_env_report(
            false,
            true,
            Some("xfreerdp3".into()),
            true,
            "Enforcing".into(),
        );
        assert!(!missing_podman.ready_for_mvp);

        let missing_rdp = build_env_report(true, false, None, true, "Permissive".into());
        assert!(!missing_rdp.ready_for_mvp);

        let missing_kvm = build_env_report(
            true,
            false,
            Some("xfreerdp3".into()),
            false,
            "Disabled".into(),
        );
        assert!(!missing_kvm.ready_for_mvp);
    }

    #[test]
    fn filter_ld_library_path_strips_appimage_mount_entries() {
        let raw = "/tmp/.mount_Winby123/usr/lib:/tmp/.mount_Winby123/lib:/opt/custom/lib";
        assert_eq!(
            filter_ld_library_path(raw, Some("/tmp/.mount_Winby123")),
            Some("/opt/custom/lib".to_string())
        );

        let only_appimage =
            "/tmp/.mount_WinbyABC/usr/lib:/tmp/.mount_WinbyABC/usr/lib/x86_64-linux-gnu";
        assert_eq!(filter_ld_library_path(only_appimage, None), None);

        let host_only = "/usr/local/lib:/opt/lib";
        assert_eq!(
            filter_ld_library_path(host_only, Some("/tmp/.mount_WinbyABC")),
            Some("/usr/local/lib:/opt/lib".to_string())
        );
    }
}
