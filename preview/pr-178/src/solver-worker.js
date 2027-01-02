// Web Worker for the OpenEmber WASM solver.
//
// The CPU reference solver (openember-web, Rust -> WebAssembly) runs here so
// playback steps, timeline scrubs and bigger grids do not block the page's
// main thread. The page keeps its own engine instance for synchronous work
// (project validation, timeline curves, sprites); this worker owns the run
// state: fields, frame counter and packing for the renderer.
//
// Messages in:  { id, cmd, args }
//   init, load {json,res}, update {json}, reset, step {n,fields}, seek {reset,n}, view {view},
//   volume-chain {chain,time,raw,second}
//   A second Simulation node gets a second wasm engine instance (v0.72.0
//   item 3); Blend uses its live output as the second operand.
// Messages out: { ok: true, frame, res, cells, substeps, forceCalls, steps,
//                 solveMs, stats?, packed? | raw? } or { ok: false, error }
//
// `packed` (WebGL 2): RGBA buffers for texSubImage3D; `raw` (WebGL 1): the
// separate density / temperature / velocity / fuel arrays. Float arrays are
// transferred, not copied.

import { loadEngine } from "./wasm.js";
import { applyVolumeProcessingChain } from "./volume-processing.js";
import { secondSimulationProject } from "./second-solver.js";

let engine = null;
// The second Simulation node's engine, when the graph has two; null otherwise.
let secondEngine = null;
let wasmUrl = null;
let limitsState = { maxTexture: 0, memoryBytes: 0 };

function payloadOf(eng, raw) {
  if (raw) {
    const pr = eng.pressure();
    const f = eng.fields();
    return {
      kind: "webgl1", res: f.res, cells: f.cells,
      density: f.density.slice(), temperature: f.temperature.slice(),
      velocity: f.velocity.slice(), fuel: f.fuel.slice(), age: f.age.slice(),
      pressure: pr.pressure, pressureScale: pr.pressureScale,
    };
  }
  const p = eng.packed();
  return {
    kind: "webgl2", res: p.res, cells: p.cells,
    fields: p.fields.slice(), velocity: p.velocity.slice(),
    pressureScale: p.pressureScale ?? 1.0e-4,
  };
}

function secondProjectFrom(json) {
  try { return secondSimulationProject(JSON.parse(json)); } catch (err) { return null; }
}

function applySecondDomainView(se) {
  const view = typeof engine.domainView === "function" ? engine.domainView() : 0;
  const count = typeof se.domainCount === "function" ? se.domainCount() : 0;
  const valid = view === 0 || view === 255 || (view >= 1 && view <= count);
  se.setDomainView(valid ? view : 0);
}

async function ensureSecondEngine() {
  if (secondEngine) return secondEngine;
  if (!wasmUrl) throw new Error("the solver worker is not loaded yet");
  secondEngine = await loadEngine(wasmUrl);
  if (limitsState.maxTexture || limitsState.memoryBytes) {
    secondEngine.setLimits(limitsState.maxTexture, limitsState.memoryBytes);
  }
  return secondEngine;
}

function statsOf() {
  const f = engine.fields();
  let dSum = 0, tSum = 0, fSum = 0, aSum = 0, dMax = 0, tMax = 0, vSum = 0, vMax = 0, aMax = 0;
  for (let i = 0; i < f.cells; i++) {
    const d = f.density[i]; dSum += d; if (d > dMax) dMax = d;
    const t = f.temperature[i]; tSum += t; if (t > tMax) tMax = t;
    fSum += f.fuel[i];
    const a = f.age ? f.age[i] : 0; aSum += a; if (a > aMax) aMax = a;
    const vx = f.velocity[i * 3], vy = f.velocity[i * 3 + 1], vz = f.velocity[i * 3 + 2];
    const sp = Math.sqrt(vx * vx + vy * vy + vz * vz);
    vSum += sp; if (sp > vMax) vMax = sp;
  }
  return {
    cells: f.cells, densitySum: +dSum.toFixed(2), densityMax: +dMax.toFixed(3),
    temperatureSum: +tSum.toFixed(2), temperatureMax: +tMax.toFixed(3),
    fuelSum: +fSum.toFixed(2), ageSum: +aSum.toFixed(3), ageMax: +aMax.toFixed(4),
    speedSum: +vSum.toFixed(2), speedMax: +vMax.toFixed(3),
  };
}

