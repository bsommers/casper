"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { app, BrowserWindow, shell } = require("electron");
const {
  HARDENED_WEB_PREFERENCES,
  isAllowedNavigationUrl,
  pickFreePort,
  spawnCasperServer,
  stopCasperServer,
  waitForReady,
} = require("./lib/backend");

const REPO_ROOT = path.resolve(__dirname, "..", "..");

let backendProcess = null;
let mainWindow = null;
let shuttingDown = false;

function resolveIconPath() {
  const candidates = [];
  if (app.isPackaged && process.resourcesPath) {
    candidates.push(path.join(process.resourcesPath, "brand", "icon-512x512.png"));
  }
  candidates.push(path.join(REPO_ROOT, "docs", "brand", "icon-512x512.png"));
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return undefined;
}

function isExternalHttpsUrl(rawUrl) {
  try {
    const parsed = new URL(rawUrl);
    return parsed.protocol === "https:" && !parsed.username && !parsed.password;
  } catch {
    return false;
  }
}

function parseDesktopUrlOverride(rawUrl) {
  let parsed;
  try {
    parsed = new URL(rawUrl);
  } catch {
    throw new Error(`Invalid CASPER_DESKTOP_URL: ${rawUrl}`);
  }
  const port = Number.parseInt(parsed.port, 10);
  if (!isAllowedNavigationUrl(rawUrl, port)) {
    throw new Error(`CASPER_DESKTOP_URL must target http://127.0.0.1:<port> or http://localhost:<port>: ${rawUrl}`);
  }
  return { url: rawUrl, port };
}

async function shutdownBackend() {
  if (shuttingDown) {
    return;
  }
  shuttingDown = true;
  const child = backendProcess;
  backendProcess = null;
  if (child) {
    await stopCasperServer(child);
  }
}

function createWindow(targetUrl, port) {
  const win = new BrowserWindow({
    width: 1320,
    height: 860,
    backgroundColor: "#0e121a",
    icon: resolveIconPath(),
    webPreferences: {
      ...HARDENED_WEB_PREFERENCES,
      preload: path.join(__dirname, "preload.js"),
    },
  });

  win.webContents.on("will-navigate", (event, navigationUrl) => {
    if (isAllowedNavigationUrl(navigationUrl, port)) {
      return;
    }
    event.preventDefault();
    if (isExternalHttpsUrl(navigationUrl)) {
      void shell.openExternal(navigationUrl);
    }
  });

  win.webContents.setWindowOpenHandler(({ url }) => {
    if (isAllowedNavigationUrl(url, port)) {
      return {
        action: "allow",
        overrideBrowserWindowOptions: {
          width: 1320,
          height: 860,
          backgroundColor: "#0e121a",
          icon: resolveIconPath(),
          webPreferences: {
            ...HARDENED_WEB_PREFERENCES,
            preload: path.join(__dirname, "preload.js"),
          },
        },
      };
    }
    if (isExternalHttpsUrl(url)) {
      void shell.openExternal(url);
    }
    return { action: "deny" };
  });

  win.on("closed", () => {
    mainWindow = null;
  });

  void win.loadURL(targetUrl);
  return win;
}

async function startDesktop() {
  const override = typeof process.env.CASPER_DESKTOP_URL === "string"
    ? process.env.CASPER_DESKTOP_URL.trim()
    : "";

  let port;
  let targetUrl;

  if (override) {
    const parsed = parseDesktopUrlOverride(override);
    port = parsed.port;
    targetUrl = parsed.url;
  } else {
    port = await pickFreePort();
    targetUrl = `http://127.0.0.1:${port}/`;
    backendProcess = spawnCasperServer(REPO_ROOT, port);
    backendProcess.on("exit", () => {
      backendProcess = null;
    });
    await waitForReady(port, 15000);
  }

  mainWindow = createWindow(targetUrl, port);
}

app.on("before-quit", (event) => {
  if (backendProcess && !shuttingDown) {
    event.preventDefault();
    void shutdownBackend().finally(() => {
      app.quit();
    });
  }
});

app.on("window-all-closed", () => {
  void shutdownBackend().finally(() => {
    app.quit();
  });
});

for (const sig of ["SIGINT", "SIGTERM"]) {
  process.on(sig, () => {
    void shutdownBackend().finally(() => {
      app.quit();
    });
  });
}

app.whenReady().then(
  () => startDesktop(),
  (err) => {
    console.error("Failed to start Casper desktop:", err);
    void shutdownBackend().finally(() => {
      app.exit(1);
    });
  }
);
