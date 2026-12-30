#!/usr/bin/env node
// OpenEmber three-tier design tokens, generated from the pinned Spectrum 2
// token JSON. Never edit the outputs by hand.
//
//   input : design/spectrum-tokens/src/*.json  (pinned in PIN.json)
//   output: crates/openember-ui/src/design_tokens.rs
//           web/vendor/openember-tokens.css
//
// Tiers:
//   Tier 1  core scales: spacing, radii, type, z-layers, motion, neutral ramps
//   Tier 2  semantic: surface, ink, border, focus ring, status, density
//   Tier 3  component scoped: button, tabs, field, node card, toolbar, panel
//
// Usage: node design/gen-tokens.mjs [--check]

import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolvePath(here, "..");
const tokenDir = join(here, "spectrum-tokens", "src");
const pin = JSON.parse(readFileSync(join(here, "spectrum-tokens", "PIN.json"), "utf8"));
const RS_OUT = join(root, "crates", "openember-ui", "src", "design_tokens.rs");
const CSS_OUT = join(root, "web", "vendor", "openember-tokens.css");

// ---------------------------------------------------------------- source
const tokens = new Map();
for (const file of readdirSync(tokenDir).filter((f) => f.endsWith(".json")).sort()) {
  for (const [name, def] of Object.entries(JSON.parse(readFileSync(join(tokenDir, file), "utf8")))) tokens.set(name, def);
}
const alias = (v) => (typeof v === "string" && /^\{[a-z0-9-]+\}$/.test(v) ? v.slice(1, -1) : null);
const sets = (d) => (d.sets ? Object.keys(d.sets) : []);
const raw = (d, mode) => (!d.sets ? d.value : d.sets[mode] ? d.sets[mode].value : d.sets[Object.keys(d.sets)[0]].value);
function resolve(name, mode, seen = []) {
  const d = tokens.get(name);
  if (!d) throw new Error(`token missing: ${name}`);
  if (seen.includes(name)) throw new Error(`alias loop: ${name}`);
  const k = sets(d);
  const next = k.includes("light") && k.includes("dark") ? (mode === "dark" ? "dark" : "light") : mode;
  const v = raw(d, next);
  const a = alias(v);
  return a ? resolve(a, next, [...seen, name]) : v;
}
function px(name, scale = "desktop") {
  const v = resolve(name, scale);
  const n = parseFloat(String(v));
  if (Number.isNaN(n)) throw new Error(`not a number: ${name} = ${v}`);
  return n;
}
function rgb(name, mode) {
  const m = /rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/.exec(String(resolve(name, mode)));
  if (!m) throw new Error(`not a colour: ${name} = ${resolve(name, mode)}`);
  return [Math.round(+m[1]), Math.round(+m[2]), Math.round(+m[3])];
}

// ---------------------------------------------------------------- tier 1
// Core scales. Spacing, radii, type and the neutral ramps come straight from
// Spectrum; z-layers and motion are OpenEmber's (Spectrum has no z or motion
// tokens; the four durations and three curves are the ones @react-spectrum/s2
// 1.9.0 uses, see design/spectrum-tokens/PIN.json).
const tier1_scale = [
  ["space-50", px("spacing-50")], ["space-75", px("spacing-75")], ["space-85", px("spacing-85")],
  ["space-100", px("spacing-100")], ["space-200", px("spacing-200")], ["space-300", px("spacing-300")],
  ["space-350", px("spacing-350")], ["space-400", px("spacing-400")], ["space-500", px("spacing-500")],
  ["space-600", px("spacing-600")],
  ["radius-sm", px("corner-radius-100")], ["radius-md", px("corner-radius-200")],
  ["radius-lg", px("corner-radius-300")], ["radius-xl", px("corner-radius-400")],
  ["radius-pill", px("corner-radius-1000") * 8],
  ["font-50", px("font-size-50")], ["font-75", px("font-size-75")], ["font-100", px("font-size-100")],
  ["font-200", px("font-size-200")], ["font-300", px("font-size-300")], ["font-400", px("font-size-400")],
  ["font-500", px("font-size-500")],
  ["line-tight", px("line-height-100")], ["line-body", px("line-height-200")],
];
const tier1_z = [["z-base", 0], ["z-canvas", 1], ["z-overlay", 10], ["z-popover", 20], ["z-dialog", 30], ["z-toast", 40]];
const tier1_motion = [
  ["motion-instant", 130], ["motion-fast", 150], ["motion-slow", 200], ["motion-slower", 300],
];
const tier1_curve = [
  ["ease-standard", "cubic-bezier(0.45, 0, 0.4, 1)"],
  ["ease-enter", "cubic-bezier(0, 0, 0.4, 1)"],
  ["ease-exit", "cubic-bezier(0.5, 0, 1, 1)"],
];
const rampNames = ["gray", "blue", "red", "orange", "yellow", "green", "celery", "seafoam", "cyan", "indigo", "purple", "fuchsia", "magenta", "chartreuse"];
const tier1_ramp = (mode) => rampNames.map((r) => [`${r}-900`, rgb(`${r}-900`, mode)]);
const tier1_ramp_dark = tier1_ramp("dark");
const tier1_ramp_light = tier1_ramp("light");

