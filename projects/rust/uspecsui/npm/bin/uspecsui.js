#!/usr/bin/env node
// Starts the app with the arguments it is given. The window runs on its own, and the terminal is free at once; what prints, --list,
// --version, and --help, is waited for, and a folder that is not one is told here, since the window would have no terminal to tell it in.
const { spawn } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

const exe = path.join(__dirname, "..", "app", "uspecsui.exe");
const args = process.argv.slice(2);
const prints = args.some((arg) => ["--list", "--version", "-V", "--help", "-h"].includes(arg));

if (prints) {
  const child = spawn(exe, args, { stdio: "inherit" });
  child.on("error", (err) => fail(`cannot start ${exe}: ${err.message}`));
  child.on("exit", (code) => process.exit(code ?? 1));
} else {
  // The folder, the one argument that is not an option or the value of --open or --profile
  const folder = args.find((arg, at) => !arg.startsWith("-") && !["--open", "--profile"].includes(args[at - 1])) ?? ".";
  if (!fs.statSync(folder, { throwIfNoEntry: false })?.isDirectory()) {
    fail(`not a folder: ${folder}`);
  }
  // A profile that is missing is made by the app
  const at = args.indexOf("--profile");
  if (at >= 0) {
    const profile = args[at + 1];
    if (!profile || profile.startsWith("--")) {
      fail("--profile needs a folder");
    }
    if (fs.statSync(profile, { throwIfNoEntry: false })?.isDirectory() === false) {
      fail(`not a folder for a profile: ${profile}`);
    }
  }
  const child = spawn(exe, args, { detached: true, stdio: "ignore" });
  child.on("error", (err) => fail(`cannot start ${exe}: ${err.message}`));
  child.on("spawn", () => {
    child.unref();
    process.exit(0);
  });
}

function fail(message) {
  console.error(`uspecsui: ${message}`);
  process.exit(1);
}
