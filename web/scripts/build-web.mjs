// Builds the static OpenEmber Web site into web/dist.
//
// Inputs:
//   web/index.html, web/src/*, web/vendor/*, web/assets/*
//   assets/samples/*.ember          the real sample projects, copied as presets
//   target/wasm32-unknown-unknown/release/openember_web.wasm   (or $OPENEMBER_WASM)
//
// Usage: node web/scripts/build-web.mjs
// The wasm module must be built first:
//   cargo build --release -p openember-web --target wasm32-unknown-unknown

import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const here = path.dirname(fileURLToPath(import.meta.url));
const WEB = path.resolve(here, "..");
const ROOT = path.resolve(WEB, "..");
const DIST = path.join(WEB, "dist");

const SAMPLES = [
  { id: "campfire-night", title: "Campfire Night", description: "A ring of eight flame tongues around a cool middle, looping. Eight linked Shape and Emitter pairs, falloff, noise and vorticity." },
  { id: "candle-flame", title: "Candle Flame", description: "A small steady candle flame with a thin smoke tip, framed close and low. Buoyancy 1.15, temperature 2.5." },
  { id: "fireball", title: "Fireball", description: "A short explosive fireball with an orange core and cool-rimmed smoke edge. Emission 0.46, vorticity 2.6." },
  { id: "rolling-smoke", title: "Rolling Smoke", description: "A slow, heavy billow that folds over itself on a dark stage. Buoyancy 1.25, turbulence 1.55." },
  { id: "dusk-smoke", title: "Dusk Smoke", description: "Backlit smoke with a cool rim over a dark stage. Key light behind the plume, emission 0." },
  { id: "explosion-breakdown", title: "Explosion Breakdown", description: "A short blast with a hot core and rolling smoke. Buoyancy 1.0, swirl 2.6, turbulence 0.6." },
  { id: "jet-afterburner", title: "Jet Afterburner", description: "A hot exhaust that shoots sideways and down. High velocity, low buoyancy, emission 1.7." },
  { id: "candle-study", title: "Candle Study", description: "A small steady flame with gentle turbulence wobble. Buoyancy 6.0, temperature 3.0." },
  { id: "particle-sparks", title: "Particle Sparks (CPU particles)", description: "The repo particle example: a Particle Emitter with a Force node. The CPU puff flight places the sprites and WebGL 2 draws them over the volume.", src: "assets/examples/particle-sparks.ember" },
  { id: "twin-domain", title: "Twin Domain (dynamic simulation)", description: "Two simulation domains on one Simulation node: a 32-cubed Main domain that replaces and a 16-cubed Embers domain that adds. Compare Composite, one domain alone and the Boxes in the Domain view picker.", src: "web/assets/samples/twin-domain.ember" },
];

function readJson(file) { return JSON.parse(fs.readFileSync(file, "utf8")); }
function findWasm() {
  const candidates = [
    process.env.OPENEMBER_WASM,
    path.join(ROOT, "target/wasm32-unknown-unknown/release/openember_web.wasm"),
  ].filter(Boolean);
  for (const c of candidates) if (fs.existsSync(c)) return c;
  throw new Error("openember_web.wasm not found. Build it first:\n  cargo build --release -p openember-web --target wasm32-unknown-unknown");
}
function gitShort() {
  try {
    const sha = process.env.GITHUB_SHA || execFileSync("git", ["rev-parse", "HEAD"], { cwd: ROOT, encoding: "utf8" }).trim();
    return sha.slice(0, 7);
  } catch (err) { return "local"; }
}
function workspaceVersion() {
  const toml = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8");
  const m = /\[workspace\.package\][\s\S]*?version\s*=\s*"([^"]+)"/.exec(toml);
  return m ? m[1] : "0.0.0";
}

const pkg = readJson(path.join(WEB, "package.json"));
const wasmPath = findWasm();
const wasm = fs.readFileSync(wasmPath);

fs.rmSync(DIST, { recursive: true, force: true });
fs.mkdirSync(DIST, { recursive: true });

// Static files.
fs.cpSync(path.join(WEB, "index.html"), path.join(DIST, "index.html"));
fs.cpSync(path.join(WEB, "workbench.html"), path.join(DIST, "workbench.html"));
fs.cpSync(path.join(WEB, "src"), path.join(DIST, "src"), { recursive: true });
fs.cpSync(path.join(WEB, "vendor"), path.join(DIST, "vendor"), { recursive: true });
if (fs.existsSync(path.join(WEB, "assets"))) fs.cpSync(path.join(WEB, "assets"), path.join(DIST, "assets"), { recursive: true });

// Radiance sky HDR files the browser can load through the Render node's sky_hdr
// slot, copied under dist/hdr by file name.
const hdrDir = path.join(DIST, "hdr");
fs.mkdirSync(hdrDir, { recursive: true });
const hdrs = fs.readdirSync(path.join(ROOT, "assets/samples")).filter((f) => f.toLowerCase().endsWith(".hdr")).sort();
for (const h of hdrs) fs.copyFileSync(path.join(ROOT, "assets/samples", h), path.join(hdrDir, h));

