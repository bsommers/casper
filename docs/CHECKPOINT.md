# Casper Build Checkpoint

**Status:** IN PROGRESS — Desktop Packaging & User-Global GPUI Install DONE & VERIFIED; awaiting final review, commit, and push
**Timestamp:** 2026-12-11
**Branch / HEAD:** `main...origin/main` at `8ed5c99` (`https://github.com/bsommers/casper`)

## Completed & Pushed Milestones

| Commit | Scope | Verification |
|---|---|---|
| `362b3db` | Full v0.1.0 Casper build (T01–T15), 60 brand assets (logos, icons, die-cut stickers, monitor & phone wallpapers), GitHub Pages showcase (`https://bsommers.github.io/casper/`), live `claude`/`agy` CLI check | Full Gate 3 `scripts/verify.sh` PASS `13/13` (`94.88%` line / `87.79%` branch, `0` skips) |
| `6134705` | Ghostly neon-grey Web UI theme + crisp White toggle; 17 upload extensions (`.adoc`, `.rst`, `.org`, `.pdf`, `.docx`, `.odt`, `.rtf`, `.tex`, etc.) + 12 export formats (`.txt`, `.md`, `.adoc`, `.html`, `.pdf`, `.docx`, `.odt`, `.rtf`, `.tex`, `.rst`, `.org`, `.json`); `GET /api/formats`, `POST /api/upload`, `POST /api/export` | Live 12-format round-trip + Full Gate 3 `scripts/verify.sh` PASS `13/13` (`94.49%` line / `87.23%` branch, `0` skips) |
| `50b97aa` | GitHub Pages Documentation Hub rendered/raw/download links | `scripts/verify.sh --quick` PASS `6/6` |
| `8ed5c99` | Fixed literal backticks in `docs/index.html`; shipped full CommonMark+GFM TS/JS renderer (`docs/md-render.ts`, `docs/md-render.js`) + local pre-renderer (`scripts/build_docs_html.py`) generating 19 static HTML pages under `docs/rendered/` + `tests/smoke/test_docs_render.py` | Node TS/JS parity suite + `scripts/verify.sh --quick` PASS `6/6` |

## Active Uncommitted Work (Desktop Packaging & User Install)

User decisions verbatim:
- `"make another set of packaging for electron or similar compact cross-platform app; and a packaging for that new GPUI or something format for executables."`
- `"install this gpui executable for my user globally so I can run it from the ubuntu start menus"`
- `"make sure we have an icon for the executiable"`

### 1. `desktop/electron/` — DONE & VERIFIED (uncommitted)
- Files: `package.json`, `electron-builder.yml` (Linux AppImage/deb, macOS dmg/zip, Windows nsis/portable), `lib/backend.js`, `preload.js`, `main.js`, `build-desktop.sh`, `test/main.test.js`, `README.md`.
- Security: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `webSecurity: true`, `allowRunningInsecureContent: false`, loopback-only `will-navigate` & `setWindowOpenHandler`.
- Verified: `node --test desktop/electron/test/main.test.js` **5 passed; 0 failed; 0 skipped** (including live loopback `casper serve` -> `/api/options` round-trip).

### 2. `desktop/gpui/` — DONE & VERIFIED (uncommitted)
- Files: `Cargo.toml` (`gpui = "0.2.2"`, `libc = ">=0.2.150, <=0.2.189"`, `serde`, `serde_json`, compact LTO release profile), `Cargo.lock` (`libc v0.2.189`, `mio v1.2.4`), `build.rs`, `src/{main,app,backend,theme}.rs`, `packaging/{casper-gpui.desktop,Info.plist}`, `package.sh`, `README.md`.
- Dead ends & fixes recorded:
  1. `xattr 0.2.3` failed against `libc 0.2.191` (`ENOATTR` removed on Linux) -> pinned `libc = ">=0.2.150, <=0.2.189"` in `desktop/gpui/Cargo.toml` and updated `Cargo.lock` to `0.2.189`.
  2. `desktop/gpui/src/backend.rs` test literal `br#"{ "text": "## Status...` terminated early on `"##` -> changed delimiter to `br###" ... "###`.
  3. System lacked `libxkbcommon-x11-dev` symlink (`libxkbcommon-x11.so`), though `libxkbcommon-x11-0` (`libxkbcommon-x11.so.0`) was installed -> added `desktop/gpui/build.rs` fallback symlinking `$OUT_DIR/libxkbcommon-x11.so` to system `libxkbcommon-x11.so.0` only when `.pc`/`.so` is missing (zero `RPATH`/`RUNPATH` or machine-specific paths in binary).
  4. `WindowOptions` left `app_id: None`, preventing GNOME/Wayland dock icon matching -> set `app_id: Some(APP_NAME.to_string())` (`"casper-gpui"`) in `desktop/gpui/src/main.rs` to match `StartupWMClass=casper-gpui`.
