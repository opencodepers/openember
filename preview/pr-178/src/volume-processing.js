// Browser viewport volume processing chain (v0.70.0 item 7).
//
// Desktop `openember-cli/src/volume_ops.rs` walks from the Render node's
// Volume/Simulation input back through Blur, Remap, Transform and the split
// Volume Processing nodes, then the renderer shader applies the look. The web
// page has one solver output, so the same chain is applied here as a pure CPU
// pass on a copy of the packed fields before they upload to the WebGL renderer.
// The solver output (`state.solver.payload`) is never mutated.
//
// Matching desktop:
// - Blur: star blur over the six axis neighbours, radius in cells and 1..3
//   passes, matching raymarch.wgsl `density_at`/`blurred_temperature`.
// - Remap: `RemapParams::sample` (low, high, curve, clamp) on density.
// - Transform / Volume Transform: inverse move, scale and Z/Y/X rotation, then
//   trilinear ClampToEdge sample, plus the Slice mask along X/Y/Z.
// - Volume Remap: source code, range, curve interpolation, operator and mask
//   range with the desktop codes; sources read the current processed fields,
//   including raw pressure from velocity alpha (WebGL 2 only).
// - Volume Blend / Blend: cell arithmetic from render `blend.rs` for smoke,
//   temperature and smoke age. When a second Simulation exists (v0.72.0 item
//   3), the second operand is the second live solver output, matching desktop's
//   second solver; with one solver it falls back to the processed volume at
//   the Blend step. Smoke age travels with the density/temperature/fuel copy
//   through the chain; add uses the desktop 120 s age bound.
// - Volume Blur: motion blur, sharpen and dilate follow the desktop shader
//   shape (back/self/ahead along velocity or ±X), with the fuel channel done
//   along X as the shader does. Limit: the shader's sample-time post process is
//   applied once per field cell here, not per raymarch sample, and the small
//   fuel/style reach terms are simplified to whole cells.
//
// The pass runs only when a volume processing node is active and wired into
// the Render node's Volume/Simulation input, and only up to
// VOLUME_CPU_MAX_CELLS (72³, v0.76.0 item 3 after the bit-exact faster path
// measured at or below the old 64³ reference time); larger grids keep the plan
// readout and skip the CPU pass so the page does not freeze. Deterministic for
// fixed inputs.

import {
  volumeNodeValue, isVolumeNode, volumeBlendCell, volumeRemapSample,
  volumeRemapTransform, volumeSliceSample,
} from "./node-math.js";

export const VOLUME_CPU_MAX_CELLS = 72 * 72 * 72;

const isFlowKind = (kind) => kind === "volume" || kind === "simulation";
const finite = (v, fallback) => { const n = Number(v); return Number.isFinite(n) ? n : fallback; };
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

// Ordered active volume chain wired into the Render node, from the solver
// toward the render (desktop volume_ops::ops order).
export function volumeProcessingChain(graph) {
  const nodes = Array.isArray(graph?.nodes) ? graph.nodes : [];
  const links = Array.isArray(graph?.links) ? graph.links : [];
  const render = nodes.find((n) => n && n.type === "render");
  if (!render) return [];
  const inputLink = (nodeId, preferVolume = false) => {
    const found = links.filter((l) => Number(l?.to?.node) === Number(nodeId)
      && String(l?.to?.pin?.direction || "input") === "input"
      && isFlowKind(String(l?.to?.pin?.kind || "")));
    if (preferVolume) {
      const volume = found.find((l) => String(l.from?.pin?.kind || "") === "volume");
      if (volume) return volume;
    }
    return found[0] || null;
  };
  let link = inputLink(render.id);
  let current = link ? link.from?.node : null;
  const found = [];
  const seen = new Set();
  while (current != null && !seen.has(Number(current)) && found.length < 64) {
    seen.add(Number(current));
    const node = nodes.find((n) => Number(n.id) === Number(current));
    if (!node || !isVolumeNode(node.type)) break;
    const plan = volumeNodeValue(node, graph);
    if (plan && plan.on) found.push({ ...plan, id: node.id, type: node.type });
    link = inputLink(node.id, node.type === "blend" || node.type === "volume_blend");
    current = link ? link.from?.node : null;
  }
  found.reverse();
  return found;
}

function payloadFields(payload, maxCells = VOLUME_CPU_MAX_CELLS) {
  const res = Math.max(1, Math.trunc(finite(payload?.res, 0)));
  const cells = Math.max(0, Math.trunc(finite(payload?.cells, res * res * res)));
  if (!res || cells !== res * res * res) return null;
  // Check the CPU limit before copying or allocating any channel arrays.
  if (cells > maxCells) return null;
  if (payload.fields instanceof Float32Array) {
    const den = new Float32Array(cells), tmp = new Float32Array(cells), fuel = new Float32Array(cells), age = new Float32Array(cells);
    const src = payload.fields;
    if (src.length < cells * 4) return null;
    for (let i = 0; i < cells; i++) {
      den[i] = finite(src[i * 4], 0);
      tmp[i] = finite(src[i * 4 + 1], 0);
      fuel[i] = finite(src[i * 4 + 2], 0);
      age[i] = Math.max(0, finite(src[i * 4 + 3], 0));
    }
    return { packed: true, res, cells, den, tmp, fuel, age, payload };
  }
  if (payload.density instanceof Float32Array && payload.temperature instanceof Float32Array && payload.fuel instanceof Float32Array) {
    return {
      packed: false, res, cells,
      den: Float32Array.from(payload.density),
      tmp: Float32Array.from(payload.temperature),
      fuel: Float32Array.from(payload.fuel),
      age: payload.age instanceof Float32Array && payload.age.length >= cells ? Float32Array.from(payload.age.subarray(0, cells)) : new Float32Array(cells),
      payload,
    };
  }
  return null;
}

