# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added
- Initial Rust workspace (`crates/winby-core`) and Tauri v2 (`src-tauri`) scaffold.
- Podman-first, SELinux-compatible core runtime model.
- Minimal Vite + TypeScript frontend shell.
- SemVer (`major.minor.patch`) bump script and automated tag/release CI/CD workflows (`.rpm`, `.deb`, `.AppImage`).
- Unit test and shell script test (`bats` + `shellcheck`) harness.
