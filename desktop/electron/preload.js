"use strict";

const { contextBridge } = require("electron");

contextBridge.exposeInMainWorld(
  "casperDesktop",
  Object.freeze({
    runtime: "electron",
    platform: process.platform,
  })
);
