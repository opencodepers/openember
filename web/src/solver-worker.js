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
//   volume-chain {chain,time,raw}
// Messages out: { ok: true, frame, res, cells, substeps, forceCalls, steps,
//                 solveMs, stats?, packed? | raw? } or { ok: false, error }
//
// `packed` (WebGL 2): RGBA buffers for texSubImage3D; `raw` (WebGL 1): the
// separate density / temperature / velocity / fuel arrays. Float arrays are
// transferred, not copied.

import { loadEngine } from "./wasm.js";
import { applyVolumeProcessingChain } from "./volume-processing.js";

let engine = null;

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
      const f = engine.fields();
      out.raw = {
        res: f.res, cells: f.cells,
        density: f.density.slice(), temperature: f.temperature.slice(),
        velocity: f.velocity.slice(), fuel: f.fuel.slice(),
        age: f.age ? f.age.slice() : new Float32Array(f.cells),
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
      engine = await loadEngine(args.url || "openember_web.wasm");
      post(id, { ok: true, wasmBytes: engine.wasmBytes, res: engine.res(), cells: engine.cells(), volumeForces: engine.volumeForces() });
      return;
    }
    if (!engine) throw new Error("the solver worker is not loaded yet");
    if (cmd === "limits") {
      engine.setLimits(Number(args.maxTexture) || 0, Number(args.memoryBytes) || 0);
      post(id, { ok: true, limits: { maxTexture: engine.maxTextureLimit(), memoryBytes: engine.memoryLimit(), bytesPerCell: 192 } });
      return;
    }
    if (cmd === "volume-chain") {
      // v0.71.0 item 2: run the active volume processing chain on a copy of
      // the worker's current fields, off the page thread. The worker run state
      // is not changed; the result goes straight back for the WebGL upload.
      const t0 = performance.now();
      let payload;
      if (args.raw) {
        const f = engine.fields();
        payload = {
          kind: "webgl1", res: f.res, cells: f.cells,
          density: f.density.slice(), temperature: f.temperature.slice(),
          velocity: f.velocity.slice(), fuel: f.fuel.slice(), age: f.age.slice(),
        };
      } else {
        const p = engine.packed();
        payload = {
          kind: "webgl2", res: p.res, cells: p.cells,
          fields: p.fields.slice(), velocity: p.velocity.slice(),
          pressureScale: p.pressureScale ?? 1.0e-4,
        };
      }
      const processed = applyVolumeProcessingChain(payload, args.chain || [], { time: Number(args.time) || 0, maxCells: args.maxCells });
      const processMs = performance.now() - t0;
      const buffers = new Set();
      for (const key of ["density", "temperature", "fuel", "velocity"]) {
        const a = processed[key];
        if (a instanceof Float32Array && !buffers.has(a.buffer)) buffers.add(a.buffer);
      }
      if (processed.fields instanceof Float32Array && !buffers.has(processed.fields.buffer)) buffers.add(processed.fields.buffer);
      post(id, { ok: true, payload: processed, processMs, applied: processed !== payload, cells: processed.cells, res: processed.res }, [...buffers]);
    } else if (cmd === "load") {
      const t0 = performance.now();
      engine.loadProject(args.json, args.res);
      const { out, transfer } = snapshot(0, performance.now() - t0, true, Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "update") {
      const t0 = performance.now();
      engine.updateProject(args.json);
      const { out, transfer } = snapshot(0, performance.now() - t0, Boolean(args.withFields), Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "view") {
      // Domain picker: composite, one domain, or boxes. Repacks the same
      // fields, no solver step.
      engine.setDomainView(Number(args.view) || 0);
      const { out, transfer } = snapshot(0, 0, true, Boolean(args.raw));
      post(id, out, transfer);
    } else if (cmd === "reset") {
      engine.reset();
      const { out, transfer } = snapshot(0, 0, false, false);
      post(id, out, transfer);
    } else if (cmd === "step") {
      const n = Math.max(1, Math.round(Number(args.n) || 1));
      const t0 = performance.now();
      engine.step(n);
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
