# Changelog

All notable changes to Casper are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v0.1.0] - 2026-12-20

### Added

- **Core ghostwriting toolkit (`362b3db`):** Local-first, deterministic library (`casper.*`), CLI (`casper`), and localhost-only Web UI (`casper serve`) backed by the 10-command core (`commands.py`) and strict Rank 1–8 module DAG.
  - Multi-format source ingestion, NetworkX fact graph extraction, structure planning, and audience/modality adaptation.
  - 32-feature profile-relative voice conformance scoring and three-layer author profiles (`<id>.yaml`, `<id>.curated.yaml`, gitignored mode-`0600` `<id>.local.yaml`) with tamper guard.
  - Fact-cited realization via offline rule-based engine (`backend="rules"`) and opt-in external CLI writers (`claude`, `agy`) with zero in-process LLM or Hugging Face SDKs.
  - Dual-mode fidelity validation (`STRICT` / `ASSISTED`) enforcing zero-invention fact traceability, numeric/proper-noun grounding, and polarity checks.
- **Brand kit & GitHub Pages showcase (`362b3db`):** Deterministic generator (`scripts/build_brand.py`) producing 60 SVG/PNG/ICO brand assets (logos, favicons, icons, die-cut stickers, and desktop/phone wallpapers) and the `docs/` showcase site.
- **Web UI themes & 12-format I/O (`6134705`):** Ghostly neon-grey dark theme with Crisp White toggle, 17-extension document upload (`POST /api/upload`), and 12-format export (`GET /api/formats`, `POST /api/export`: `.txt`, `.md`, `.adoc`, `.html`, `.pdf`, `.docx`, `.odt`, `.rtf`, `.tex`, `.rst`, `.org`, `.json`).
- **Documentation Hub & static HTML pre-renderer (`50b97aa`, `8ed5c99`):** CommonMark+GFM TS/JS renderer (`docs/md-render.ts`, `docs/md-render.js`) and deterministic Python pre-renderer (`scripts/build_docs_html.py` -> `docs/rendered/`) with raw Markdown and download links plus `tests/smoke/test_docs_render.py`.
- **Desktop packaging (`a0b8844`):** Two localhost-only (`127.0.0.1`) desktop targets:
  - Hardened Electron cross-platform wrapper (`desktop/electron/`) with `electron-builder` configs for Linux (`AppImage`/`deb`), macOS (`dmg`/`zip`), and Windows (`nsis`/`portable`).
  - Native Rust/GPUI desktop executable (`desktop/gpui/`) with automatic `127.0.0.1` sidecar lifecycle, runtime theme toggle, `--smoke` check, Linux `libxkbcommon-x11` build fallback, Wayland/X11 `app_id`, and `package.sh` tarball packaging.

### Security

- Localhost-only web server binding (`127.0.0.1`) and SSRF-guarded loader URL fetching.
- Strict Electron renderer isolation (`contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `webSecurity: true`, loopback-only navigation).
- Strict IPv4 loopback validation in the native GPUI client HTTP layer.
- Automated secret/path scanning (`scripts/scan_secrets_and_paths.sh`) and privacy/constraint checks (`tests/security/`).

### Verified

- Version parity at `0.1.0` across `pyproject.toml`, `src/casper/__init__.py`, `desktop/electron/package.json`, and `desktop/gpui/Cargo.toml`.
- Verified via `scripts/verify.sh` (all 8 test tiers + lint, mypy, spec/brand/docs sync, secret scan, and coverage tripwires `>=90%` line / `>=85%` branch), `node --test desktop/electron/test/main.test.js`, `cargo test --manifest-path desktop/gpui/Cargo.toml`, and `desktop/gpui/package.sh`.
