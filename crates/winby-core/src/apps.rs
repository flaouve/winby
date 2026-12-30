use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSource {
    Builtin,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WinApp {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub args: String,
    pub source: AppSource,
    #[serde(default)]
    pub portable: bool,
}

pub fn builtin_apps() -> Vec<WinApp> {
    vec![
        WinApp {
            id: "builtin-explorer".to_string(),
            name: "File Explorer".to_string(),
            path: r"C:\Windows\explorer.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-notepad".to_string(),
            name: "Notepad".to_string(),
            path: r"C:\Windows\System32\notepad.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-mspaint".to_string(),
            name: "Paint".to_string(),
            path: r"C:\Windows\System32\mspaint.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-taskmgr".to_string(),
            name: "Task Manager".to_string(),
            path: r"C:\Windows\System32\Taskmgr.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-cmd".to_string(),
            name: "Command Prompt".to_string(),
            path: r"C:\Windows\System32\cmd.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-powershell".to_string(),
            name: "PowerShell".to_string(),
            path: r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
        WinApp {
            id: "builtin-calc".to_string(),
            name: "Calculator".to_string(),
            path: r"C:\Windows\System32\calc.exe".to_string(),
            args: String::new(),
            source: AppSource::Builtin,
            portable: false,
        },
    ]
}

pub fn make_app_id(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "custom-app".to_string()
    } else {
        format!("custom-{slug}")
    }
}

pub fn validate_app(app: &WinApp) -> Result<(), &'static str> {
    if app.name.trim().is_empty() || app.name.chars().any(|c| c.is_control()) {
        return Err("app name must not be empty or contain control characters");
    }
    let path = app.path.trim();
    if path.is_empty() || path.chars().any(|c| c.is_control()) {
        return Err("app path must not be empty or contain control characters");
    }
    if app.args.chars().any(|c| c.is_control()) {
        return Err("app args must not contain control characters");
    }
    let lower = path.to_ascii_lowercase();
    let looks_like_windows_path =
        path.len() >= 3 && path.as_bytes()[0].is_ascii_alphabetic() && path.as_bytes()[1] == b':';
    if !looks_like_windows_path {
        return Err("app path must start with a Windows drive letter (e.g. C:\\...)");
    }
    if !lower.ends_with(".exe") && !lower.ends_with(".msc") && !lower.ends_with(".bat") {
        return Err("app path must end with .exe, .msc, or .bat");
    }
    Ok(())
}

pub fn load_custom_apps(path: &Path) -> Result<Vec<WinApp>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(path).map_err(|e| format!("failed to read apps file: {e}"))?;
    serde_json::from_str(&content).map_err(|e| format!("failed to parse apps file: {e}"))
}

pub fn save_custom_apps(path: &Path, apps: &[WinApp]) -> Result<(), String> {
    for app in apps {
        validate_app(app).map_err(|e| e.to_string())?;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create apps dir: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(apps).map_err(|e| format!("failed to serialize apps: {e}"))?;
    fs::write(path, json).map_err(|e| format!("failed to write apps file: {e}"))
}

pub fn add_custom_app(
    apps: &mut Vec<WinApp>,
    name: String,
    path: String,
    args: String,
    portable: bool,
) -> Result<WinApp, &'static str> {
    let id = make_app_id(&name);
    let app = WinApp {
        id,
        name: name.trim().to_string(),
        path: path.trim().to_string(),
        args: args.trim().to_string(),
        source: AppSource::Custom,
        portable,
    };
    validate_app(&app)?;
    if apps.iter().any(|existing| existing.id == app.id) {
        return Err("an app with this name already exists");
    }
    apps.push(app.clone());
    Ok(app)
}

pub fn remove_custom_app(apps: &mut Vec<WinApp>, id: &str) -> bool {
    let before = apps.len();
    apps.retain(|a| a.id != id);
    apps.len() != before
}

pub fn merge_apps(custom: &[WinApp]) -> Vec<WinApp> {
    let mut all = builtin_apps();
    all.extend(custom.iter().cloned());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_apps_are_all_valid() {
        let apps = builtin_apps();
        assert!(!apps.is_empty());
        for app in apps {
            assert_eq!(app.source, AppSource::Builtin);
            assert!(
                validate_app(&app).is_ok(),
                "invalid builtin app: {}",
                app.name
            );
        }
    }

    #[test]
    fn make_app_id_slugifies_cleanly() {
        assert_eq!(make_app_id("My Portable App!"), "custom-my-portable-app");
        assert_eq!(make_app_id("   "), "custom-app");
    }

    #[test]
    fn validate_app_rejects_bad_paths_and_control_chars() {
        let bad_ext = WinApp {
            id: "x".into(),
            name: "Bad".into(),
            path: r"C:\Tools\readme.txt".into(),
            args: String::new(),
            source: AppSource::Custom,
            portable: true,
        };
        assert!(validate_app(&bad_ext).is_err());

        let linux_path = WinApp {
            id: "x".into(),
            name: "Bad".into(),
            path: "/usr/bin/ls".into(),
            args: String::new(),
            source: AppSource::Custom,
            portable: true,
        };
        assert!(validate_app(&linux_path).is_err());

        let ctrl = WinApp {
            id: "x".into(),
            name: "Bad\nName".into(),
            path: r"C:\Tools\app.exe".into(),
            args: String::new(),
            source: AppSource::Custom,
            portable: true,
        };
        assert!(validate_app(&ctrl).is_err());
    }

    #[test]
    fn add_remove_and_merge_custom_apps() {
        let mut custom = Vec::new();
        let added = add_custom_app(
            &mut custom,
            "Notepad++ Portable".into(),
            r"C:\Portable\npp\notepad++.exe".into(),
            "-multiInst".into(),
            true,
        )
        .expect("should add valid portable app");
        assert_eq!(added.id, "custom-notepad-portable");
        assert!(added.portable);

        // duplicate rejected
        assert!(add_custom_app(
            &mut custom,
            "Notepad++ Portable".into(),
            r"C:\Portable\npp\notepad++.exe".into(),
            String::new(),
            true
        )
        .is_err());

        let merged = merge_apps(&custom);
        assert_eq!(merged.len(), builtin_apps().len() + 1);

        assert!(remove_custom_app(&mut custom, &added.id));
        assert!(!remove_custom_app(&mut custom, "nonexistent"));
        assert!(custom.is_empty());
    }

    #[test]
    fn save_and_load_custom_apps_roundtrip() {
        let dir = std::env::temp_dir().join(format!("winby-apps-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("apps.json");
        let mut apps = Vec::new();
        add_custom_app(
            &mut apps,
            "7-Zip FM".into(),
            r"C:\Program Files\7-Zip\7zFM.exe".into(),
            String::new(),
            false,
        )
        .unwrap();

        save_custom_apps(&path, &apps).unwrap();
        let loaded = load_custom_apps(&path).unwrap();
        assert_eq!(loaded, apps);

        let _ = fs::remove_dir_all(&dir);
    }
}
