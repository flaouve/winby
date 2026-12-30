# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.4] - 2026-12-30

### Fixed
- **AppImage Host Library Isolation (`winby-core::env::host_command`):** Stripped AppImage-injected `/.mount_` / `APPDIR` entries from `LD_LIBRARY_PATH` (and cleared `LD_PRELOAD` / GTK module vars when inside an AppImage) before spawning host binaries (`podman`, `xfreerdp3`, `xfreerdp`, `which`, `getenforce`). Fixes `podman: symbol lookup error: undefined symbol: seccomp_export_bpf_mem` caused by the AppImage bundling an older `libseccomp.so.2`.

## [0.2.3] - 2026-12-30

### Changed
- **App Icon:** Replaced placeholder square icons with the official Winby mascot icon across Tauri bundle targets (`32x32`, `128x128`, `128x128@2x`, `512x512`) and the app header (`public/icon.png`).

## [0.2.2] - 2026-12-30

### Fixed
- **AppImage SquashFS Payload Preservation:** Patched `.upd_info` in-place at ELF `sh_offset` in `scripts/embed-appimage-update.sh` instead of using `objcopy --update-section`, preventing `objcopy` from stripping the appended Type-2 AppImage SquashFS payload (fixes 922 KiB broken AppImage in `v0.2.1`).

## [0.2.1] - 2026-12-30

### Added
- **AppImage Auto-Update (Gear Lever / AppImageUpdate compatible):**
  - Added `scripts/embed-appimage-update.sh` (with `bats` + `shellcheck` tests) to embed `gh-releases-zsync|flaouve|winby|latest|Winby_*_amd64.AppImage.zsync` into the AppImage ELF `.upd_info` section and generate the matching `.zsync` file.
  - Updated `.github/workflows/release.yml` to install `zsync`/`binutils`, embed update metadata into every released AppImage, verify `.upd_info` via `readelf`, and publish `*.AppImage.zsync` alongside `.AppImage`, `.deb`, and `.rpm`.

## [0.2.0] - 2026-12-30

### Added
- **Windows Setup & Podman Orchestration (`winby-core::config`, `winby-core::podman`, `winby-core::env`):**
  - Install/configure `dockur/windows` via Podman with KVM, localhost-only port bindings (`127.0.0.1:47270`, `127.0.0.1:47273`), and SELinux bind-mount labels (`:Z` for storage/oem, `:z` for shared home).
  - Container start/stop/status/logs Tauri commands and owner-only (`0600`) config persistence.
  - System readiness check (`podman`, `xfreerdp3`/`xfreerdp`, `/dev/kvm`, SELinux mode).
- **Single-Window Desktop & RemoteApp (`winby-core::freerdp`):**
  - Launch full Windows desktop in a single clean FreeRDP 3 window.
  - Launch individual Windows applications as native-like single windows via FreeRDP RemoteApp.
- **Built-in & Custom/Portable `.exe` App Library (`winby-core::apps`):**
  - Pre-seeded built-in Windows apps (File Explorer, Notepad, Paint, Task Manager, CMD, PowerShell, Calculator).
  - Add, persist, launch, and remove custom/portable `.exe`/`.msc`/`.bat` applications with strict validation.
- **Minimal TypeScript MVP UI:** Tabs for **Windows & Setup**, **Apps**, and **Add App (.exe)** using safe DOM APIs (no `innerHTML`, no `.js`).
- **Tests:** Expanded unit test suite to 29 passing Rust tests (`27` in `winby-core`, `2` in `winby`).

## [0.1.0] - 2026-12-30

### Added
- Initial Rust workspace (`crates/winby-core`) and Tauri v2 (`src-tauri`) scaffold.
- Podman-first, SELinux-compatible core runtime model.
- Minimal Vite + TypeScript frontend shell.
- SemVer (`major.minor.patch`) bump script and automated tag/release CI/CD workflows (`.rpm`, `.deb`, `.AppImage`).
- Unit test and shell script test (`bats` + `shellcheck`) harness.
