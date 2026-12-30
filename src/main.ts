import { invoke } from "@tauri-apps/api/core";
import "./style.css";

interface AppInfo {
  name: string;
  version: string;
  default_runtime: string;
}

async function init(): Promise<void> {
  const versionEl = document.getElementById("app-version");
  const runtimeEl = document.getElementById("app-runtime");

  try {
    const info = await invoke<AppInfo>("get_app_info");
    if (versionEl) versionEl.textContent = `v${info.version}`;
    if (runtimeEl) runtimeEl.textContent = info.default_runtime;
  } catch {
    if (versionEl) versionEl.textContent = "unavailable";
    if (runtimeEl) runtimeEl.textContent = "podman";
  }
}

void init();
