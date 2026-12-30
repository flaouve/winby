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

fn command_exists(bin: &str) -> bool {
    Command::new("which")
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
    Command::new("getenforce")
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
}
