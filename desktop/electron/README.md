# Casper Desktop (Electron)

Compact cross-platform Electron wrapper that launches the local Casper web UI on an ephemeral `127.0.0.1` loopback port with hardened renderer isolation.

## Security Defaults

- `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `webSecurity: true`, `allowRunningInsecureContent: false`
- Preload exposes only `{ runtime: "electron", platform }` via `contextBridge`
- Navigation restricted strictly to `http://127.0.0.1:<port>` and `http://localhost:<port>`; external `https://` links open in the system browser; all other schemes (`file://`, non-loopback hosts, mismatched ports, userinfo URLs) are blocked

## Tests (No `npm install` Required)

```bash
cd desktop/electron
node --test test/*.test.js
```

## Development Launch

```bash
cd desktop/electron
npm install
npm start
```

Optional environment overrides:

- `CASPER_BIN`: explicit path to the `casper` executable
- `CASPER_DESKTOP_URL`: connect to an already-running loopback Casper server (e.g. `http://127.0.0.1:8731/`)

## Cross-Platform Packaging

```bash
cd desktop/electron
./build-desktop.sh          # auto-detect current OS
./build-desktop.sh linux    # AppImage + deb
./build-desktop.sh mac      # dmg + zip
./build-desktop.sh win      # nsis + portable
./build-desktop.sh dir      # unpacked directory
```

Packaged artifacts and `dist/SHA256SUMS` are written to `desktop/electron/dist/`.