function repack(fields) {
  const { payload, res, cells, den, tmp, fuel, age } = fields;
  if (fields.packed) {
    const out = new Float32Array(cells * 4);
    for (let i = 0; i < cells; i++) {
      out[i * 4] = den[i];
      out[i * 4 + 1] = tmp[i];
      out[i * 4 + 2] = fuel[i];
      out[i * 4 + 3] = age[i];
    }
    return { ...payload, kind: payload.kind || "webgl2", res, cells, fields: out, velocity: fields.velocity || payload.velocity };
  }
  return {
    ...payload, res, cells,
    density: den, temperature: tmp, fuel, age,
    velocity: fields.velocity || payload.velocity,
  };
}

const cellAt = (x, y, z, res) => x + res * (y + res * z);

// Web viewport world half-extent in metres (renderer WORLD = 2.16).
// Metre-based processing parameters (Transform position, Noise offset/scale)
// are converted to the solver's normalized -1..1 space with this factor.
const WORLD_HALF = 1.08;

// Trilinear sample at cell coordinates, ClampToEdge like the desktop sampler.
function sampleCell(arr, res, cx, cy, cz) {
  const x = clamp(cx, 0, res - 1), y = clamp(cy, 0, res - 1), z = clamp(cz, 0, res - 1);
  const x0 = Math.floor(x), y0 = Math.floor(y), z0 = Math.floor(z);
  const x1 = Math.min(res - 1, x0 + 1), y1 = Math.min(res - 1, y0 + 1), z1 = Math.min(res - 1, z0 + 1);
  const fx = x - x0, fy = y - y0, fz = z - z0;
  const c000 = arr[cellAt(x0, y0, z0, res)], c100 = arr[cellAt(x1, y0, z0, res)];
  const c010 = arr[cellAt(x0, y1, z0, res)], c110 = arr[cellAt(x1, y1, z0, res)];
  const c001 = arr[cellAt(x0, y0, z1, res)], c101 = arr[cellAt(x1, y0, z1, res)];
  const c011 = arr[cellAt(x0, y1, z1, res)], c111 = arr[cellAt(x1, y1, z1, res)];
  const a = c000 + (c100 - c000) * fx, b = c010 + (c110 - c010) * fx;
  const c = c001 + (c101 - c001) * fx, d = c011 + (c111 - c011) * fx;
  const e = a + (b - a) * fy, f = c + (d - c) * fy;
  return e + (f - e) * fz;
}

function velocityAt(payload, i) {
  const vel = payload.velocity;
  if (!(vel instanceof Float32Array)) return [0, 0, 0];
  if (payload.fields instanceof Float32Array || payload.kind === "webgl2") {
    const o = i * 4;
    return [finite(vel[o], 0), finite(vel[o + 1], 0), finite(vel[o + 2], 0)];
  }
  const o = i * 3;
  return [finite(vel[o], 0), finite(vel[o + 1], 0), finite(vel[o + 2], 0)];
}

// Desktop vp_source code 6 (ModSource::Vorticity, the pressure magnitude) reads
// abs(pressure_volume.r): the raw last projection pressure. The WebGL 2 packed payload carries that same raw
// pressure in velocity alpha (the Pressure AOV divides by pressureScale, but
// Volume Remap does not). WebGL 1 has no pressure channel, so it reads 0.
function pressureAt(payload, i) {
  const vel = payload?.velocity;
  if (!(vel instanceof Float32Array)) return 0;
  if (!(payload.fields instanceof Float32Array || payload.kind === "webgl2")) return 0;
  const o = i * 4 + 3;
  return o < vel.length ? Math.abs(finite(vel[o], 0)) : 0;
}

function starBlurReference(src, res, radius, passes) {
  const n = res * res * res;
  const out = new Float32Array(n);
  const r = Math.max(0, finite(radius, 0));
  const p = clamp(Math.trunc(finite(passes, 2)), 1, 3);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    let total = src[cellAt(x, y, z, res)], weight = 1;
    for (let ring = 1; ring <= p; ring++) {
      const step = r * ring, share = 0.5 / ring;
      weight += share * 6;
      total += share * (
        sampleCell(src, res, x + step, y, z) + sampleCell(src, res, x - step, y, z)
        + sampleCell(src, res, x, y + step, z) + sampleCell(src, res, x, y - step, z)
        + sampleCell(src, res, x, y, z + step) + sampleCell(src, res, x, y, z - step)
      );
    }
    out[cellAt(x, y, z, res)] = total / weight;
  }
  return out;
}

// v0.76.0 item 3: bit-exact star blur. Every blur tap is axis-aligned, so
// the other two coordinates are integers and sampleCell collapses to the
// one-dimensional lerp below (the zeros only multiply by 0 and add back the
// same value). Tap tables are precomputed per ring; the loop order keeps x
// contiguous and allocates only the output array.
function axisTapTable(res, step, sign) {
  const lo = new Int32Array(res), hi = new Int32Array(res), f = new Float64Array(res);
  for (let x = 0; x < res; x++) {
    const c = clamp(x + sign * step, 0, res - 1);
    const x0 = Math.floor(c), x1 = Math.min(res - 1, x0 + 1);
    lo[x] = x0; hi[x] = x1; f[x] = c - x0;
  }
  return { lo, hi, f };
}

