import { invoke } from "@tauri-apps/api/core";
import "./style.css";

interface AppInfo {
  name: string;
  version: string;
  default_runtime: string;
}

interface EnvReport {
  podman_available: boolean;
  docker_available: boolean;
  freerdp_bin: string | null;
  kvm_available: boolean;
  selinux_mode: string;
  ready_for_mvp: boolean;
}

interface WinbyConfig {
  container_name: string;
  image: string;
  windows_version: "11" | "11l" | "10" | "10l";
  ram_gb: number;
  cpu_cores: number;
  disk_gb: number;
  username: string;
  password: string;
  language: string;
  share_home: boolean;
  novnc_port: number;
  rdp_port: number;
  data_dir: string;
}

interface WinApp {
  id: string;
  name: string;
  path: string;
  args: string;
  source: "builtin" | "custom";
  portable: boolean;
}

let currentConfig: WinbyConfig | null = null;

function byId<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) throw new Error(`Missing element: #${id}`);
  return el as T;
}

function showMessage(text: string, kind: "ok" | "err"): void {
  const el = byId<HTMLParagraphElement>("message");
  el.textContent = text;
  el.className = `message ${kind}`;
}

function renderEnv(report: EnvReport): void {
  const grid = byId<HTMLDivElement>("env-grid");
  grid.replaceChildren();
  const entries: Array<[string, string, boolean]> = [
    ["Podman", report.podman_available ? "OK" : "Missing", report.podman_available],
    ["FreeRDP", report.freerdp_bin ?? "Missing", report.freerdp_bin !== null],
    ["/dev/kvm", report.kvm_available ? "OK" : "Missing", report.kvm_available],
    ["SELinux", report.selinux_mode, true],
  ];
  for (const [label, value, ok] of entries) {
    const item = document.createElement("div");
    item.className = "env-item";
    const keySpan = document.createElement("span");
    keySpan.textContent = label;
    const valSpan = document.createElement("strong");
    valSpan.textContent = value;
    valSpan.style.color = ok ? "var(--ok)" : "var(--err)";
    item.append(keySpan, valSpan);
    grid.append(item);
  }
}

function renderStatus(state: string): void {
  const badge = byId<HTMLSpanElement>("container-status");
  badge.textContent = state;
  badge.className =
    state === "running"
      ? "badge badge-ok"
      : state === "stopped"
        ? "badge badge-err"
        : "badge badge-muted";
}

function populateConfigForm(cfg: WinbyConfig): void {
  currentConfig = cfg;
  byId<HTMLSelectElement>("cfg-version").value = cfg.windows_version;
  byId<HTMLInputElement>("cfg-ram").value = String(cfg.ram_gb);
  byId<HTMLInputElement>("cfg-cpu").value = String(cfg.cpu_cores);
  byId<HTMLInputElement>("cfg-disk").value = String(cfg.disk_gb);
  byId<HTMLInputElement>("cfg-user").value = cfg.username;
  byId<HTMLInputElement>("cfg-pass").value = cfg.password;
  byId<HTMLInputElement>("cfg-lang").value = cfg.language;
  byId<HTMLInputElement>("cfg-datadir").value = cfg.data_dir;
  byId<HTMLInputElement>("cfg-share-home").checked = cfg.share_home;
  byId<HTMLSpanElement>("novnc-port-label").textContent = String(cfg.novnc_port);
}

function readConfigForm(): WinbyConfig {
  const base: WinbyConfig = currentConfig ?? {
    container_name: "winby-windows",
    image: "ghcr.io/dockur/windows:6.03",
    windows_version: "11",
    ram_gb: 4,
    cpu_cores: 4,
    disk_gb: 64,
    username: "winby",
    password: "",
    language: "English",
    share_home: true,
    novnc_port: 47270,
    rdp_port: 47273,
    data_dir: "",
  };
  return {
    ...base,
    windows_version: byId<HTMLSelectElement>("cfg-version").value as WinbyConfig["windows_version"],
    ram_gb: Number(byId<HTMLInputElement>("cfg-ram").value),
    cpu_cores: Number(byId<HTMLInputElement>("cfg-cpu").value),
    disk_gb: Number(byId<HTMLInputElement>("cfg-disk").value),
    username: byId<HTMLInputElement>("cfg-user").value,
    password: byId<HTMLInputElement>("cfg-pass").value,
    language: byId<HTMLInputElement>("cfg-lang").value,
    data_dir: byId<HTMLInputElement>("cfg-datadir").value,
    share_home: byId<HTMLInputElement>("cfg-share-home").checked,
  };
}

