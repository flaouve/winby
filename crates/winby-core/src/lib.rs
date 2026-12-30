pub mod apps;
pub mod config;
pub mod env;
pub mod freerdp;
pub mod podman;

use serde::{Deserialize, Serialize};

/// Supported container runtimes. Podman is always the primary default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerRuntime {
    #[default]
    Podman,
    Docker,
}

impl ContainerRuntime {
    /// Returns the CLI binary name for the runtime.
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Podman => "podman",
            Self::Docker => "docker",
        }
    }

    /// Returns the human-readable lowercase identifier.
    pub fn as_str(self) -> &'static str {
        self.binary_name()
    }
}

/// SELinux bind-mount relabeling mode for container volumes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelinuxLabel {
    /// Private unshared label (`:Z`) — default for container-owned directories like `./oem`.
    Private,
    /// Shared label (`:z`) — for host directories shared across containers/user sessions.
    Shared,
    /// No relabeling option appended.
    None,
}

impl SelinuxLabel {
    /// Returns the volume option suffix for this SELinux label mode.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Private => ":Z",
            Self::Shared => ":z",
            Self::None => "",
        }
    }
}

/// Formats a bind-mount volume specification with an optional SELinux relabel suffix.
///
/// Rejects empty host or container paths and paths containing colons that could inject
/// extra mount flags.
pub fn format_bind_mount(
    host_path: &str,
    container_path: &str,
    label: SelinuxLabel,
) -> Result<String, &'static str> {
    let host = host_path.trim();
    let container = container_path.trim();

    if host.is_empty() || container.is_empty() {
        return Err("volume paths must not be empty");
    }
    if host.contains(':') || container.contains(':') {
        return Err("volume paths must not contain ':'");
    }
    if !container.starts_with('/') {
        return Err("container path must be absolute");
    }

    Ok(format!("{host}:{container}{}", label.suffix()))
}

/// Returns the crate version synchronized with the workspace SemVer version.
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_runtime_is_podman() {
        assert_eq!(ContainerRuntime::default(), ContainerRuntime::Podman);
    }

    #[test]
    fn runtime_binary_name_matches_expected_cli() {
        assert_eq!(ContainerRuntime::Podman.binary_name(), "podman");
        assert_eq!(ContainerRuntime::Docker.binary_name(), "docker");
    }

    #[test]
    fn runtime_as_str_matches_binary_name() {
        assert_eq!(ContainerRuntime::Podman.as_str(), "podman");
        assert_eq!(ContainerRuntime::Docker.as_str(), "docker");
    }

    #[test]
    fn selinux_label_suffixes_are_exact() {
        assert_eq!(SelinuxLabel::Private.suffix(), ":Z");
        assert_eq!(SelinuxLabel::Shared.suffix(), ":z");
        assert_eq!(SelinuxLabel::None.suffix(), "");
    }

    #[test]
    fn format_bind_mount_applies_selinux_label() {
        let mount = format_bind_mount("/home/user/oem", "/oem", SelinuxLabel::Private).unwrap();
        assert_eq!(mount, "/home/user/oem:/oem:Z");

        let shared = format_bind_mount("/home/user", "/shared", SelinuxLabel::Shared).unwrap();
        assert_eq!(shared, "/home/user:/shared:z");

        let plain = format_bind_mount("/data", "/storage", SelinuxLabel::None).unwrap();
        assert_eq!(plain, "/data:/storage");
    }

    #[test]
    fn format_bind_mount_rejects_empty_paths() {
        assert!(format_bind_mount("", "/oem", SelinuxLabel::Private).is_err());
        assert!(format_bind_mount("/tmp/oem", "  ", SelinuxLabel::Private).is_err());
    }

    #[test]
    fn format_bind_mount_rejects_colons_and_relative_container_paths() {
        assert!(format_bind_mount("/tmp/a:ro", "/oem", SelinuxLabel::Private).is_err());
        assert!(format_bind_mount("/tmp/a", "/oem:rw", SelinuxLabel::Private).is_err());
        assert!(format_bind_mount("/tmp/a", "oem", SelinuxLabel::Private).is_err());
    }

    #[test]
    fn app_version_is_valid_semver() {
        let ver = app_version();
        let parts: Vec<&str> = ver.split('.').collect();
        assert_eq!(parts.len(), 3, "version must be major.minor.patch: {ver}");
        for part in parts {
            assert!(
                part.parse::<u64>().is_ok(),
                "non-numeric semver part: {part}"
            );
        }
    }
}