function starBlur(src, res, radius, passes) {
  const n = res * res * res;
  const out = new Float32Array(n);
  const r = Math.max(0, finite(radius, 0));
  const p = clamp(Math.trunc(finite(passes, 2)), 1, 3);
  const rings = [];
  let weight = 1;
  for (let ring = 1; ring <= p; ring++) {
    const step = r * ring, share = 0.5 / ring;
    weight += share * 6;
    rings.push({
      share,
      xp: axisTapTable(res, step, 1), xm: axisTapTable(res, step, -1),
      yp: axisTapTable(res, step, 1), ym: axisTapTable(res, step, -1),
      zp: axisTapTable(res, step, 1), zm: axisTapTable(res, step, -1),
    });
  }
  const res2 = res * res;
  for (let z = 0; z < res; z++) {
    for (let y = 0; y < res; y++) {
      const bxBase = res * (y + res * z);
      const byBase = res2 * z;
      const bzBase = res * y;
      for (let x = 0; x < res; x++) {
        const i = bxBase + x;
        let total = src[i];
        for (let t = 0; t < rings.length; t++) {
          const q = rings[t];
          const px0 = q.xp.lo[x], px1 = q.xp.hi[x], pfx = q.xp.f[x];
          const mx0 = q.xm.lo[x], mx1 = q.xm.hi[x], mfx = q.xm.f[x];
          const a = bxBase + px0, b = bxBase + px1;
          const sxp = src[a] + (src[b] - src[a]) * pfx;
          const c = bxBase + mx0, d = bxBase + mx1;
          const sxm = src[c] + (src[d] - src[c]) * mfx;
          const py0 = q.yp.lo[y], py1 = q.yp.hi[y], pfy = q.yp.f[y];
          const my0 = q.ym.lo[y], my1 = q.ym.hi[y], mfy = q.ym.f[y];
          const e = byBase + py0 * res + x, f = byBase + py1 * res + x;
          const syp = src[e] + (src[f] - src[e]) * pfy;
          const g = byBase + my0 * res + x, h = byBase + my1 * res + x;
          const sym = src[g] + (src[h] - src[g]) * mfy;
          const pz0 = q.zp.lo[z] * res2, pz1 = q.zp.hi[z] * res2, pfz = q.zp.f[z];
          const mz0 = q.zm.lo[z] * res2, mz1 = q.zm.hi[z] * res2, mfz = q.zm.f[z];
          const bzx = bzBase + x;
          const j = bzx + pz0, k = bzx + pz1;
          const szp = src[j] + (src[k] - src[j]) * pfz;
          const l = bzx + mz0, m = bzx + mz1;
          const szm = src[l] + (src[m] - src[l]) * mfz;
          total += q.share * (sxp + sxm + syp + sym + szp + szm);
        }
        out[i] = total / weight;
      }
    }
  }
  return out;
}

function inversePoint(plan, px, py, pz) {
  const pos = Array.isArray(plan.position) ? plan.position : [0, 0, 0];
  const scale = Array.isArray(plan.scale) ? plan.scale : [1, 1, 1];
  const rot = Array.isArray(plan.rotation_rad) ? plan.rotation_rad : [0, 0, 0];
  let x = (px - finite(pos[0], 0) / WORLD_HALF) / finite(scale[0], 1);
  let y = (py - finite(pos[1], 0) / WORLD_HALF) / finite(scale[1], 1);
  let z = (pz - finite(pos[2], 0) / WORLD_HALF) / finite(scale[2], 1);
  let cz = Math.cos(-finite(rot[2], 0)), sz = Math.sin(-finite(rot[2], 0));
  let nx = x * cz - y * sz, ny = x * sz + y * cz;
  x = nx; y = ny;
  let cy = Math.cos(-finite(rot[1], 0)), sy = Math.sin(-finite(rot[1], 0));
  nx = x * cy + z * sy; let nz = -x * sy + z * cy;
  x = nx; z = nz;
  let cx = Math.cos(-finite(rot[0], 0)), sx = Math.sin(-finite(rot[0], 0));
  ny = y * cx - z * sx; nz = y * sx + z * cx;
  y = ny; z = nz;
  return [x, y, z];
}

function sampleCellStride(arr, res, cx, cy, cz, stride, channel) {
  const x = clamp(cx, 0, res - 1), y = clamp(cy, 0, res - 1), z = clamp(cz, 0, res - 1);
  const x0 = Math.floor(x), y0 = Math.floor(y), z0 = Math.floor(z);
  const x1 = Math.min(res - 1, x0 + 1), y1 = Math.min(res - 1, y0 + 1), z1 = Math.min(res - 1, z0 + 1);
  const fx = x - x0, fy = y - y0, fz = z - z0;
  const at = (xx, yy, zz) => arr[cellAt(xx, yy, zz, res) * stride + channel];
  const c000 = at(x0, y0, z0), c100 = at(x1, y0, z0);
  const c010 = at(x0, y1, z0), c110 = at(x1, y1, z0);
  const c001 = at(x0, y0, z1), c101 = at(x1, y0, z1);
  const c011 = at(x0, y1, z1), c111 = at(x1, y1, z1);
  const a = c000 + (c100 - c000) * fx, b = c010 + (c110 - c010) * fx;
  const c = c001 + (c101 - c001) * fx, d = c011 + (c111 - c011) * fx;
  const e = a + (b - a) * fy, f = c + (d - c) * fy;
  return e + (f - e) * fz;
}