// Presets: the real sample projects from the repo, byte for byte.
const presetDir = path.join(DIST, "presets");
fs.mkdirSync(presetDir, { recursive: true });
const index = [];
for (const sample of SAMPLES) {
  const src = path.join(ROOT, sample.src || `assets/samples/${sample.id}.ember`);
  if (!fs.existsSync(src)) throw new Error(`missing sample project ${src}`);
  const dest = path.join(presetDir, `${sample.id}.ember`);
  fs.copyFileSync(src, dest);
  index.push({ ...sample, file: `presets/${sample.id}.ember`, bytes: fs.statSync(dest).size });
}
// The preset index count must match the .ember presets in the repo: every
// assets/samples/*.ember, plus the two web-only presets copied from their
// source tree (particle-sparks and twin-domain).
const repoPresets = [
  ...fs.readdirSync(path.join(ROOT, "assets/samples")).filter((f) => f.endsWith(".ember")).sort().map((f) => `assets/samples/${f}`),
  "assets/examples/particle-sparks.ember",
  "web/assets/samples/twin-domain.ember",
].sort();
const listed = SAMPLES.map((s) => s.src || `assets/samples/${s.id}.ember`).sort();
const missing = repoPresets.filter((f) => !listed.includes(f));
const extra = listed.filter((f) => !repoPresets.includes(f));
if (missing.length || extra.length || index.length !== repoPresets.length) {
  throw new Error(`preset count mismatch: web index has ${index.length} built (${SAMPLES.length} listed), repo has ${repoPresets.length} .ember presets; missing [${missing.join(", ")}], extra [${extra.join(", ")}]`);
}
console.log(`presets: ${index.length} .ember presets built, matches ${repoPresets.length} in the repo`);
fs.writeFileSync(path.join(presetDir, "index.json"), JSON.stringify(index, null, 2) + "\n");

// Solver module.
fs.copyFileSync(wasmPath, path.join(DIST, "openember_web.wasm"));

const build = {
  name: pkg.name,
  version: pkg.version,
  coreVersion: workspaceVersion(),
  commit: gitShort(),
  builtAt: new Date().toISOString(),
  wasmBytes: wasm.byteLength,
  wasmSha256: crypto.createHash("sha256").update(wasm).digest("hex"),
  presets: index.length,
  hdrs,
  solver: "openember-core CPU reference solver + openember-graph compiler, Rust to wasm32-unknown-unknown",
};
fs.writeFileSync(path.join(DIST, "build.json"), JSON.stringify(build, null, 2) + "\n");

// Last browser-check report: the page shows the recorded guard numbers from
// the same web/checks/report.json the checks write. No numbers are hardcoded.
const checkReportPath = path.join(WEB, "checks", "report.json");
if (fs.existsSync(checkReportPath)) {
  const report = readJson(checkReportPath);
  const forces = report.numbers?.forces || {};
  const tableOf = (g) => {
    if (!g || !Array.isArray(g.attempts) || g.attempts.length === 0) return null;
    const chosen = g.attempts[g.chosen ?? 0] || g.attempts[0];
    const v = chosen.verdict || {};
    const rows = Array.isArray(v.rows) ? v.rows : [];
    const worst = rows.reduce((best, r) => (!best || (r.worstDeltaMs || 0) > (best.worstDeltaMs || 0) ? r : best), null);
    return {
      attempts: g.attempts.length,
      retry: g.attempts.length > 1,
      outcome: g.outcome,
      chosenAttempt: chosen.attempt ?? ((g.chosen ?? 0) + 1),
      budgetMs: v.budgetMs,
      worstOverFactor: v.worstOverFactor,
      worstDeltaMs: worst ? worst.worstDeltaMs : null,
      worstKind: worst ? worst.worstKind : null,
      inside: v.inside,
    };
  };
  const proofOf = (p) => p && Array.isArray(p.attempts) && p.attempts.length ? {
    outcome: p.outcome,
    pass: p.pass,
    chosenAttempt: (p.attempts[p.chosen ?? 0] || p.attempts[0]).attempt ?? ((p.chosen ?? 0) + 1),
    attempts: p.attempts.length,
  } : null;
  const proof = forces.guardProof || {};
  const checkReport = {
    source: "web/checks/report.json",
    app: report.app || pkg.name,
    checkedAt: report.checkedAt || null,
    version: report.version || build.version,
    coreVersion: report.coreVersion || build.coreVersion,
    commit: report.commit || build.commit,
    guard: { "32": tableOf(forces.guard?.["32"]), "48": tableOf(forces.guard?.["48"]) },
    proof: {
      budgetMs: proof.budgetMs ?? null,
      cleanWorstDeltaMs: proof.cleanWorstDeltaMs ?? null,
      slowVmFactor: proof.slowVmFactor ?? null,
      retryInside: proofOf(proof.retryInside),
      slowVm: proofOf(proof.slowVm),
      overBudget: proofOf(proof.overBudget),
    },
  };
  fs.writeFileSync(path.join(DIST, "check-report.json"), JSON.stringify(checkReport, null, 2) + "\n");
  console.log(`Embedded check report: ${checkReport.checkedAt || "unknown time"} (guard 32³ ${checkReport.guard["32"]?.worstOverFactor ?? "?"}, 48³ ${checkReport.guard["48"]?.worstOverFactor ?? "?"})`);
}

console.log(`Built web/dist: ${index.length} presets, wasm ${(wasm.byteLength / 1024).toFixed(1)} KB, version ${build.version} (${build.commit}), core ${build.coreVersion}`);
