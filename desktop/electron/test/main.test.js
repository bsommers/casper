"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const { test } = require("node:test");

const {
  HARDENED_WEB_PREFERENCES,
  isAllowedNavigationUrl,
  pickFreePort,
  resolveCasperCommand,
  spawnCasperServer,
  stopCasperServer,
  waitForReady,
} = require("../lib/backend");

const REPO_ROOT = path.resolve(__dirname, "..", "..", "..");

function httpGetJson(port, reqPath) {
  return new Promise((resolve, reject) => {
    const req = http.request(
      {
        hostname: "127.0.0.1",
        port,
        path: reqPath,
        method: "GET",
        headers: { Host: `127.0.0.1:${port}` },
        timeout: 5000,
      },
      (res) => {
        const chunks = [];
        res.on("data", (chunk) => chunks.push(chunk));
        res.on("end", () => {
          const body = Buffer.concat(chunks).toString("utf8");
          resolve({ statusCode: res.statusCode, body });
        });
      }
    );
    req.on("error", reject);
    req.on("timeout", () => req.destroy(new Error("request timeout")));
    req.end();
  });
}

test("HARDENED_WEB_PREFERENCES enforces strict Electron security defaults", () => {
  assert.deepEqual(HARDENED_WEB_PREFERENCES, {
    contextIsolation: true,
    nodeIntegration: false,
    sandbox: true,
    webSecurity: true,
    allowRunningInsecureContent: false,
  });
  assert.equal(Object.isFrozen(HARDENED_WEB_PREFERENCES), true);
});

test("isAllowedNavigationUrl allows only matching loopback origin and port", () => {
  assert.equal(isAllowedNavigationUrl("http://127.0.0.1:8731/", 8731), true);
  assert.equal(isAllowedNavigationUrl("http://127.0.0.1:8731/api/options", 8731), true);
  assert.equal(isAllowedNavigationUrl("http://localhost:8731/", 8731), true);
  assert.equal(isAllowedNavigationUrl("http://localhost:8731/static/app.js", 8731), true);

  assert.equal(isAllowedNavigationUrl("https://evil.com/", 8731), false);
  assert.equal(isAllowedNavigationUrl("http://evil.com:8731/", 8731), false);
  assert.equal(isAllowedNavigationUrl("file:///etc/passwd", 8731), false);
  assert.equal(isAllowedNavigationUrl("http://127.0.0.1:9999/", 8731), false);
  assert.equal(isAllowedNavigationUrl("http://localhost:8731@evil.com/", 8731), false);
  assert.equal(isAllowedNavigationUrl("http://@127.0.0.1:8731/", 8731), false);
  assert.equal(isAllowedNavigationUrl("https://127.0.0.1:8731/", 8731), false);
  assert.equal(isAllowedNavigationUrl("javascript:alert(1)", 8731), false);
  assert.equal(isAllowedNavigationUrl("", 8731), false);
});

test("pickFreePort returns an available ephemeral loopback port", async () => {
  const port = await pickFreePort();
  assert.equal(Number.isInteger(port), true);
  assert.ok(port >= 1024 && port <= 65535);
});

test("resolveCasperCommand honors CASPER_BIN override, repo .venv, and PATH fallback", () => {
  const overridden = resolveCasperCommand(REPO_ROOT, { CASPER_BIN: "/custom/bin/casper" });
  assert.deepEqual(overridden, { command: "/custom/bin/casper", baseArgs: [] });

  const resolved = resolveCasperCommand(REPO_ROOT, {});
  assert.ok(typeof resolved.command === "string" && resolved.command.length > 0);
  assert.ok(Array.isArray(resolved.baseArgs));

  const emptyDir = fs.mkdtempSync(path.join(os.tmpdir(), "casper-desktop-test-"));
  try {
    const fallback = resolveCasperCommand(emptyDir, {});
    assert.deepEqual(fallback, { command: "casper", baseArgs: [] });
  } finally {
    fs.rmSync(emptyDir, { recursive: true, force: true });
  }
});

test("end-to-end loopback lifecycle spawns Casper, serves /api/options, and stops cleanly", async () => {
  const port = await pickFreePort();
  const child = spawnCasperServer(REPO_ROOT, port);

  let stderr = "";
  child.stderr.on("data", (chunk) => {
    stderr += chunk.toString("utf8");
  });

  try {
    const ready = await waitForReady(port, 15000);
    assert.equal(ready, true);

    const res = await httpGetJson(port, "/api/options");
    assert.equal(res.statusCode, 200, `Unexpected status ${res.statusCode}; stderr=${stderr}`);
    const payload = JSON.parse(res.body);
    assert.equal(typeof payload, "object");
    assert.ok(payload !== null);
  } finally {
    await stopCasperServer(child, 5000);
  }

  assert.ok(child.exitCode !== null || child.signalCode !== null);
});
