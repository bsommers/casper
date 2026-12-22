# Casper Build Checkpoint

**Status:** COMPLETE — v0.1.0 release prepared locally; awaiting user confirmation to push `main` and `v0.1.0`
**Timestamp:** 2026-12-20
**Branch / HEAD:** `main...origin/main` (base commit `a0b8844`; `https://github.com/bsommers/casper`)

## Completed & Pushed Milestones

| Commit | Scope | Verification |
|---|---|---|
| `362b3db` | Full v0.1.0 Casper build (T01–T15), 60 brand assets (logos, icons, die-cut stickers, monitor & phone wallpapers), GitHub Pages showcase (`https://bsommers.github.io/casper/`), live `claude`/`agy` CLI check | Full Gate 3 `scripts/verify.sh` PASS `13/13` (`94.88%` line / `87.79%` branch, `0` skips) |
| `6134705` | Ghostly neon-grey Web UI theme + crisp White toggle; 17 upload extensions (`.adoc`, `.rst`, `.org`, `.pdf`, `.docx`, `.odt`, `.rtf`, `.tex`, etc.) + 12 export formats (`.txt`, `.md`, `.adoc`, `.html`, `.pdf`, `.docx`, `.odt`, `.rtf`, `.tex`, `.rst`, `.org`, `.json`); `GET /api/formats`, `POST /api/upload`, `POST /api/export` | Live 12-format round-trip + Full Gate 3 `scripts/verify.sh` PASS `13/13` (`94.49%` line / `87.23%` branch, `0` skips) |
| `50b97aa` | GitHub Pages Documentation Hub rendered/raw/download links | `scripts/verify.sh --quick` PASS `6/6` |
| `8ed5c99` | Fixed literal backticks in `docs/index.html`; shipped full CommonMark+GFM TS/JS renderer (`docs/md-render.ts`, `docs/md-render.js`) + local pre-renderer (`scripts/build_docs_html.py`) generating 19 static HTML pages under `docs/rendered/` + `tests/smoke/test_docs_render.py` | Node TS/JS parity suite + `scripts/verify.sh --quick` PASS `6/6` |
| `a0b8844` | Electron (`desktop/electron/`) and native Rust/GPUI (`desktop/gpui/`) desktop packaging, `.gitignore`, `README.md`, `scripts/scan_secrets_and_paths.sh`, `tests/smoke/test_hygiene.py`, checkpoint sync | `scripts/verify.sh --quick` PASS `6/6`, `scan_secrets_and_paths.sh`, `node --test` `5/5`, `cargo test` `8/8` |

## Completed Desktop Packaging & User-Global Install Details

User decisions verbatim:
- `"make another set of packaging for electron or similar compact cross-platform app; and a packaging for that new GPUI or something format for executables."`
- `"install this gpui executable for my user globally so I can run it from the ubuntu start menus"`
- `"make sure we have an icon for the executiable"`

### 1. `desktop/electron/` (committed in `a0b8844`)
- Files: `package.json`, `electron-builder.yml` (Linux AppImage/deb, macOS dmg/zip, Windows nsis/portable), `lib/backend.js`, `preload.js`, `main.js`, `build-desktop.sh`, `test/main.test.js`, `README.md`.
- Security: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `webSecurity: true`, `allowRunningInsecureContent: false`, loopback-only `will-navigate` & `setWindowOpenHandler`.
- Verified: `node --test desktop/electron/test/main.test.js` **5 passed; 0 failed; 0 skipped** (including live loopback `casper serve` -> `/api/options` round-trip).

### 2. `desktop/gpui/` (committed in `a0b8844`)
- Files: `Cargo.toml` (`gpui = "0.2.2"`, `libc = ">=0.2.150, <=0.2.189"`, `serde`, `serde_json`, compact LTO release profile), `Cargo.lock` (`libc v0.2.189`, `mio v1.2.4`), `build.rs`, `src/{main,app,backend,theme}.rs`, `packaging/{casper-gpui.desktop,Info.plist}`, `package.sh`, `README.md`.
- Dead ends & fixes recorded (do not reintroduce):
  1. `xattr 0.2.3` failed against `libc 0.2.191` (`ENOATTR` removed on Linux) -> pinned `libc = ">=0.2.150, <=0.2.189"` in `desktop/gpui/Cargo.toml` and updated `Cargo.lock` to `0.2.189`.
  2. `desktop/gpui/src/backend.rs` test literal `br#"{ "text": "## Status...` terminated early on `"##` -> changed delimiter to `br###" ... "###`.
  3. System lacked `libxkbcommon-x11-dev` symlink (`libxkbcommon-x11.so`), though `libxkbcommon-x11-0` (`libxkbcommon-x11.so.0`) was installed -> added `desktop/gpui/build.rs` fallback symlinking `$OUT_DIR/libxkbcommon-x11.so` to system `libxkbcommon-x11.so.0` only when `.pc`/`.so` is missing (zero `RPATH`/`RUNPATH` or machine-specific paths in binary).
  4. `WindowOptions` left `app_id: None`, preventing GNOME/Wayland dock icon matching -> set `app_id: Some(APP_NAME.to_string())` (`"casper-gpui"`) in `desktop/gpui/src/main.rs` to match `StartupWMClass=casper-gpui`.