function snapshot(steps, solveMs, withFields, raw) {
  const out = {
    ok: true,
    frame: engine.frame(), res: engine.res(), cells: engine.cells(),
    substeps: engine.lastSubsteps(), forceCalls: engine.forceCalls(),
    volumeForces: engine.volumeForces(), steps, solveMs,
    second: Boolean(secondEngine), secondCells: secondEngine ? secondEngine.cells() : 0,
    domains: {
      count: engine.domainCount(), view: engine.domainView(),
      stepped: engine.domainsStepped(), order: engine.domainOrder(),
      stats: engine.domainStats ? engine.domainStats() : [],
    },
  };
  const transfer = [];
  if (withFields) {
    out.stats = statsOf();
    if (raw) {
      const pr = engine.pressure();
      const f = engine.fields();
      out.raw = {
        res: f.res, cells: f.cells,
        density: f.density.slice(), temperature: f.temperature.slice(),
        velocity: f.velocity.slice(), fuel: f.fuel.slice(),
        age: f.age ? f.age.slice() : new Float32Array(f.cells),
        pressure: pr.pressure, pressureScale: pr.pressureScale,
      };
      for (const a of Object.values(out.raw)) if (a instanceof Float32Array) transfer.push(a.buffer);
    } else {
      const p = engine.packed();
      out.packed = { res: p.res, cells: p.cells, fields: p.fields.slice(), velocity: p.velocity.slice(), pressureScale: p.pressureScale ?? 1.0e-4 };
      transfer.push(out.packed.fields.buffer, out.packed.velocity.buffer);
    }
  }
  return { out, transfer };
}

function post(id, out, transfer) {
  self.postMessage({ id, ...out }, transfer || []);
}

