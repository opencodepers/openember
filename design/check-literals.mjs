#!/usr/bin/env node
// Literal gate: no hardcoded colour, font size, spacing or radius outside the
// generated token files. Run: node design/check-literals.mjs
//
// Token-pure surfaces (checked strictly, any hit fails CI):
//   crates/openember-ui/src/primitives.rs      colour constructors (#rrggbb, rgb())
//   web/src/workbench.css, web/src/workbench.js  colour literals and px lengths
//   web/src/app.css, web/src/app.js, web/index.html  colour literals
//   crates/openember-app/src/graph_canvas/*.rs, viewport_bar.rs, camera_bar.rs
//     colour constructors and numeric font ids
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
const root = resolvePath(dirname(fileURLToPath(import.meta.url)), "..");
const problems = [];
function scan(path, rules) {
  let text;
  try { text = readFileSync(join(root, path), "utf8"); } catch { return; }
  text.split("\n").forEach((line, index) => {
    const trimmed = line.trim();
    if (trimmed.startsWith("//") || trimmed.startsWith("*") || trimmed.startsWith("/*")) return;
    for (const [re, name] of rules) {
      if (re.test(line)) problems.push(`${path}:${index + 1}: ${name}: ${trimmed.slice(0, 110)}`);
    }
  });
}
const colorRe = [[/#[0-9a-fA-F]{3,8}\b/, "hex colour"], [/\brgba?\s*\(/, "rgb() colour"], [/\bhsla?\s*\(/, "hsl() colour"]];
const rustColor = [[/Color32::from_(rgb|gray|rgba_unmultiplied|hex)/, "hardcoded colour"], [/#[0-9a-fA-F]{6}\b/, "hex colour"]];
const cssLength = [[/(font-size|padding|margin|gap|border-radius|line-height)\s*:[^;]*\b\d+(\.\d+)?(px|rem|em)\b/, "literal size (use a var(--oe-*) token)"]];
scan("crates/openember-ui/src/primitives.rs", rustColor);
for (const name of ["graph_canvas/draw.rs", "graph_canvas/layout.rs", "graph_canvas/shade.rs", "graph_canvas/links.rs", "viewport_bar.rs", "camera_bar.rs"]) {
  scan("crates/openember-app/src/" + name, rustColor);
  scan("crates/openember-app/src/" + name, [[/FontId::(proportional|monospace)\(\s*\d/, "literal font size (use a theme font token)"]]);
}
for (const name of ["app.css", "app.js"]) scan("web/src/" + name, colorRe);
scan("web/index.html", colorRe);
scan("web/src/workbench.css", [...colorRe, ...cssLength]);
scan("web/src/workbench.js", colorRe);
const legacyFiles = [];
function walk(dir) {
  for (const e of readdirSync(join(root, dir), { withFileTypes: true })) {
    const p = dir + "/" + e.name;
    if (e.isDirectory()) { if (e.name !== "node_modules" && e.name !== "dist" && e.name !== "vendor") walk(p); }
    else if (/\.(css|html|js)$/.test(e.name)) legacyFiles.push(p);
  }
}
walk("web");
for (const p of legacyFiles) {
  if (p === "web/src/app.css" || p === "web/src/app.js" || p === "web/index.html" || p.startsWith("web/src/workbench.") || p.startsWith("web/scripts/")) continue;
  let text = "";
  try { text = readFileSync(join(root, p), "utf8"); } catch { continue; }
  for (const [re] of colorRe) if (re.test(text)) { problems.push(`${p}: colour literal in a file that is not token-pure`); break; }
}
if (problems.length) {
  console.error(`literal gate: ${problems.length} problem(s)`);
  for (const p of problems.slice(0, 40)) console.error("  " + p);
  process.exit(1);
}
console.log("literal gate: clean");