function transformFields(fields, plan) {
  const { res, den, tmp, fuel, age, payload } = fields;
  const od = new Float32Array(den.length), ot = new Float32Array(tmp.length), of = new Float32Array(fuel.length), oa = new Float32Array(age.length);
  const xform = plan.xform_on !== false;
  const sliceOn = Boolean(plan.slice_on);
  const axis = clamp(Math.trunc(finite(plan.slice_axis, 0)), 0, 2);
  const vel = payload?.velocity;
  const packedVel = payload?.fields instanceof Float32Array || payload?.kind === "webgl2";
  const velStride = packedVel ? 4 : 3;
  const hasVel = xform && vel instanceof Float32Array && vel.length >= res * res * res * velStride;
  const ov = hasVel ? new Float32Array(vel.length) : null;
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = cellAt(x, y, z, res);
    const px = ((x + 0.5) / res) * 2 - 1, py = ((y + 0.5) / res) * 2 - 1, pz = ((z + 0.5) / res) * 2 - 1;
    let cx = x, cy = y, cz = z;
    if (xform) {
      const q = inversePoint(plan, px, py, pz);
      cx = ((q[0] + 1) * 0.5) * res - 0.5;
      cy = ((q[1] + 1) * 0.5) * res - 0.5;
      cz = ((q[2] + 1) * 0.5) * res - 0.5;
    }
    let d = sampleCell(den, res, cx, cy, cz);
    let t = sampleCell(tmp, res, cx, cy, cz);
    let f = sampleCell(fuel, res, cx, cy, cz);
    let a = Math.max(0, sampleCell(age, res, cx, cy, cz));
    if (sliceOn) {
      const p = [px, py, pz];
      const u = (p[axis] + 1) * 0.5;
      const k = volumeSliceSample({
        slice_on: true, slice_offset: plan.slice_offset, slice_width: plan.slice_width, slice_ramp: plan.slice_ramp,
      }, u);
      d *= k; t *= k; f *= k; a *= k;
    }
    od[i] = d; ot[i] = t; of[i] = f; oa[i] = a;
    if (ov) {
      for (let c = 0; c < 3; c++) ov[i * velStride + c] = sampleCellStride(vel, res, cx, cy, cz, velStride, c);
      // The packed velocity alpha is raw pressure; like desktop sample_pressure
      // it stays on the raw grid, not the transformed velocity sample.
      if (packedVel) ov[i * velStride + 3] = vel[i * velStride + 3];
    }
  }
  fields.den = od; fields.tmp = ot; fields.fuel = of; fields.age = oa;
  if (ov) {
    fields.velocity = ov;
    fields.payload = { ...payload, velocity: ov };
  }
}

function vpHash(x, y, z, seed) {
  let h = (Math.imul(x >>> 0, 374761393) ^ Math.imul(y >>> 0, 668265263) ^ Math.imul(z >>> 0, 1274126177)) >>> 0;
  h = (h ^ Math.imul(seed >>> 0, 2246822519)) >>> 0;
  h = Math.imul((h ^ (h >>> 13)) >>> 0, 1274126177) >>> 0;
  h = (h ^ (h >>> 16)) >>> 0;
  return (h & 16777215) / 16777215;
}

function vpValueNoise(px, py, pz, seed) {
  const ix = Math.floor(px), iy = Math.floor(py), iz = Math.floor(pz);
  const fx = px - ix, fy = py - iy, fz = pz - iz;
  const ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy), uz = fz * fz * (3 - 2 * fz);
  const a = vpHash(ix, iy, iz, seed), b = vpHash(ix + 1, iy, iz + 1, seed);
  const c = vpHash(ix, iy + 1, iz, seed), d = vpHash(ix + 1, iy + 1, iz + 1, seed);
  const ab = a + (b - a) * ux, cd = c + (d - c) * uy;
  return ab + (cd - ab) * uz;
}

function vpNoise(plan, p, time) {
  const offset = Array.isArray(plan.noise_position) ? plan.noise_position : [0, 0, 0];
  const scale = Math.max(1.0e-4, finite(plan.noise_scale, 1));
  const seed = Math.trunc(finite(plan.noise_seed, 1));
  const octaves = clamp(Math.trunc(finite(plan.noise_octaves, 3)), 1, 8);
  const lacunarity = Math.max(1.0e-4, finite(plan.noise_lacunarity, 2));
  const gain = Math.max(0, finite(plan.noise_gain, 0.5));
  const unitOffset = [finite(offset[0], 0) / WORLD_HALF, finite(offset[1], 0) / WORLD_HALF, finite(offset[2], 0) / WORLD_HALF];
  const unitScale = scale / WORLD_HALF;
  const qx = (p[0] - unitOffset[0]) / unitScale;
  const qy = (p[1] - unitOffset[1]) / unitScale;
  const qz = (p[2] - unitOffset[2]) / unitScale + time * finite(plan.noise_speed, 0);
  let amplitude = 1, frequency = 1, sum = 0, norm = 0;
  for (let i = 0; i < octaves; i++) {
    const shifted = i * 13.1;
    sum += amplitude * vpValueNoise(qx * frequency + shifted, qy * frequency + shifted, qz * frequency + shifted, seed + i);
    norm += amplitude; amplitude *= gain; frequency *= lacunarity;
  }
  return sum / Math.max(norm, 1.0e-4);
}

