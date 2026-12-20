"use strict";

const { spawn } = require("node:child_process");
const fs = require("node:fs");
const http = require("node:http");
const net = require("node:net");
const path = require("node:path");

const HARDENED_WEB_PREFERENCES = Object.freeze({
  contextIsolation: true,
  nodeIntegration: false,
  sandbox: true,
  webSecurity: true,
  allowRunningInsecureContent: false,
});

function pickFreePort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.unref();
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      if (!addr || typeof addr === "string") {
        server.close(() => reject(new Error("Failed to determine ephemeral port")));
        return;
      }
      const { port } = addr;
      server.close((err) => {
        if (err) reject(err);
        else resolve(port);
      });
    });
  });
}

function resolveCasperCommand(repoRoot, env = process.env) {
  const override = env && typeof env.CASPER_BIN === "string" ? env.CASPER_BIN.trim() : "";
  if (override) {
    return { command: override, baseArgs: [] };
  }

  if (repoRoot) {
    const venvBinCandidates = [
      path.join(repoRoot, ".venv", "bin", "casper"),
      path.join(repoRoot, ".venv", "Scripts", "casper.exe"),
    ];
    for (const candidate of venvBinCandidates) {
      if (fs.existsSync(candidate)) {
        return { command: candidate, baseArgs: [] };
      }
    }

    const venvPythonCandidates = [
      path.join(repoRoot, ".venv", "bin", "python"),
      path.join(repoRoot, ".venv", "Scripts", "python.exe"),
    ];
    for (const candidate of venvPythonCandidates) {
      if (fs.existsSync(candidate)) {
        return { command: candidate, baseArgs: ["-m", "casper.cli"] };
      }
    }
  }

  return { command: "casper", baseArgs: [] };
}

function isAllowedNavigationUrl(rawUrl, port) {
  if (typeof rawUrl !== "string" || !rawUrl.trim()) {
    return false;
  }
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    return false;
  }

  let parsed;
  try {
    parsed = new URL(rawUrl);
  } catch {
    return false;
  }

  if (parsed.protocol !== "http:") {
    return false;
  }
  if (parsed.username !== "" || parsed.password !== "") {
    return false;
  }
  // Reject raw userinfo markers in the authority segment (e.g. empty "@" prefix).
  const withoutScheme = rawUrl.slice("http://".length);
  const authority = withoutScheme.split(/[/?#]/, 1)[0];
  if (authority.includes("@")) {
    return false;
  }

  const host = parsed.hostname.toLowerCase();
  if (host !== "127.0.0.1" && host !== "localhost") {
    return false;
  }
  if (parsed.port !== String(port)) {
    return false;
  }

  return true;
}

function probeReadyOnce(port, requestTimeoutMs) {
  return new Promise((resolve) => {
    const req = http.request(
      {
        hostname: "127.0.0.1",
        port,
        path: "/api/options",
        method: "GET",
        headers: {
          Host: `127.0.0.1:${port}`,
        },
        timeout: requestTimeoutMs,
      },
      (res) => {
        res.resume();
        resolve(res.statusCode === 200);
      }
    );
    req.on("timeout", () => {
      req.destroy();
      resolve(false);
    });
    req.on("error", () => resolve(false));
    req.end();
  });
}

async function waitForReady(port, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  const pollIntervalMs = 150;

  while (Date.now() < deadline) {
    const remaining = Math.max(100, deadline - Date.now());
    const ready = await probeReadyOnce(port, Math.min(1000, remaining));
    if (ready) {
      return true;
    }
    const sleepMs = Math.min(pollIntervalMs, Math.max(0, deadline - Date.now()));
    if (sleepMs > 0) {
      await new Promise((r) => setTimeout(r, sleepMs));
    }
  }

  throw new Error(`Casper server on 127.0.0.1:${port} did not become ready within ${timeoutMs}ms`);
}

function spawnCasperServer(repoRoot, port, extraEnv = {}) {
  const mergedEnv = { ...process.env, ...extraEnv };
  const { command, baseArgs } = resolveCasperCommand(repoRoot, mergedEnv);
  const args = [...baseArgs, "serve", "--host", "127.0.0.1", "--port", String(port)];

  return spawn(command, args, {
    cwd: repoRoot,
    env: mergedEnv,
    shell: false,
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
}

function stopCasperServer(child, timeoutMs = 5000) {
  if (!child || child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve();
  }

  return new Promise((resolve) => {
    let settled = false;
    const finish = () => {
      if (settled) return;
      settled = true;
      clearTimeout(killTimer);
      child.removeListener("exit", finish);
      child.removeListener("close", finish);
      child.removeListener("error", finish);
      resolve();
    };

    const killTimer = setTimeout(() => {
      try {
        if (child.exitCode === null && child.signalCode === null) {
          child.kill("SIGKILL");
        }
      } catch {
        finish();
      }
    }, timeoutMs);
    if (typeof killTimer.unref === "function") {
      killTimer.unref();
    }

    child.once("exit", finish);
    child.once("close", finish);
    child.once("error", finish);

    try {
      child.kill("SIGTERM");
    } catch {
      finish();
    }
  });
}

module.exports = {
  HARDENED_WEB_PREFERENCES,
  isAllowedNavigationUrl,
  pickFreePort,
  resolveCasperCommand,
  spawnCasperServer,
  stopCasperServer,
  waitForReady,
};
