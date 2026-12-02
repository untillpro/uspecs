// Copies the release build and the license into npm/, for `npm pack` and `npm publish`; npm runs it as `prepack`.
import { cpSync, existsSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const build = join(root, "target", "dx", "uspecsui", "release", "windows", "app");
const npm = join(root, "npm");

const crate = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version = "(.+)"$/m)?.[1];
const pkg = JSON.parse(readFileSync(join(npm, "package.json"), "utf8")).version;
if (crate !== pkg) {
  console.error(`stage: Cargo.toml has ${crate}, npm/package.json has ${pkg}`);
  process.exit(1);
}
if (!existsSync(join(build, "uspecsui.exe"))) {
  console.error(`stage: no build in ${build}; run: dx build --release --platform desktop`);
  process.exit(1);
}

rmSync(join(npm, "app"), { recursive: true, force: true });
cpSync(build, join(npm, "app"), { recursive: true });
cpSync(join(root, "LICENSE"), join(npm, "LICENSE"));
console.log(`stage: ${pkg}, ${build} -> ${join(npm, "app")}`);