// Desktop raymarch.wgsl vp_source codes.
function sourceValue(code, own, ctx) {
  switch (Math.trunc(finite(code, 0))) {
    case 1: case 8: case 9: return ctx.den;
    case 2: case 4: return ctx.tmp;
    case 3: return ctx.fuel;
    case 5: return Math.hypot(ctx.vx, ctx.vy, ctx.vz);
    case 6: return ctx.pressure;
    case 7: return ctx.height;
    case 10: return ctx.sdf;
    case 11: return vpNoise(ctx.plan, ctx.p, ctx.time);
    case 12: return finite(ctx.plan.constant, 1);
    default: return own;
  }
}

const INTERP_NAMES = ["linear", "smooth", "constant"];
const OP_NAMES = ["replace", "add_sub", "min", "max", "multiply"];

function applyVolumeRemapReference(fields, plan, time) {
  const { res, den, tmp, fuel, age, payload } = fields;
  const p = {
    source_range: plan.source_range, target_range: plan.target_range,
    masking_range: plan.masking_range, remapping_curve: plan.curve,
    interpolation: INTERP_NAMES[clamp(Math.trunc(finite(plan.interpolation, 0)), 0, 2)],
    operator: OP_NAMES[clamp(Math.trunc(finite(plan.operator, 4)), 0, 4)],
    masking_source: Math.trunc(finite(plan.masking, 0)) === 0 ? "none" : "height",
  };
  const target = Math.trunc(finite(plan.target, 1));
  const src = Math.trunc(finite(plan.source, 0));
  const masking = Math.trunc(finite(plan.masking, 0));
  const od = new Float32Array(den.length), ot = new Float32Array(tmp.length), of = new Float32Array(fuel.length), oa = new Float32Array(age.length);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = cellAt(x, y, z, res);
    const px = ((x + 0.5) / res) * 2 - 1, py = ((y + 0.5) / res) * 2 - 1, pz = ((z + 0.5) / res) * 2 - 1;
    const v = velocityAt(payload, i);
    const ctx = {
      den: den[i], tmp: tmp[i], fuel: fuel[i], vx: v[0], vy: v[1], vz: v[2],
      pressure: pressureAt(payload, i),
      height: clamp((py + 1) * 0.5, 0, 1), sdf: clamp(1 - Math.hypot(px, py, pz), 0, 1),
      p: [px, py, pz], plan, time,
    };
    const mask = masking > 0 ? sourceValue(masking, 0, ctx) : 0;
    const map = (own) => volumeRemapTransform(p, sourceValue(src, own, ctx), own, mask);
    const all = target === 5;
    if (all || target === 1) od[i] = map(den[i]); else od[i] = den[i];
    if (all || target === 2 || target === 4) ot[i] = map(tmp[i]); else ot[i] = tmp[i];
    if (all || target === 3) of[i] = map(fuel[i]); else of[i] = fuel[i];
    if (all) oa[i] = Math.max(0, map(age[i])); else oa[i] = age[i];
  }
  fields.den = od; fields.tmp = ot; fields.fuel = of; fields.age = oa;
}