// ---------------------------------------------------------------- tier 2
// Semantic aliases. Every value is a Tier 1 name or a Spectrum alias; nothing
// is a raw literal except the density numbers (OpenEmber's own scale).
const tier2_color = {
  dark: {
    "surface-base": "background-base-color", "surface-layer": "background-layer-1-color",
    "surface-raised": "background-layer-2-color", "surface-overlay": "background-elevated-color",
    "surface-sunken": "gray-100", "surface-hover": "neutral-subtle-background-color-default",
    "ink-default": "neutral-content-color-default", "ink-muted": "neutral-subdued-content-color-default",
    "ink-subtle": "icon-color-neutral", "ink-on-accent": "white",
    "border-default": "gray-300", "border-muted": "gray-200", "border-emphasis": "gray-400",
    "focus-ring": "focus-indicator-color",
    "accent": "accent-background-color-default", "accent-hover": "accent-background-color-hover",
    "accent-down": "accent-background-color-down", "accent-ink": "accent-content-color-default",
    "accent-subtle": "accent-subtle-background-color-default",
    "status-negative": "icon-color-negative", "status-negative-bg": "negative-subtle-background-color-default",
    "status-notice": "icon-color-notice", "status-notice-bg": "notice-subtle-background-color-default",
    "status-positive": "icon-color-positive", "status-positive-bg": "positive-subtle-background-color-default",
    "status-info": "icon-color-informative", "status-info-bg": "informative-subtle-background-color-default",
    "disabled-ink": "disabled-content-color", "disabled-bg": "disabled-background-color", "disabled-border": "disabled-border-color",
  },
  light: {
    "surface-base": "background-base-color", "surface-layer": "background-layer-1-color",
    "surface-raised": "background-layer-2-color", "surface-overlay": "background-elevated-color",
    "surface-sunken": "gray-100", "surface-hover": "neutral-subtle-background-color-default",
    "ink-default": "neutral-content-color-default", "ink-muted": "neutral-subdued-content-color-default",
    "ink-subtle": "icon-color-neutral", "ink-on-accent": "white",
    "border-default": "gray-300", "border-muted": "gray-200", "border-emphasis": "gray-400",
    "focus-ring": "focus-indicator-color",
    "accent": "accent-background-color-default", "accent-hover": "accent-background-color-hover",
    "accent-down": "accent-background-color-down", "accent-ink": "accent-content-color-default",
    "accent-subtle": "accent-subtle-background-color-default",
    "status-negative": "icon-color-negative", "status-negative-bg": "negative-subtle-background-color-default",
    "status-notice": "icon-color-notice", "status-notice-bg": "notice-subtle-background-color-default",
    "status-positive": "icon-color-positive", "status-positive-bg": "positive-subtle-background-color-default",
    "status-info": "icon-color-informative", "status-info-bg": "informative-subtle-background-color-default",
    "disabled-ink": "disabled-content-color", "disabled-bg": "disabled-background-color", "disabled-border": "disabled-border-color",
  },
};
const tier2_density = {
  comfortable: { "density-control-h": 32, "density-field-h": 28, "density-row-h": 28, "density-gap": 8, "density-panel-pad": 12, "density-section-gap": 16, "density-toolbar-h": 36 },
  compact: { "density-control-h": 24, "density-field-h": 22, "density-row-h": 22, "density-gap": 4, "density-panel-pad": 8, "density-section-gap": 8, "density-toolbar-h": 28 },
};
const tier2_ring = { "focus-ring-width": 2, "focus-ring-offset": 2 };