- Verified:
  - `cargo test --manifest-path desktop/gpui/Cargo.toml`: **8 passed; 0 failed; 0 ignored** (6 pre-existing `dead_code` warnings in `src/backend.rs`).
  - `bash -n desktop/gpui/package.sh` & `desktop/gpui/package.sh` (`cargo build --release --locked`): PASS.
  - Packaged tarball: `desktop/gpui/target/dist/casper-gpui-v0.1.0-x86_64-linux.tar.gz`, `SHA256SUMS`: `7c2849764deeee32a8ebb7a75a8f6f6179d61c84c99bcd34fe1515ad6357c1dc`.

### 3. User-Global Ubuntu Start Menu & Icon Install (`$HOME/.local/`)
- Binary & CLI backend: `$HOME/.local/bin/casper-gpui` (`12205672` bytes, `0755`) and symlink `$HOME/.local/bin/casper -> <repo-root>/.venv/bin/casper`.
- Hicolor icon set under `$HOME/.local/share/icons/hicolor/`: `casper.png` at `16x16`, `24x24`, `32x32`, `48x48`, `64x64`, `128x128`, `192x192`, `256x256`, `512x512`, `1024x1024`, plus `scalable/apps/casper.svg`; icon cache rebuilt with `gtk-update-icon-cache -f -t`.
- Desktop launcher: `$HOME/.local/share/applications/casper-gpui.desktop` (`Name=Casper`, `Icon=casper`, `Path=<repo-root>`, `Categories=Office;WordProcessor;`, `StartupWMClass=casper-gpui`); validated cleanly with `desktop-file-validate` (0 errors/hints) and refreshed with `update-desktop-database`.
- Global verification from `/tmp`: `casper-gpui --version` -> `casper-gpui 0.1.0`; `casper-gpui --smoke --backend-url http://127.0.0.1:<port>` -> `OK casper-gpui 0.1.0`.

### 4. Hygiene & Working Tree State
- Modified tracked files: `.gitignore`, `README.md`, `docs/CHECKPOINT.md`, `docs/rendered/CHECKPOINT.html`, `scripts/scan_secrets_and_paths.sh`, `tests/smoke/test_hygiene.py`.
- Untracked: `desktop/`, plus local `authors/bill/` (note: keep `raw_inputs/`, `target/`, `.venv/`, `authors/*.local.yaml`, `desktop/electron/node_modules/`, `desktop/electron/dist/`, `desktop/gpui/target/` untracked).

## Environment & Background Services

- **Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, `node v26.8.1`, `npm 11.19.0`.
- **Active background processes / subagents:** None (`0` running).
- **Important guardrails:** Never write absolute machine home paths into tracked files (`scripts/scan_secrets_and_paths.sh` rejects them). Re-confirm git commit/push scope (especially `authors/bill/` exclusion) before committing or pushing.

## Next steps

1. `git status -sb`
2. `scripts/verify.sh --quick && bash scripts/scan_secrets_and_paths.sh`
3. `node --test desktop/electron/test/main.test.js && cargo test --manifest-path desktop/gpui/Cargo.toml`
4. Review `git diff`, stage intended files (`desktop/electron/`, `desktop/gpui/`, `.gitignore`, `README.md`, `docs/CHECKPOINT.md`, `docs/rendered/CHECKPOINT.html`, `scripts/scan_secrets_and_paths.sh`, `tests/smoke/test_hygiene.py`), commit, and push once confirmed by the user.