// v0.76.0 item 3: bit-exact Volume Remap. Plan rows are read once, output is
// written in place (every cell reads only itself), and no per-cell context,
// closure or vector object is allocated. The arithmetic and order match
// volumeRemapTransform/sourceValue.
function applyVolumeRemap(fields, plan, time) {
  const { res, den, tmp, fuel, age, payload } = fields;
  const sr = Array.isArray(plan.source_range) ? plan.source_range : [];
  const tr = Array.isArray(plan.target_range) ? plan.target_range : [];
  const mr = Array.isArray(plan.masking_range) ? plan.masking_range : [];
  const cr = Array.isArray(plan.curve) ? plan.curve : [];
  const sr0 = finite(sr[0], 0), sr1 = finite(sr[1], 1);
  const tr0 = finite(tr[0], 0), tr1 = finite(tr[1], 1);
  const ml0 = finite(mr[0], 0), ml1 = finite(mr[1], 1);
  const curve0 = finite(cr[0], 0), curve1 = finite(cr[1], 1 / 3), curve2 = finite(cr[2], 2 / 3), curve3 = finite(cr[3], 1);
  const curve = [curve0, curve1, curve2, curve3];
  const span = Math.max(1.0e-4, sr1 - sr0);
  const trDelta = tr1 - tr0;
  const maskLow = ml0, maskWidth = Math.max(1.0e-4, ml1 - ml0);
  const interp = clamp(Math.trunc(finite(plan.interpolation, 0)), 0, 2);
  const op = clamp(Math.trunc(finite(plan.operator, 4)), 0, 4);
  const target = Math.trunc(finite(plan.target, 1));
  const srcCode = Math.trunc(finite(plan.source, 0));
  const maskCode = Math.trunc(finite(plan.masking, 0));
  const maskNone = maskCode === 0;
  const all = target === 5;
  const doDen = all || target === 1, doTmp = all || target === 2 || target === 4;
  const doFuel = all || target === 3, doAge = all;
  if (!doDen && !doTmp && !doFuel && !doAge) return;
  const needP = srcCode >= 7 && srcCode <= 11 || maskCode >= 7 && maskCode <= 11;
  const needHeight = srcCode === 7 || maskCode === 7;
  const needSdf = srcCode === 10 || maskCode === 10;
  const needNoise = srcCode === 11 || maskCode === 11;
  const needVel5 = srcCode === 5 || maskCode === 5;
  const needPres6 = srcCode === 6 || maskCode === 6;
  const vel = payload?.velocity;
  const packedVel = payload?.fields instanceof Float32Array || payload?.kind === "webgl2";
  const hasVel = vel instanceof Float32Array;
  const velStride = packedVel ? 4 : 3;
  const constVal = finite(plan.constant, 1);
  const invSpan = (v) => (v - sr0) / span;
  const curveAt = (x) => {
    if (x >= 1) return curve[3];
    const scale = x * 3;
    const index = Math.min(2, Math.floor(scale));
    const t = scale - index;
    const a = curve[index], b = curve[index + 1];
    if (interp === 1) { const s = t * t * (3 - 2 * t); return a + (b - a) * s; }
    if (interp === 2) return a;
    return a + (b - a) * t;
  };
  const remap = (source, t, maskGain) => {
    const normalized = clamp(invSpan(source), 0, 1);
    const curved = curveAt(normalized);
    const value = tr0 + trDelta * curved;
    let changed;
    if (op === 0) changed = value;
    else if (op === 1) changed = t + value;
    else if (op === 2) changed = Math.min(t, value);
    else if (op === 3) changed = Math.max(t, value);
    else changed = t * value;
    const gain = maskNone ? 1 : maskGain;
    return t + (changed - t) * gain;
  };
  const srcValue = (code, own, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz) => {
    switch (code) {
      case 1: case 8: case 9: return denI;
      case 2: case 4: return tmpI;
      case 3: return fuelI;
      case 5: return Math.hypot(vx, vy, vz);
      case 6: return pressure;
      case 7: return clamp((py + 1) * 0.5, 0, 1);
      case 10: return clamp(1 - Math.hypot(px, py, pz), 0, 1);
      case 11: return vpNoise(plan, [px, py, pz], time);
      case 12: return constVal;
      default: return own;
    }
  };
  for (let z = 0; z < res; z++) {
    for (let y = 0; y < res; y++) {
      const row = res * (y + res * z);
      for (let x = 0; x < res; x++) {
        const i = row + x;
        const denI = den[i], tmpI = tmp[i], fuelI = fuel[i], ageI = age[i];
        let px = 0, py = 0, pz = 0;
        if (needP) {
          px = ((x + 0.5) / res) * 2 - 1;
          py = ((y + 0.5) / res) * 2 - 1;
          pz = ((z + 0.5) / res) * 2 - 1;
        }
        let vx = 0, vy = 0, vz = 0, pressure = 0;
        if (needVel5 && hasVel) {
          const o = i * velStride;
          vx = finite(vel[o], 0); vy = finite(vel[o + 1], 0); vz = finite(vel[o + 2], 0);
        }
        if (needPres6 && hasVel && packedVel) {
          const o = i * 4 + 3;
          pressure = o < vel.length ? Math.abs(finite(vel[o], 0)) : 0;
        }
        let maskGain = 0;
        if (!maskNone) {
          const mv = srcValue(maskCode, 0, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz);
          maskGain = clamp((mv - maskLow) / maskWidth, 0, 1);
        }
        if (doDen) {
          const sv = srcValue(srcCode, denI, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz);
          den[i] = remap(sv, denI, maskGain);
        }
        if (doTmp) {
          const sv = srcValue(srcCode, tmpI, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz);
          tmp[i] = remap(sv, tmpI, maskGain);
        }
        if (doFuel) {
          const sv = srcValue(srcCode, fuelI, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz);
          fuel[i] = remap(sv, fuelI, maskGain);
        }
        if (doAge) {
          const sv = srcValue(srcCode, ageI, denI, tmpI, fuelI, vx, vy, vz, pressure, py, px, pz);
          age[i] = Math.max(0, remap(sv, ageI, maskGain));
        }
      }
    }
  }
}

function applyBlend(fields, plan, operand) {
  const { den, tmp, fuel, age } = fields;
  const mode = plan.mode || "mix", factor = finite(plan.factor, 0.5);
  const smoke = plan.smoke !== false, temp = plan.temperature !== false, ageOn = plan.age !== false;
  if (!smoke && !temp && !ageOn) return;
  const od = smoke ? new Float32Array(den.length) : den;
  const ot = temp ? new Float32Array(tmp.length) : tmp;
  const oa = ageOn ? new Float32Array(age.length) : age;
  for (let i = 0; i < den.length; i++) {
    if (smoke) od[i] = Math.max(0, volumeBlendCell(mode, den[i], operand.den[i], factor));
    if (temp) ot[i] = Math.max(0, volumeBlendCell(mode, tmp[i], operand.tmp[i], factor));
    if (ageOn) oa[i] = Math.max(0, volumeBlendCell(mode, age[i], operand.age[i], factor, 120));
  }
  fields.den = od; fields.tmp = ot; fields.age = oa;
  void fuel;
}