function renderApps(apps: WinApp[]): void {
  const list = byId<HTMLDivElement>("apps-list");
  list.replaceChildren();
  for (const app of apps) {
    const card = document.createElement("div");
    card.className = "app-card";

    const title = document.createElement("div");
    title.className = "app-title";
    title.textContent = app.portable ? `${app.name} (Portable)` : app.name;

    const pathEl = document.createElement("div");
    pathEl.className = "app-path";
    pathEl.textContent = app.args ? `${app.path} ${app.args}` : app.path;

    const actions = document.createElement("div");
    actions.className = "actions";

    const launchBtn = document.createElement("button");
    launchBtn.type = "button";
    launchBtn.className = "btn btn-primary";
    launchBtn.textContent = "Launch";
    launchBtn.addEventListener("click", () => {
      void (async () => {
        try {
          await invoke("launch_app", { id: app.id });
          showMessage(`Launched ${app.name}`, "ok");
        } catch (err) {
          showMessage(String(err), "err");
        }
      })();
    });
    actions.append(launchBtn);

    if (app.source === "custom") {
      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "btn btn-danger";
      delBtn.textContent = "Remove";
      delBtn.addEventListener("click", () => {
        void (async () => {
          try {
            await invoke("remove_app", { id: app.id });
            await refreshApps();
            showMessage(`Removed ${app.name}`, "ok");
          } catch (err) {
            showMessage(String(err), "err");
          }
        })();
      });
      actions.append(delBtn);
    }

    card.append(title, pathEl, actions);
    list.append(card);
  }
}

async function refreshStatus(): Promise<void> {
  const status = await invoke<string>("get_container_status");
  renderStatus(status);
}

async function refreshApps(): Promise<void> {
  const apps = await invoke<WinApp[]>("list_apps");
  renderApps(apps);
}

function setupTabs(): void {
  const tabs = document.querySelectorAll<HTMLButtonElement>(".tab");
  tabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      const target = tab.dataset.tab;
      tabs.forEach((t) => t.classList.toggle("active", t === tab));
      document.querySelectorAll<HTMLElement>(".panel").forEach((panel) => {
        panel.classList.toggle("hidden", panel.id !== `tab-${target}`);
      });
    });
  });
}

function bindEvents(): void {
  byId("btn-refresh").addEventListener("click", () => {
    void refreshStatus().catch((err) => showMessage(String(err), "err"));
  });

  byId("btn-start").addEventListener("click", () => {
    void (async () => {
      try {
        await invoke("start_windows");
        showMessage("Windows container started.", "ok");
        await refreshStatus();
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId("btn-stop").addEventListener("click", () => {
    void (async () => {
      try {
        await invoke("stop_windows");
        showMessage("Windows container stopped.", "ok");
        await refreshStatus();
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId("btn-desktop").addEventListener("click", () => {
    void (async () => {
      try {
        await invoke("launch_desktop");
        showMessage("Opened Windows Desktop in FreeRDP.", "ok");
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId("btn-logs").addEventListener("click", () => {
    void (async () => {
      try {
        const logs = await invoke<string>("get_container_logs", { tail: 100 });
        byId<HTMLPreElement>("logs-box").textContent = logs || "(empty logs)";
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId("btn-save-cfg").addEventListener("click", () => {
    void (async () => {
      try {
        const cfg = readConfigForm();
        await invoke("save_config_cmd", { config: cfg });
        currentConfig = cfg;
        showMessage("Configuration saved.", "ok");
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId<HTMLFormElement>("setup-form").addEventListener("submit", (event) => {
    event.preventDefault();
    void (async () => {
      try {
        const cfg = readConfigForm();
        await invoke("install_windows", { config: cfg });
        currentConfig = cfg;
        showMessage("Windows container created and started.", "ok");
        await refreshStatus();
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });

  byId<HTMLFormElement>("add-app-form").addEventListener("submit", (event) => {
    event.preventDefault();
    void (async () => {
      try {
        const name = byId<HTMLInputElement>("app-name").value;
        const path = byId<HTMLInputElement>("app-path").value;
        const args = byId<HTMLInputElement>("app-args").value;
        const portable = byId<HTMLInputElement>("app-portable").checked;
        await invoke("add_app", { name, path, args, portable });
        byId<HTMLFormElement>("add-app-form").reset();
        byId<HTMLInputElement>("app-portable").checked = true;
        await refreshApps();
        showMessage(`Added ${name}.`, "ok");
      } catch (err) {
        showMessage(String(err), "err");
      }
    })();
  });
}

async function init(): Promise<void> {
  setupTabs();
  bindEvents();

  try {
    const info = await invoke<AppInfo>("get_app_info");
    byId<HTMLSpanElement>("app-version").textContent = `v${info.version}`;
    const env = await invoke<EnvReport>("check_environment");
    renderEnv(env);
    const cfg = await invoke<WinbyConfig>("get_config");
    populateConfigForm(cfg);
    await refreshStatus();
    await refreshApps();
  } catch (err) {
    showMessage(String(err), "err");
  }
}

void init();
