use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_HOST_NOVNC_PORT: u16 = 47270;
pub const DEFAULT_HOST_RDP_PORT: u16 = 47273;
pub const DEFAULT_CONTAINER_NAME: &str = "winby-windows";
pub const DEFAULT_WINDOWS_IMAGE: &str = "ghcr.io/dockur/windows:6.03";

pub const MIN_RAM_GB: u32 = 2;
pub const MAX_RAM_GB: u32 = 128;
pub const MIN_CPU_CORES: u32 = 1;
pub const MAX_CPU_CORES: u32 = 64;
pub const MIN_DISK_GB: u32 = 32;
pub const MAX_DISK_GB: u32 = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WindowsVersion {
    #[default]
    #[serde(rename = "11")]
    Win11Pro,
    #[serde(rename = "11l")]
    Win11Ltsc,
    #[serde(rename = "10")]
    Win10Pro,
    #[serde(rename = "10l")]
    Win10Ltsc,
}

impl WindowsVersion {
    pub fn as_dockur_value(self) -> &'static str {
        match self {
            Self::Win11Pro => "11",
            Self::Win11Ltsc => "11l",
            Self::Win10Pro => "10",
            Self::Win10Ltsc => "10l",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Win11Pro => "Windows 11 Pro",
            Self::Win11Ltsc => "Windows 11 LTSC 2024",
            Self::Win10Pro => "Windows 10 Pro",
            Self::Win10Ltsc => "Windows 10 LTSC 2021",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WinbyConfig {
    pub container_name: String,
    pub image: String,
    pub windows_version: WindowsVersion,
    pub ram_gb: u32,
    pub cpu_cores: u32,
    pub disk_gb: u32,
    pub username: String,
    pub password: String,
    pub language: String,
    pub share_home: bool,
    pub novnc_port: u16,
    pub rdp_port: u16,
    pub data_dir: String,
}

impl Default for WinbyConfig {
    fn default() -> Self {
        let data_dir = default_data_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "/var/tmp/winby".to_string());
        Self {
            container_name: DEFAULT_CONTAINER_NAME.to_string(),
            image: DEFAULT_WINDOWS_IMAGE.to_string(),
            windows_version: WindowsVersion::default(),
            ram_gb: 4,
            cpu_cores: 4,
            disk_gb: 64,
            username: "winby".to_string(),
            password: String::new(),
            language: "English".to_string(),
            share_home: true,
            novnc_port: DEFAULT_HOST_NOVNC_PORT,
            rdp_port: DEFAULT_HOST_RDP_PORT,
            data_dir,
        }
    }
}

pub fn default_config_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("winby"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.trim().is_empty())
        .map(|h| PathBuf::from(h).join(".config").join("winby"))
}

pub fn default_data_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("winby"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.trim().is_empty())
        .map(|h| PathBuf::from(h).join(".local").join("share").join("winby"))
}

fn contains_control_chars(s: &str) -> bool {
    s.chars().any(|c| c.is_control())
}

pub fn validate_config(cfg: &WinbyConfig) -> Result<(), &'static str> {
    let name = cfg.container_name.trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("container_name must contain only ASCII alphanumeric, '-', or '_'");
    }
    if cfg.image.trim().is_empty() || contains_control_chars(&cfg.image) {
        return Err("image must not be empty or contain control characters");
    }
    if !(MIN_RAM_GB..=MAX_RAM_GB).contains(&cfg.ram_gb) {
        return Err("ram_gb must be between 2 and 128");
    }
    if !(MIN_CPU_CORES..=MAX_CPU_CORES).contains(&cfg.cpu_cores) {
        return Err("cpu_cores must be between 1 and 64");
    }
    if !(MIN_DISK_GB..=MAX_DISK_GB).contains(&cfg.disk_gb) {
        return Err("disk_gb must be between 32 and 2048");
    }
    let user = cfg.username.trim();
    if user.is_empty() || user.len() > 20 || contains_control_chars(user) {
        return Err("username must be 1-20 characters without control characters");
    }
    if cfg.password.is_empty() || contains_control_chars(&cfg.password) {
        return Err("password must not be empty or contain control characters");
    }
    if cfg.language.trim().is_empty() || contains_control_chars(&cfg.language) {
        return Err("language must not be empty or contain control characters");
    }
    if cfg.novnc_port == 0 || cfg.rdp_port == 0 || cfg.novnc_port == cfg.rdp_port {
        return Err("novnc_port and rdp_port must be distinct non-zero ports");
    }
    let data_dir = cfg.data_dir.trim();
    if data_dir.is_empty() || !data_dir.starts_with('/') || data_dir.contains(':') {
        return Err("data_dir must be an absolute path without ':'");
    }
    Ok(())
}

pub fn load_config(path: &Path) -> Result<WinbyConfig, String> {
    if !path.exists() {
        return Ok(WinbyConfig::default());
    }
    let content = fs::read_to_string(path).map_err(|e| format!("failed to read config: {e}"))?;
    serde_json::from_str(&content).map_err(|e| format!("failed to parse config: {e}"))
}

pub fn save_config(path: &Path, cfg: &WinbyConfig) -> Result<(), String> {
    validate_config(cfg).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("failed to serialize config: {e}"))?;
    fs::write(path, json).map_err(|e| format!("failed to write config: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o600);
        fs::set_permissions(path, perms)
            .map_err(|e| format!("failed to set config permissions: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_config() -> WinbyConfig {
        WinbyConfig {
            password: "StrongPassword123!".to_string(),
            data_dir: "/tmp/winby-test-data".to_string(),
            ..WinbyConfig::default()
        }
    }

    #[test]
    fn windows_version_dockur_values_and_names() {
        assert_eq!(WindowsVersion::Win11Pro.as_dockur_value(), "11");
        assert_eq!(WindowsVersion::Win11Ltsc.as_dockur_value(), "11l");
        assert_eq!(WindowsVersion::Win10Pro.as_dockur_value(), "10");
        assert_eq!(WindowsVersion::Win10Ltsc.as_dockur_value(), "10l");
        assert!(WindowsVersion::Win11Pro.display_name().contains("11"));
    }

    #[test]
    fn validate_config_accepts_valid_defaults() {
        let cfg = valid_config();
        assert!(validate_config(&cfg).is_ok());
    }

    #[test]
    fn validate_config_rejects_invalid_fields() {
        let mut cfg = valid_config();
        cfg.container_name = "bad name;rm -rf /".to_string();
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.ram_gb = 1;
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.cpu_cores = 0;
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.disk_gb = 10;
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.password = String::new();
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.rdp_port = cfg.novnc_port;
        assert!(validate_config(&cfg).is_err());

        let mut cfg = valid_config();
        cfg.data_dir = "relative/path".to_string();
        assert!(validate_config(&cfg).is_err());
    }

    #[test]
    fn save_and_load_config_roundtrip_and_permissions() {
        let dir = std::env::temp_dir().join(format!("winby-cfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("config.json");
        let cfg = valid_config();

        save_config(&path, &cfg).expect("save should succeed");
        let loaded = load_config(&path).expect("load should succeed");
        assert_eq!(loaded, cfg);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(
                mode, 0o600,
                "config file must be owner-only readable/writable"
            );
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_config_returns_default_when_missing() {
        let path = std::env::temp_dir().join("winby-definitely-missing-config.json");
        let _ = fs::remove_file(&path);
        let loaded = load_config(&path).expect("missing file should yield default");
        assert_eq!(loaded.container_name, DEFAULT_CONTAINER_NAME);
    }
}