function applyVolumeBlur(fields, plan) {
  const { res, den, tmp, fuel, age, payload } = fields;
  const mode = Math.trunc(finite(plan.mode, 0));
  if (mode === 0) return;
  const styles = Array.isArray(plan.styles) ? plan.styles : [0, 0, 0, 0];
  const motion = Math.max(0, finite(plan.motion_blur_intensity, 0.5));
  const sharpen = Array.isArray(plan.sharpen) ? plan.sharpen : [0, 0, 0, 0, 0];
  const dilate = Array.isArray(plan.dilate) ? plan.dilate : [0, 0, 0, 0, 0];
  const softness = clamp(finite(plan.dilate_softness, 0), 0, 1);
  const od = new Float32Array(den.length), ot = new Float32Array(tmp.length), of = new Float32Array(fuel.length), oa = new Float32Array(age.length);
  if (mode === 1) {
    const sDen = Math.trunc(finite(styles[0], 0)), sTmp = Math.trunc(finite(styles[1], 0)), sFuel = Math.trunc(finite(styles[2], 0));
    for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
      const i = cellAt(x, y, z, res);
      const v = velocityAt(payload, i);
      const ox = v[0] * motion, oy = v[1] * motion, oz = v[2] * motion;
      const motionSample = (arr, style) => {
        if (style <= 0) return arr[i];
        const back = sampleCell(arr, res, x - ox, y - oy, z - oz);
        const ahead = sampleCell(arr, res, x + ox, y + oy, z + oz);
        return style === 1 ? 0.5 * (back + ahead) : 0.25 * back + 0.5 * arr[i] + 0.25 * ahead;
      };
      od[i] = motionSample(den, sDen); ot[i] = motionSample(tmp, sTmp); oa[i] = Math.max(0, motionSample(age, sDen));
      if (sFuel <= 0) of[i] = fuel[i];
      else {
        const reach = Math.max(1, motion * sFuel);
        const left = sampleCell(fuel, res, x - reach, y, z), right = sampleCell(fuel, res, x + reach, y, z);
        of[i] = 0.25 * left + 0.5 * fuel[i] + 0.25 * right;
      }
    }
  } else if (mode === 2) {
    const gDen = finite(sharpen[0], 0) + finite(sharpen[4], 0);
    const gTmp = finite(sharpen[1], 0) + finite(sharpen[2], 0);
    const gFuel = finite(sharpen[3], 0);
    for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
      const i = cellAt(x, y, z, res);
      const ringDen = 0.5 * (sampleCell(den, res, x - 1, y, z) + sampleCell(den, res, x + 1, y, z));
      const ringTmp = 0.5 * (sampleCell(tmp, res, x - 1, y, z) + sampleCell(tmp, res, x + 1, y, z));
      const reach = Math.max(1, motion * Math.max(1, Math.trunc(finite(styles[2], 1))));
      const fRing = 0.5 * (sampleCell(fuel, res, x - reach, y, z) + sampleCell(fuel, res, x + reach, y, z));
      const ringAge = 0.5 * (sampleCell(age, res, x - 1, y, z) + sampleCell(age, res, x + 1, y, z));
      od[i] = Math.max(den[i] + gDen * (den[i] - ringDen), 0);
      ot[i] = Math.max(tmp[i] + gTmp * (tmp[i] - ringTmp), 0);
      of[i] = Math.max(fuel[i] + gFuel * (fuel[i] - fRing), 0);
      oa[i] = Math.max(age[i] + gDen * (age[i] - ringAge), 0);
    }
  } else if (mode === 3) {
    const rDen = Math.max(0, finite(dilate[0], 0) + finite(dilate[4], 0));
    const rTmp = Math.max(0, finite(dilate[1], 0) + finite(dilate[2], 0));
    const rFuel = Math.max(0, motion * Math.max(1, Math.trunc(finite(styles[2], 1))));
    const grow = (arr, x, y, z, i, reach, useMax) => {
      if (!(reach > 0)) return arr[i];
      const left = sampleCell(arr, res, x - reach, y, z), right = sampleCell(arr, res, x + reach, y, z);
      const ring = useMax ? Math.max(left, right) : 0.5 * (left + right);
      const grown = Math.max(arr[i], ring);
      return arr[i] + (grown - arr[i]) * (1 - softness);
    };
    for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
      const i = cellAt(x, y, z, res);
      od[i] = grow(den, x, y, z, i, rDen, false);
      ot[i] = grow(tmp, x, y, z, i, rTmp, false);
      of[i] = grow(fuel, x, y, z, i, rFuel, true);
      oa[i] = Math.max(0, grow(age, x, y, z, i, rDen, false));
    }
  }
  fields.den = od; fields.tmp = ot; fields.fuel = of; fields.age = oa;
}

// Measurement-only fast paths above 64³ (v0.75.0 item 2b). None is enabled by
// default: each one trades image fidelity for time and is compared against the
// full chain at the same grid and the 64³ reference.
function downsampleHalf(src, res) {
  const h = Math.max(1, res >> 1);
  const out = new Float32Array(h * h * h);
  const s = res / h;
  for (let z = 0; z < h; z++) for (let y = 0; y < h; y++) for (let x = 0; x < h; x++) {
    out[cellAt(x, y, z, h)] = sampleCell(src, res, (x + 0.5) * s - 0.5, (y + 0.5) * s - 0.5, (z + 0.5) * s - 0.5);
  }
  return { data: out, res: h };
}

function upsampleHalf(half, res) {
  const { data, res: h } = half;
  const s = h / res;
  const out = new Float32Array(res * res * res);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    out[cellAt(x, y, z, res)] = sampleCell(data, h, (x + 0.5) * s - 0.5, (y + 0.5) * s - 0.5, (z + 0.5) * s - 0.5);
  }
  return out;
}