// ---------------------------------------------------------------- tier 3
// Component tokens. Sizes in px, aliases into Tier 1 spacing/radius.
const tier3 = {
  button: { "height": "density-control-h", "pad-x": "space-200", "gap": "space-100", "radius": "radius-md", "icon-size": "font-100" },
  "icon-button": { "size": "density-control-h", "icon-size": "font-100", "radius": "radius-md" },
  tabs: { "height": "density-toolbar-h", "item-pad-x": "space-200", "gap": "space-50", "indicator": 2 },
  segmented: { "height": "density-field-h", "item-pad-x": "space-200", "gap": "space-50", "radius": "radius-md" },
  field: { "height": "density-field-h", "label-col": 120, "value-col": 84, "gap": "space-100", "pad-x": "space-100", "radius": "radius-sm" },
  slider: { "track-h": 4, "handle": 14, "gap": "space-100" },
  toolbar: { "height": "density-toolbar-h", "pad-x": "space-100", "gap": "space-100", "row-gap": "space-50", "radius": "radius-md" },
  panel: { "header-h": 28, "pad": "density-panel-pad", "section-gap": "density-section-gap", "radius": "radius-lg" },
  badge: { "height": 20, "pad-x": "space-100", "gap": "space-75", "radius": "radius-sm" },
  "node-card": { "width": 240, "header-h": 28, "row-h": 20, "body-lines": 2, "pad-x": "space-100", "pad-y": "space-75", "port-r": 5, "chip-h": 18, "gap": "space-75", "min-zoom": 0.55, "radius": "radius-lg" },
  timeline: { "row-h": "density-control-h", "gap": "space-100", "label-gap": "space-75", "handle-w": 56 },
  dialog: { "pad": "space-300", "gap": "space-200", "radius": "radius-xl", "footer-h": 44 },
  toast: { "pad": "space-200", "gap": "space-100", "radius": "radius-md" },
  statusbar: { "height": 24, "gap": "space-200", "pad-x": "space-200" },
};

// ---------------------------------------------------------------- emit
const rs = [];
const css = [];
const P = (s) => rs.push(s);
const C = (s) => css.push(s);

