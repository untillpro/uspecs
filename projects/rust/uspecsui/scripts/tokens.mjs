// Writes the tokens of the stylesheet of the app, src/uspecsui.css, from those of the design of its specification, the tokens.css that
// The checker writes from specs/library/design-systems/uspecs/tokens.resolver.json: the base, the code-editor look in dark, in :root, then
// each theme as the app sets it on <html>, its look in data-look, and its appearance in data-theme, or prefers-color-scheme while it follows
// the system. Run it after the tokens change, then run the checker.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
// The specification is at the root of the repository, three folders up: its design system, specs/library/design-systems/uspecs
const source = join(root, "..", "..", "..", "specs", "library", "design-systems", "uspecs", "tokens.css");
const target = join(root, "src", "uspecsui.css");
const START = "/* tokens: written by scripts/tokens.mjs";
const END = "/* end of the tokens */";

// The blocks of tokens.css by their selectors, each with its custom properties in their order
const blocks = new Map();
// Read with LF line ends, as a checkout on Windows may write CRLF
for (const [, selector, body] of readFileSync(source, "utf8").replace(/\r\n/g, "\n").matchAll(/^(\S[^{\n]*?)\s*\{\n([\s\S]*?)^\}/gm)) {
  blocks.set(selector, [...body.matchAll(/^\s*(--[\w-]+):\s*(.+);$/gm)].map(([, name, value]) => [name, value]));
}
const base = new Map(blocks.get(":root"));
const themes = Object.fromEntries(["dark", "light", "warm-dark", "warm-light"].map((name) => [name, new Map(blocks.get(`[data-theme="${name}"]`) ?? [])]));
// The tokens that a theme changes, each written in every theme, so that no value of one look shows through in another
const varying = [...new Set(Object.values(themes).flatMap((values) => [...values.keys()]))];
const resolved = (name) => varying.map((token) => [token, themes[name].get(token) ?? base.get(token)]);

const block = (selector, values, scheme, indent = "") =>
  [`${indent}${selector} {`, ...values.map(([token, value]) => `${indent}  ${token}: ${value};`), `${indent}  color-scheme: ${scheme};`, `${indent}}`].join("\n");
const system = (selector, values) => `@media (prefers-color-scheme: light) {\n${block(selector, values, "light", "  ")}\n}`;
const css = [
  `${START} from specs/library/design-systems/uspecs/tokens.css; never edit them by hand */`,
  "/* code-editor look */",
  block(":root", [...base], "dark"),
  system(':root:not([data-theme="dark"])', resolved("light")),
  block(':root[data-theme="light"]', resolved("light"), "light"),
  block(':root[data-theme="dark"]', resolved("dark"), "dark"),
  "/* warm look */",
  block(':root[data-look="warm"]', resolved("warm-dark"), "dark"),
  system(':root[data-look="warm"]:not([data-theme="dark"])', resolved("warm-light")),
  block(':root[data-look="warm"][data-theme="light"]', resolved("warm-light"), "light"),
  block(':root[data-look="warm"][data-theme="dark"]', resolved("warm-dark"), "dark"),
  END,
].join("\n");

const stylesheet = readFileSync(target, "utf8");
const from = stylesheet.indexOf(START);
const to = stylesheet.indexOf(END);
if (from < 0 || to < 0) {
  console.error(`tokens: ${target} has no lines that mark its tokens, ${START} … ${END}`);
  process.exit(1);
}
writeFileSync(target, stylesheet.slice(0, from) + css + stylesheet.slice(to + END.length));
console.log(`tokens: ${base.size} tokens, ${varying.length} of them by theme -> ${target}`);
