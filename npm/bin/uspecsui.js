#!/usr/bin/env node
// Starts the app with the arguments it is given, and waits for it to close.
const { spawn } = require("node:child_process");
const path = require("node:path");

const exe = path.join(__dirname, "..", "app", "uspecsui.exe");
const child = spawn(exe, process.argv.slice(2), { stdio: "inherit" });
child.on("error", (err) => {
  console.error(`uspecsui: cannot start ${exe}: ${err.message}`);
  process.exit(1);
});
child.on("exit", (code) => process.exit(code ?? 1));