P("//! OpenEmber three-tier design tokens — GENERATED FILE, DO NOT EDIT.");
P("//!");
P(`//! Source: @adobe/spectrum-tokens ${pin.version} (Apache-2.0) via design/spectrum-tokens/src/*.json.`);
P("//! Run: node design/gen-tokens.mjs");
P("//!");
P("//! Tier 1 core scales, Tier 2 semantic roles (dark and light, plus the two");
P("//! density modes), Tier 3 component-scoped values, and motion. No value in");
P("//! this file is typed by hand.");
P("");
P("/// The Spectrum 2 token package these values come from.");
P(`pub const TOKEN_VERSION: &str = "${pin.version}";`);
P("");
const P1 = P.length;
P("pub mod tier1 {");
P("    #[allow(unused_imports)]");
P("    #[derive(Clone, Copy)]");
P("    pub struct Space(pub f32);");
P("    #[derive(Clone, Copy)]");
P("    pub struct Radius(pub u8);");
P("    #[derive(Clone, Copy)]");
P("    pub struct FontSize(pub f32);");
let n1 = 0;
for (const [n, v] of tier1_scale) {
  const c = n.startsWith("space") ? "Space" : n.startsWith("radius") ? "Radius" : "FontSize";
  const lit = c === "Radius" ? `${Math.round(v)}` : Number(v).toFixed(1);
  P(`    pub const ${n.toUpperCase().replace(/-/g, "_")}: ${c} = ${c}(${lit});`);
  n1++;
}
for (const [n, v] of tier1_z) { P(`    pub const ${n.toUpperCase().replace(/-/g, "_")}: i16 = ${v};`); n1++; }
for (const [n, v] of tier1_motion) { P(`    pub const ${n.toUpperCase().replace(/-/g, "_")}_MS: f32 = ${v}.0;`); n1++; }
for (const [n, v] of tier1_curve) { P(`    pub const ${n.toUpperCase().replace(/-/g, "_")}: &str = "${v}";`); n1++; }
const ramp = (suffix, cols) => { for (const [n, c] of cols) P(`    pub const ${n.toUpperCase().replace(/-/g, "_")}: Color32 = Color32::from_rgb(${c[0]}, ${c[1]}, ${c[2]});`); };
P("    /// Neutral and status ramps, dark scheme.");
P("    pub mod ramp_dark {");
P("        use egui::Color32;");
for (const [n, c] of tier1_ramp_dark) { P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: Color32 = Color32::from_rgb(${c[0]}, ${c[1]}, ${c[2]});`); n1++; }
P("    }");
P("    /// Neutral and status ramps, light scheme.");
P("    pub mod ramp_light {");
P("        use egui::Color32;");
for (const [n, c] of tier1_ramp_light) { P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: Color32 = Color32::from_rgb(${c[0]}, ${c[1]}, ${c[2]});`); n1++; }
P("    }");
P("}");
P("");
const P2 = P.length;
const semCols = (mode) => {
  const out = [];
  for (const [n, spec] of Object.entries(tier2_color[mode])) {
    const c = rgb(spec, mode);
    out.push([n, c]);
  }
  return out;
};
const semD = semCols("dark");
const semL = semCols("light");
P("pub mod tier2 {");
P("    #[allow(unused_imports)]");
P("    use egui::Color32;");
P("    /// Tier 2 semantic colour roles, dark scheme.");
P("    pub mod dark {");
P("        use egui::Color32;");
for (const [n, c] of semD) P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: Color32 = Color32::from_rgb(${c[0]}, ${c[1]}, ${c[2]});`);
P("    }");
P("    /// Tier 2 semantic colour roles, light scheme.");
P("    pub mod light {");
P("        use egui::Color32;");
for (const [n, c] of semL) P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: Color32 = Color32::from_rgb(${c[0]}, ${c[1]}, ${c[2]});`);
P("    }");
P("    /// Focus ring: 2 px wide, 2 px offset.");
P("    pub mod ring {");
for (const [n, v] of Object.entries(tier2_ring)) P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = ${v}.0;`);
P("    }");
P("    /// Density modes: comfortable and compact.");
P("    pub mod density {");
for (const [mode, vals] of Object.entries(tier2_density)) {
  P(`        pub mod ${mode} {`);
  for (const [n, v] of Object.entries(vals)) P(`            pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = ${v}.0;`);
  P("        }");
}
P("    }");
P("}");
P("");
const P3 = P.length;
P("pub mod tier3 {");
P("    /// Component values. Lengths are px; names follow the component part.");
for (const [comp, vals] of Object.entries(tier3)) {
  P(`    pub mod ${comp.replace(/-/g, "_")} {`);
  P("        use super::super::tier1;");
  for (const [n, v] of Object.entries(vals)) {
    if (typeof v === "string" && (v.startsWith("space-") || v.startsWith("radius-") || v.startsWith("font-"))) {
      const cast = v.startsWith("radius-") ? " as f32" : "";
      P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = tier1::${v.toUpperCase().replace(/-/g, "_")}.0${cast};`);
    } else if (typeof v === "string") {
      P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = super::super::tier2::density::comfortable::${v.toUpperCase().replace(/-/g, "_")};`);
    } else if (Number.isInteger(v)) {
      P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = ${v}.0;`);
    } else {
      P(`        pub const ${n.toUpperCase().replace(/-/g, "_")}: f32 = ${v};`);
    }
  }
  P("    }");
}
P("}");
P("");
P("/// Counts of the tokens this file carries (for the workbench and checks).");
P(`pub const COUNT_TIER1: usize = ${n1};`);
P(`pub const COUNT_TIER2: usize = ${semD.length * 2 + Object.keys(tier2_ring).length + Object.keys(tier2_density).length};`);
P(`pub const COUNT_TIER3: usize = ${Object.values(tier3).reduce((a, v) => a + Object.keys(v).length, 0)};`);
P(`pub const COUNT_TOTAL: usize = COUNT_TIER1 + COUNT_TIER2 + COUNT_TIER3;`);