- Verified:
  - `cargo test --manifest-path desktop/gpui/Cargo.toml`: **8 passed; 0 failed; 0 ignored** (6 pre-existing `dead_code` warnings in `src/backend.rs`).
  - `desktop/gpui/package.sh` (`cargo build --release --locked`): builds `desktop/gpui/target/dist/casper-gpui-v0.1.0-x86_64-linux.tar.gz` and `SHA256SUMS`.

### 3. User-Global Ubuntu Start Menu & Icon Install (`$HOME/.local/`)
- Binary & CLI backend: `$HOME/.local/bin/casper-gpui` (`0755`) and symlink `$HOME/.local/bin/casper -> <repo-root>/.venv/bin/casper`.
- Hicolor icon set under `$HOME/.local/share/icons/hicolor/`: `casper.png` at `16x16`, `24x24`, `32x32`, `48x48`, `64x64`, `128x128`, `192x192`, `256x256`, `512x512`, `1024x1024`, plus `scalable/apps/casper.svg`; icon cache rebuilt with `gtk-update-icon-cache -f -t`.
- Desktop launcher: `$HOME/.local/share/applications/casper-gpui.desktop` (`Name=Casper`, `Icon=casper`, `Path=<repo-root>`, `Categories=Office;WordProcessor;`, `StartupWMClass=casper-gpui`); validated with `desktop-file-validate` and refreshed with `update-desktop-database`.

## Working Tree, Environment & Guardrails

- **Release prep commit scope:** `CHANGELOG.md`, `docs/CHECKPOINT.md`, `docs/rendered/CHECKPOINT.html`, `scripts/stop.sh`, `tests/system/test_scripts.py` (local annotated tag `v0.1.0` created after Gate 3 `PASS 13/13`).
- **Verified Gate 3 (`2026-12-20`):** `scripts/verify.sh` -> **PASS `13/13` (`86s`, `skips=0`)**; coverage `94.51%` line (`5472/5790`, min `90%`) / `87.23%` branch (`2076/2380`, min `85%`).
- **Verified Desktop Packaging:** Electron `node --test desktop/electron/test/main.test.js` -> **5/5 passed**; GPUI `cargo test` -> **8/8 passed** (6 pre-existing `dead_code` warnings in `src/backend.rs`); `desktop/gpui/package.sh` -> `desktop/gpui/target/dist/casper-gpui-v0.1.0-x86_64-linux.tar.gz` (SHA256 `e440b725aaf27eaab6c4a0f75d12d8c747c575617328bedd2b241570c986a482`).
- **Fix recorded (do not reintroduce):** `scripts/stop.sh` and `_is_pid_alive` in `tests/system/test_scripts.py` now treat zombie (`Z`) processes in `/proc/<pid>/stat` as exited (and `stop.sh` rejects PID `<= 1`), fixing `test_tc040_start_stop_lifecycle_and_guards` inside PID namespaces/sandboxes without PID-1 reaping.
- **Intentionally untracked:** `authors/bill/` (7 local PDF articles; keep out of tracked files and watch `GC-08` brand-leakage checks). Keep `raw_inputs/`, `target/`, `.venv/`, `authors/*.local.yaml`, `desktop/electron/node_modules/`, `desktop/electron/dist/`, `desktop/gpui/target/` untracked.
- **Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, `node v26.8.1`, `npm 11.19.0`.
- **Active background processes / subagents:** None (`0` running).
- **Guardrails:** Never write absolute machine home paths into tracked files (`scripts/scan_secrets_and_paths.sh` rejects them). Do not include YAML frontmatter in `docs/CHECKPOINT.md` (`scripts/build_docs_html.py` treats `---` after text lines as Setext H2). Never push or publish tags/releases without explicit user confirmation.

## Next steps

1. After explicit user confirmation, push `main` and annotated tag `v0.1.0`:
   `git push origin main && git push origin v0.1.0`
2. Optional release assets: run `desktop/electron/build-desktop.sh` (requires network for `npm install`), then publish GitHub Release `v0.1.0` with `desktop/gpui/target/dist/casper-gpui-v0.1.0-x86_64-linux.tar.gz` and `SHA256SUMS`.
3. Next roadmap items: decide disposition of untracked `authors/bill/`, clean up the 6 `dead_code` warnings in `desktop/gpui/src/backend.rs` + add GPUI upload/export parity, then start `v0.2.0` (`REWRITE_RULES` expansion and ADR 0007 catalog-relative voice scoring).
