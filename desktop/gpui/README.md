# Casper Native GPUI Desktop Client

Native GPU-accelerated desktop executable for **Casper — The Friendly Ghostwriter**, built with Rust and `gpui = "0.2.2"`.

## Architecture & Security

- **Localhost-only loopback HTTP/1.1 (`127.0.0.1`)**: Uses pure `std::net::TcpStream` with strict loopback host validation. Non-loopback URLs are rejected.
- **Automatic sidecar management**: Unless `--backend-url` is provided, `casper-gpui` allocates an ephemeral port on `127.0.0.1`, launches `casper serve --host 127.0.0.1 --port <port>`, waits for `/api/options`, and terminates the sidecar cleanly on exit.
- **Themes**: Built-in **Ghostly Neon-Grey** dark theme and **Crisp White** light theme with instant runtime toggle.

## Prerequisites

- **Rust**: 1.85+ (`cargo`, `rustc`)
- **Casper CLI**: installed in repo `.venv/bin/casper`, on `PATH`, or pointed to via `CASPER_BIN`
- **Linux system libraries**: Vulkan/OpenGL drivers, Wayland/X11, `libxkbcommon`, `fontconfig`
- **macOS**: Xcode Command Line Tools (Metal rendering)
- **Windows**: MSVC build tools (DirectX rendering)

## Build & Test

```bash
cargo test --manifest-path desktop/gpui/Cargo.toml
cargo build --release --manifest-path desktop/gpui/Cargo.toml
```

## Run & Headless Smoke Check

```bash
# Version & headless CI smoke check (no display required)
desktop/gpui/target/release/casper-gpui --version
desktop/gpui/target/release/casper-gpui --smoke

# Optional live loopback probe during smoke check
desktop/gpui/target/release/casper-gpui --smoke --backend-url http://127.0.0.1:8731

# Launch native window (auto-spawns local Casper sidecar)
desktop/gpui/target/release/casper-gpui

# Or attach to an already-running local Casper server
desktop/gpui/target/release/casper-gpui --backend-url http://127.0.0.1:8731
```

## Packaging

### Linux & macOS

```bash
desktop/gpui/package.sh
```

Produces `desktop/gpui/target/dist/casper-gpui-v0.1.0-<arch>-<os>.tar.gz` and `SHA256SUMS` containing the release binary, `README.md`, app icon, `packaging/casper-gpui.desktop` (Linux), and `packaging/Info.plist` (macOS `.app` bundle metadata).

### macOS `.app` Bundle Assembly

```bash
mkdir -p Casper.app/Contents/MacOS Casper.app/Contents/Resources
cp desktop/gpui/target/release/casper-gpui Casper.app/Contents/MacOS/
cp desktop/gpui/packaging/Info.plist Casper.app/Contents/
cp docs/brand/icon-512x512.png Casper.app/Contents/Resources/casper.png
```

### Windows

```powershell
cargo build --release --locked --manifest-path desktop/gpui/Cargo.toml
desktop/gpui/target/release/casper-gpui.exe --version
desktop/gpui/target/release/casper-gpui.exe --smoke
```