// One 1D pass per axis with two taps at ±radius: six samples per cell instead
// of starBlur's 6 x passes samples.
function separableBlur(src, res, radius) {
  const n = res * res * res;
  const r = Math.max(1.0e-4, finite(radius, 1));
  const tmp = new Float32Array(n), out = new Float32Array(n);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = cellAt(x, y, z, res);
    tmp[i] = (sampleCell(src, res, x - r, y, z) + 2 * src[i] + sampleCell(src, res, x + r, y, z)) * 0.25;
  }
  const mid = new Float32Array(n);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = cellAt(x, y, z, res);
    mid[i] = (sampleCell(tmp, res, x, y - r, z) + 2 * tmp[i] + sampleCell(tmp, res, x, y + r, z)) * 0.25;
  }
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = cellAt(x, y, z, res);
    out[i] = (sampleCell(mid, res, x, y, z - r) + 2 * mid[i] + sampleCell(mid, res, x, y, z + r)) * 0.25;
  }
  return out;
}

function blurChannel(src, res, plan, fastPath, reference = false) {
  if (reference) return starBlurReference(src, res, plan.radius, plan.passes);
  if (fastPath === "half-density") return upsampleHalf(downsampleHalf(src, res), res);
  if (fastPath === "separable-blur") {
    let out = src;
    const passes = clamp(Math.trunc(finite(plan.passes, 2)), 1, 3);
    for (let i = 0; i < passes; i++) out = separableBlur(out, res, plan.radius);
    return out;
  }
  if (fastPath === "one-pass") return starBlur(src, res, plan.radius, 1);
  return starBlur(src, res, plan.radius, plan.passes);
}

// Applies one ordered chain to a payload copy. Pure: returns a new payload and
// never changes the arrays in `payload`. Returns `payload` unchanged when the
// chain is empty, the payload is unknown or the grid is above the CPU limit.
export function applyVolumeProcessingChain(payload, chain, opts = {}) {
  if (!payload || !Array.isArray(chain) || chain.length === 0) return payload;
  const maxCells = Math.max(1, Math.trunc(finite(opts.maxCells, VOLUME_CPU_MAX_CELLS)));
  const fields = payloadFields(payload, maxCells);
  if (!fields) return payload;
  const time = finite(opts.time, 0);
  const fastPath = String(opts.fastPath || "");
  const reference = opts.reference === true;
  // v0.72.0 item 3: a second live solver output is the Blend second operand.
  // It is read once, unchanged by this chain; when it is absent or has a
  // different grid the single-solver processed-volume operand is kept.
  let secondFields = null;
  if (opts.second) {
    const candidate = payloadFields(opts.second, maxCells);
    if (candidate && candidate.res === fields.res && candidate.cells === fields.cells) secondFields = candidate;
  }
  for (const plan of chain) {
    if (!plan || !plan.on) continue;
    const type = plan.type || plan.kind;
    switch (type) {
      case "blur":
        if (reference) {
          fields.den = starBlurReference(fields.den, fields.res, plan.radius, plan.passes);
          fields.tmp = starBlurReference(fields.tmp, fields.res, plan.radius, plan.passes);
          fields.age = starBlurReference(fields.age, fields.res, plan.radius, plan.passes).map((v) => Math.max(0, v));
        } else {
          fields.den = blurChannel(fields.den, fields.res, plan, fastPath);
          fields.tmp = fastPath === "half-density" ? starBlur(fields.tmp, fields.res, plan.radius, plan.passes) : blurChannel(fields.tmp, fields.res, plan, fastPath);
          const ageBlur = fastPath === "half-density" ? starBlur(fields.age, fields.res, plan.radius, plan.passes) : blurChannel(fields.age, fields.res, plan, fastPath);
          for (let i = 0; i < ageBlur.length; i++) ageBlur[i] = Math.max(0, ageBlur[i]);
          fields.age = ageBlur;
        }
        break;
      case "remap": {
        const out = new Float32Array(fields.den.length);
        for (let i = 0; i < out.length; i++) out[i] = Math.max(0, volumeRemapSample({
          low: plan.low, high: plan.high, curve: plan.curve, clamp: plan.clamp,
        }, fields.den[i]));
        fields.den = out;
        break;
      }
      case "transform":
        transformFields(fields, { ...plan, xform_on: plan.on, slice_on: false });
        break;
      case "volume_remap":
        if (reference) applyVolumeRemapReference(fields, plan, time);
        else applyVolumeRemap(fields, plan, time);
        break;
      case "volume_transform":
        transformFields(fields, plan);
        break;
      case "volume_blur":
        applyVolumeBlur(fields, plan);
        break;
      case "blend":
      case "volume_blend": {
        // With a second live solver the second operand is its output;
        // otherwise it is the processed volume at this point in the chain
        // (upstream nodes applied), not the unprocessed solver snapshot.
        const operand = secondFields
          ? { den: secondFields.den, tmp: secondFields.tmp, fuel: secondFields.fuel, age: secondFields.age }
          : { den: fields.den, tmp: fields.tmp, fuel: fields.fuel, age: fields.age };
        applyBlend(fields, plan, operand);
        break;
      }
      default:
        break;
    }
  }
  return repack(fields);
}

// Graph helper used by the page: null when no active chain is wired.
export function applyVolumeProcessingGraph(payload, graph, opts = {}) {
  const chain = volumeProcessingChain(graph);
  if (!chain.length) return payload;
  return applyVolumeProcessingChain(payload, chain, opts);
}