async function handle({ id, cmd, args = {} }) {
  try {
    if (cmd === "vdb") {
      const bytes = engine.exportVdb({ unitScale: args.unitScale, upAxis: args.upAxis, fields: args.fields, compression: args.compression });
      post(id, { ok: true, bytes }, [bytes.buffer]);
      return;
    }
    if (cmd === "vdb-import") {
      const info = engine.importVdb(args.bytes, { unitScale: args.unitScale, upAxis: args.upAxis, seedDomain: args.seedDomain });
      const { out, transfer } = snapshot(0, 0, true, Boolean(args.raw));
      post(id, { ...out, info, ok: true }, transfer);
      return;
    }
    if (cmd === "mesh-import") {
      const info = engine.importMesh(args.bytes, {
        seedDomain: args.seedDomain, samples: args.samples, scale: args.scale,
        offset: args.offset, rotation: args.rotation,
        density: args.density, temperature: args.temperature, seed: args.seed,
      });
      const { out, transfer } = snapshot(0, 0, true, Boolean(args.raw));
      post(id, { ...out, info, ok: true }, transfer);
      return;
    }
    if (cmd === "init") {
      wasmUrl = args.url || "openember_web.wasm";
      engine = await loadEngine(wasmUrl);
      post(id, { ok: true, wasmBytes: engine.wasmBytes, res: engine.res(), cells: engine.cells(), volumeForces: engine.volumeForces() });
      return;
    }
    if (!engine) throw new Error("the solver worker is not loaded yet");
    if (cmd === "limits") {
      limitsState = { maxTexture: Number(args.maxTexture) || 0, memoryBytes: Number(args.memoryBytes) || 0 };
      engine.setLimits(limitsState.maxTexture, limitsState.memoryBytes);
      if (secondEngine) secondEngine.setLimits(limitsState.maxTexture, limitsState.memoryBytes);
      post(id, { ok: true, limits: { maxTexture: engine.maxTextureLimit(), memoryBytes: engine.memoryLimit(), bytesPerCell: 192 } });
      return;
    }
    if (cmd === "volume-chain") {
      // v0.71.0 item 2: run the active volume processing chain on a copy of
      // the worker's current fields, off the page thread. The worker run state
      // is not changed; the result goes straight back for the WebGL upload.
      // v0.72.0 item 3: when a second Simulation exists, its live output is
      // the Blend second operand.
      const t0 = performance.now();
      const payload = payloadOf(engine, Boolean(args.raw));
      const secondPayload = secondEngine ? payloadOf(secondEngine, Boolean(args.raw)) : null;
      const processed = applyVolumeProcessingChain(payload, args.chain || [], { time: Number(args.time) || 0, maxCells: args.maxCells, second: secondPayload, fastPath: args.fastPath || "", reference: args.reference === true });
      const processMs = performance.now() - t0;
      const buffers = new Set();
      for (const key of ["density", "temperature", "fuel", "velocity"]) {
        const a = processed[key];
        if (a instanceof Float32Array && !buffers.has(a.buffer)) buffers.add(a.buffer);
      }
      if (processed.fields instanceof Float32Array && !buffers.has(processed.fields.buffer)) buffers.add(processed.fields.buffer);
      post(id, { ok: true, payload: processed, processMs, applied: processed !== payload, cells: processed.cells, res: processed.res, second: Boolean(secondEngine), secondCells: secondEngine ? secondEngine.cells() : 0 }, [...buffers]);
    } else if (cmd === "load") {
      const t0 = performance.now();
      engine.loadProject(args.json, args.res);
      const secondJson = secondProjectFrom(args.json);
      if (secondJson) {
        const se = await ensureSecondEngine();
        se.setLimits(limitsState.maxTexture, limitsState.memoryBytes);
        se.loadProject(secondJson, args.res);
        const target = engine.frame();
        if (target > 0) se.step(target);
        applySecondDomainView(se);
      } else {
        secondEngine = null;
      }
      const { out, transfer } = snapshot(0, performance.now() - t0, true, Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "update") {
      const t0 = performance.now();
      engine.updateProject(args.json);
      const secondJson = secondProjectFrom(args.json);
      if (secondJson) {
        const fresh = !secondEngine;
        const se = await ensureSecondEngine();
        se.setLimits(limitsState.maxTexture, limitsState.memoryBytes);
        if (fresh || se.res() !== engine.res()) {
          se.loadProject(secondJson, engine.res());
          const target = engine.frame();
          if (target > 0) se.step(target);
        } else se.updateProject(secondJson);
        applySecondDomainView(se);
      } else {
        secondEngine = null;
      }
      const { out, transfer } = snapshot(0, performance.now() - t0, Boolean(args.withFields), Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "view") {
      // Domain picker: composite, one domain, or boxes. Repacks the same
      // fields, no solver step.
      const view = Number(args.view) || 0;
      engine.setDomainView(view);
      if (secondEngine) {
        // The picker lists the primary domains; keep the second engine on its
        // composite view when the selected index does not exist there.
        const count = typeof secondEngine.domainCount === "function" ? secondEngine.domainCount() : 0;
        const valid = view === 0 || view === 255 || (view >= 1 && view <= count);
        secondEngine.setDomainView(valid ? view : 0);
      }
      const { out, transfer } = snapshot(0, 0, true, Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "reset") {
      engine.reset();
      if (secondEngine) secondEngine.reset();
      const { out, transfer } = snapshot(0, 0, false, false);
      post(id, out, transfer);
    } else if (cmd === "step") {
      const n = Math.max(1, Math.round(Number(args.n) || 1));
      const t0 = performance.now();
      engine.step(n);
      if (secondEngine) secondEngine.step(n);
      const { out, transfer } = snapshot(n, performance.now() - t0, args.fields !== false, Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "benchmark") {
      // Repeats `steps` solver steps `runs` times on the live project and
      // reports ms per step per run, the same fields as
      // `openember benchmark --grid N --runs N --json` on the desktop CPU
      // backend. The grid is the worker's current grid; state advances by
      // runs × steps frames.
      const runs = Math.min(100, Math.max(1, Math.round(Number(args.runs) || 8)));
      const steps = Math.min(20, Math.max(1, Math.round(Number(args.steps) || 3)));
      const samples = [];
      for (let i = 0; i < runs; i++) {
        const t0 = performance.now();
        engine.step(steps);
        if (secondEngine) secondEngine.step(steps);
        samples.push((performance.now() - t0) / steps);
      }
      const sorted = samples.slice().sort((a, b) => a - b);
      const mid = sorted.length >> 1;
      const median = sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
      const mean = samples.reduce((a, b) => a + b, 0) / runs;
      const { out } = snapshot(0, 0, false, false);
      out.benchmark = {
        ok: true, grid: engine.res(), cells: engine.cells(), runs, steps,
        backend: "wasm-cpu", device: "openember-core CPU reference solver (wasm32, one worker thread)",
        threads: 1, hardware_gpu: false,
        median_ms_per_step: +median.toFixed(3), min_ms_per_step: +sorted[0].toFixed(3),
        max_ms_per_step: +sorted[sorted.length - 1].toFixed(3), mean_ms_per_step: +mean.toFixed(3),
        run_ms_per_step: samples.map((v) => +v.toFixed(3)),
      };
      post(id, out);
    } else if (cmd === "seek") {
      // Seek to an absolute frame using the worker's own frame counter, so a
      // playback step already in flight cannot shift the target.
      const target = Math.max(0, Math.round(Number(args.target) || 0));
      const t0 = performance.now();
      if (args.reset || target < engine.frame()) engine.reset();
      const n = target - engine.frame();
      if (n > 0) engine.step(n);
      if (secondEngine) {
        if (args.reset || target < secondEngine.frame()) secondEngine.reset();
        const n2 = target - secondEngine.frame();
        if (n2 > 0) secondEngine.step(n2);
      }
      const { out, transfer } = snapshot(n, performance.now() - t0, true, Boolean(args.raw));
      post(id, out, transfer);
    } else {
      throw new Error("unknown solver command: " + cmd);
    }
  } catch (err) {
    post(id, { ok: false, error: String((err && err.message) || err) });
  }
}

// Commands run in arrival order, one at a time, so edits, seeks and playback
// steps never overtake each other.
let chain = Promise.resolve();
self.onmessage = (e) => {
  const msg = e.data;
  chain = chain.then(() => handle(msg));
};
