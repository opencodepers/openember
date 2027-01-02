// v0.76.0 item 3: Node benchmark for the web CPU volume chain. Runs the
// pre-optimization reference kernels and the bit-exact optimized kernels on
// the same synthetic 64³ and 72³ payload with Campfire-style Blur + Volume
// Remap, then prints the best wall time and SHA-256 hashes of the channel
// arrays. Run: node web/scripts/bench-volume-chain.mjs
import crypto from "node:crypto";
import { applyVolumeProcessingChain } from "../src/volume-processing.js";

function makePayload(res) {
  const cells = res ** 3;
  const fields = new Float32Array(cells * 4);
  const velocity = new Float32Array(cells * 4);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = x + res * (y + res * z);
    const dx = (x + 0.5) / res * 2 - 1, dy = (y + 0.5) / res * 2 - 1, dz = (z + 0.5) / res * 2 - 1;
    const r = Math.hypot(dx, dy * 0.7 - 0.2, dz);
    const plume = Math.exp(-r * r * 6) * (0.5 + 0.5 * Math.sin(x * 0.31 + y * 0.17 + z * 0.23));
    fields[i * 4] = Math.max(0, plume * 0.004);
    fields[i * 4 + 1] = Math.max(0, plume * 1.8 + 0.01 * Math.cos(x * 0.2 + z * 0.11));
    fields[i * 4 + 2] = Math.max(0, plume * 0.3);
    fields[i * 4 + 3] = Math.max(0, plume * 4.0);
    velocity[i * 4] = Math.sin(y * 0.2) * 0.5;
    velocity[i * 4 + 1] = plume * 1.2;
    velocity[i * 4 + 2] = Math.cos(x * 0.2) * 0.5;
    velocity[i * 4 + 3] = Math.sin(x * 0.13 + y * 0.19 + z * 0.07) * 0.02;
  }
  return { kind: "webgl2", res, cells, fields, velocity };
}

const chain = [
  { kind: "blur", on: true, type: "blur", radius: 2, passes: 2 },
  {
    kind: "volume_remap", on: true, type: "volume_remap", source: 1, target: 1, operator: 4,
    interpolation: 0, source_range: [0, 0.002], target_range: [0.5, 2.0], curve: [0, 1 / 3, 2 / 3, 1],
    masking: 0, masking_range: [0, 1], noise_seed: 1, noise_scale: 1, noise_position: [0, 0, 0],
    noise_speed: 0, noise_octaves: 3, noise_lacunarity: 2, noise_gain: 0.5, constant: 1,
  },
];
const sha = (a) => crypto.createHash("sha256").update(Buffer.from(a.buffer, a.byteOffset, a.byteLength)).digest("hex");

for (const res of [64, 72]) {
  const payload = makePayload(res);
  const run = (reference) => {
    let best = Infinity, out;
    const times = [];
    for (let k = 0; k < 5; k++) {
      const t0 = performance.now();
      out = applyVolumeProcessingChain(payload, chain, { maxCells: res ** 3, time: 0.5, reference });
      const ms = performance.now() - t0;
      times.push(+ms.toFixed(2));
      if (ms < best) best = ms;
    }
    const f = out.fields, den = new Float32Array(out.cells), tmp = new Float32Array(out.cells);
    for (let i = 0; i < out.cells; i++) { den[i] = f[i * 4]; tmp[i] = f[i * 4 + 1]; }
    return { bestMs: +best.toFixed(2), bestOf5Ms: times, densitySha256: sha(den), temperatureSha256: sha(tmp), fullSha256: sha(f) };
  };
  const ref = run(true), opt = run(false);
  console.log(JSON.stringify({
    res, cells: res ** 3, reference: ref, optimized: opt,
    identicalDensity: ref.densitySha256 === opt.densitySha256,
    identicalTemperature: ref.temperatureSha256 === opt.temperatureSha256,
    identicalAllChannels: ref.fullSha256 === opt.fullSha256,
  }));
}