C("/* OpenEmber three-tier design tokens — GENERATED FILE, DO NOT EDIT.");
C(`   Source: @adobe/spectrum-tokens ${pin.version} (Apache-2.0)`);
C("   Run: node design/gen-tokens.mjs");
C("   Tiers: 1 core scales, 2 semantic roles + density, 3 component values. */");
C("");
C(":root {");
for (const [n, v] of tier1_scale) C(`  --oe-t1-${n}: ${n.startsWith("line-") ? v : `${v}px`};`);
for (const [n, v] of tier1_z) C(`  --oe-t1-${n}: ${v};`);
for (const [n, v] of tier1_motion) C(`  --oe-t1-${n}: ${v}ms;`);
for (const [n, v] of tier1_curve) C(`  --oe-t1-${n}: ${v};`);
for (const [n, c] of tier1_ramp_light) C(`  --oe-t1-${n}: rgb(${c[0]}, ${c[1]}, ${c[2]});`);
for (const [n, v] of Object.entries(tier2_ring)) C(`  --oe-t2-${n}: ${v}px;`);
for (const [mode, vals] of Object.entries(tier2_density)) {
  C(`  --oe-t2-density-${mode}: 1;`);
  for (const [n, v] of Object.entries(vals)) C(`  --oe-t2-${mode}-${n}: ${v}px;`);
}
C("}");
C("");
const semCss = (mode, cols) => {
  C(`[data-color-mode="${mode}"] {`);
  for (const [n, c] of cols) C(`  --oe-t2-${n}: rgb(${c[0]}, ${c[1]}, ${c[2]});`);
  for (const [comp, vals] of Object.entries(tier3)) {
    for (const [n, v] of Object.entries(vals)) {
      let out;
      if (typeof v === "string" && (v.startsWith("space-") || v.startsWith("radius-") || v.startsWith("font-"))) out = `var(--oe-t1-${v})`;
      else if (typeof v === "string") out = mode === "dark" ? `var(--oe-t2-comfortable-${v})` : `var(--oe-t2-comfortable-${v})`;
      else out = `${v}px`;
      C(`  --oe-t3-${comp}-${n}: ${out};`);
    }
  }
  C("}");
};
C("@media (prefers-color-scheme: dark) {");
C("  :root:not([data-color-mode]) {");
for (const [n, c] of semD) C(`    --oe-t2-${n}: rgb(${c[0]}, ${c[1]}, ${c[2]});`);
C("  }");
C("}");
C("");
semCss("dark", semD);
C("");
semCss("light", semL);
C("");
for (const [mode, vals] of Object.entries(tier2_density)) {
  C(`[data-density="${mode}"] {`);
  for (const [n, v] of Object.entries(vals)) C(`  --oe-t2-${n}: ${v}px;`);
  for (const [comp, tv] of Object.entries(tier3)) {
    for (const [n, v] of Object.entries(tv)) {
      if (typeof v === "string" && v in vals) C(`  --oe-t3-${comp}-${n}: var(--oe-t2-${v});`);
    }
  }
  C("}");
  C("");
}
C("@media (prefers-reduced-motion: reduce) {");
C("  :root {");
for (const [n] of tier1_motion) C(`    --oe-t1-${n}: 0ms;`);
C("  }");
C("}");
C("");

const rsText = rs.join("\n") + "\n";
const cssText = css.join("\n") + "\n";
if (process.argv.includes("--check")) {
  let bad = 0;
  for (const [path, text] of [[RS_OUT, rsText], [CSS_OUT, cssText]]) {
    let cur = "";
    try { cur = readFileSync(path, "utf8"); } catch {}
    if (cur !== text) { console.error(`out of date: ${path}`); bad = 1; }
  }
  process.exit(bad);
}
writeFileSync(RS_OUT, rsText);
writeFileSync(CSS_OUT, cssText);
console.log(`tier1 ${n1}, tier2 ${semD.length * 2 + Object.keys(tier2_ring).length + Object.keys(tier2_density).length}, tier3 ${Object.values(tier3).reduce((a, v) => a + Object.keys(v).length, 0)}`);
