use crate::apps::{validate_app, WinApp};
use crate::config::WinbyConfig;

/// Checks whether FreeRDP `--version` output corresponds to FreeRDP 3.x.
pub fn is_freerdp3_version(output: &str) -> bool {
    output.contains("version 3.")
}

fn base_rdp_args(cfg: &WinbyConfig) -> Vec<String> {
    vec![
        format!("/v:127.0.0.1:{}", cfg.rdp_port),
        format!("/u:{}", cfg.username.trim()),
        format!("/p:{}", cfg.password),
        "/cert:ignore".to_string(),
        "/dynamic-resolution".to_string(),
        "+clipboard".to_string(),
        "/sound:sys:pulse".to_string(),
        "/microphone:sys:pulse".to_string(),
        "/compression".to_string(),
        "-wallpaper".to_string(),
    ]
}

/// Builds safe argument vector to open the full Windows desktop in a single FreeRDP window.
pub fn build_desktop_args(cfg: &WinbyConfig) -> Result<Vec<String>, &'static str> {
    if cfg.username.trim().is_empty() || cfg.password.is_empty() {
        return Err("username and password are required to launch RDP desktop");
    }
    if cfg.rdp_port == 0 {
        return Err("rdp_port must be non-zero");
    }

    let mut args = base_rdp_args(cfg);
    args.push("/t:Winby — Windows Desktop".to_string());
    args.push("/auto-reconnect".to_string());
    args.push("+home-drive".to_string());
    Ok(args)
}

/// Builds safe argument vector to launch a single Windows app / portable `.exe` as a
/// seamless RemoteApp window via FreeRDP 3.
pub fn build_remoteapp_args(cfg: &WinbyConfig, app: &WinApp) -> Result<Vec<String>, &'static str> {
    if cfg.username.trim().is_empty() || cfg.password.is_empty() {
        return Err("username and password are required to launch RemoteApp");
    }
    if cfg.rdp_port == 0 {
        return Err("rdp_port must be non-zero");
    }
    validate_app(app)?;

    let mut args = base_rdp_args(cfg);
    args.push(format!("/wm-class:winby-{}", app.id));
    args.push(format!("/t:{}", app.name));
    if app.args.trim().is_empty() {
        args.push(format!("/app:program:{}", app.path.trim()));
    } else {
        args.push(format!(
            "/app:program:{},cmd:{}",
            app.path.trim(),
            app.args.trim()
        ));
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::AppSource;

    fn test_config() -> WinbyConfig {
        WinbyConfig {
            username: "winby".to_string(),
            password: "Secret!".to_string(),
            rdp_port: 47273,
            ..WinbyConfig::default()
        }
    }

    #[test]
    fn is_freerdp3_version_detects_v3_only() {
        assert!(is_freerdp3_version("This is FreeRDP version 3.10.3 (n/a)"));
        assert!(!is_freerdp3_version("This is FreeRDP version 2.11.7"));
    }

    #[test]
    fn build_desktop_args_contains_required_flags() {
        let cfg = test_config();
        let args = build_desktop_args(&cfg).unwrap();
        assert!(args.contains(&"/v:127.0.0.1:47273".to_string()));
        assert!(args.contains(&"/u:winby".to_string()));
        assert!(args.contains(&"+clipboard".to_string()));
        assert!(args.contains(&"/dynamic-resolution".to_string()));
        assert!(args.iter().any(|a| a.starts_with("/t:Winby")));
    }

    #[test]
    fn build_remoteapp_args_supports_exe_and_optional_cmd_args() {
        let cfg = test_config();
        let app = WinApp {
            id: "custom-npp".into(),
            name: "Notepad++".into(),
            path: r"C:\Portable\npp.exe".into(),
            args: "-multiInst".into(),
            source: AppSource::Custom,
            portable: true,
        };
        let args = build_remoteapp_args(&cfg, &app).unwrap();
        assert!(args.contains(&"/wm-class:winby-custom-npp".to_string()));
        assert!(args.contains(&r"/app:program:C:\Portable\npp.exe,cmd:-multiInst".to_string()));

        let plain = WinApp {
            args: String::new(),
            ..app
        };
        let plain_args = build_remoteapp_args(&cfg, &plain).unwrap();
        assert!(plain_args.contains(&r"/app:program:C:\Portable\npp.exe".to_string()));
    }

    #[test]
    fn rdp_builders_reject_missing_credentials() {
        let mut cfg = test_config();
        cfg.password = String::new();
        assert!(build_desktop_args(&cfg).is_err());
    }
}
