// Pure node maths shared by the web node graph.
//
// The formulas are direct ports of crates/openember-graph/src/params/
// modulator.rs and osculator.rs so the browser gives the same values as the
// desktop app for the same node parameters. Evaluated kinds: Modulator:
// Constant (mod_constant), Oscillator (oscillator), Combine (mod_combine),
// Cycle (mod_cycle), ADSR (mod_adsr) and the generic Modulator with kind
// constant, oscillator, cycle, math, time_shift, combine or adsr, including
// the desktop Source remap and range clamp when a source target is set.

export const WAVE_SHAPES = ["sine", "triangle", "saw", "square", "noise", "constant"];
export const MATH_OPS = ["add", "subtract", "multiply", "divide", "min", "max", "power"];
export const BLEND_KINDS = ["mix", "add", "multiply", "max"];

function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }

// One stable pseudo random value in -1 to 1 for an integer cycle. This is
// the 64-bit SplitMix-style hash from modulator.rs, done with BigInt so the
// wrapping multiplications and shifts are identical to the Rust u64 maths.
export function deterministicNoise(cycle) {
  const MASK = (1n << 64n) - 1n;
  let hash = ((BigInt.asUintN(64, BigInt(Math.trunc(cycle))) * 0x9e3779b97f4a7c15n) & MASK) ^ 0xbf58476d1ce4e5b9n;
  hash ^= hash >> 30n;
  hash = (hash * 0xbf58476d1ce4e5b9n) & MASK;
  hash ^= hash >> 27n;
  hash = (hash * 0x94d049bb133111ebn) & MASK;
  hash ^= hash >> 31n;
  return Number(hash >> 40n) / 8388608 - 1;
}

// The wave `shape` at `t` cycles, in -1 to 1, as desktop `wave`.
export function wave(shape, t) {
  const f = t - Math.floor(t);
  switch (String(shape || "sine")) {
    case "triangle": return 4 * Math.abs(f - 0.5) - 1;
    case "saw": return 2 * f - 1;
    case "square": return f < 0.5 ? 1 : -1;
    case "noise": return deterministicNoise(Math.floor(t));
    case "constant": return 1;
    case "sine":
    default: return Math.sin(f * Math.PI * 2);
  }
}

// OscillatorParams::value: the number an Oscillator node gives at `seconds`.
// Parameter names match the desktop struct: shape, rate, amplitude, phase,
// offset.
export function oscillatorValue(params, seconds) {
  const p = params || {};
  const shape = WAVE_SHAPES.includes(p.shape) ? p.shape : "sine";
  const rate = Number.isFinite(Number(p.rate)) ? Number(p.rate) : 0.5;
  const amplitude = Number.isFinite(Number(p.amplitude)) ? Number(p.amplitude) : 1;
  const phase = Number.isFinite(Number(p.phase)) ? Number(p.phase) : 0;
  const offset = Number.isFinite(Number(p.offset)) ? Number(p.offset) : 0;
  return offset + wave(shape, seconds * rate + phase) * amplitude;
}

// ModulatorParams for Modulator: Constant without a source input: the raw
// value clamped to range_min..range_max after the desktop range ordering.
export function constantModulatorValue(params) {
  const p = params || {};
  const value = Number.isFinite(Number(p.value)) ? Number(p.value) : 1;
  const a = Number.isFinite(Number(p.range_min)) ? Number(p.range_min) : -100;
  const b = Number.isFinite(Number(p.range_max)) ? Number(p.range_max) : 100;
  return clamp(value, Math.min(a, b), Math.max(a, b));
}

// MathOp::apply, a copy of the desktop operation table.
export function mathOpApply(op, a, b) {
  const x = Number(a), y = Number(b);
  switch (String(op || "add")) {
    case "subtract": return x - y;
    case "multiply": return x * y;
    case "divide": return Math.abs(y) < 1e-6 ? x : x / y;
    case "min": return Math.min(x, y);
    case "max": return Math.max(x, y);
    case "power": {
      const exponent = clamp(y, -8, 8);
      const sign = x < 0 ? -1 : 1;
      return Math.abs(x) ** exponent * sign;
    }
    case "add":
    default: return x + y;
  }
}

// BlendKind for Modulator: Combine.
export function blendApply(blend, a, b, weight) {
  const x = Number(a), y = Number(b);
  const w = Number.isFinite(Number(weight)) ? Number(weight) : 0.5;
  switch (String(blend || "mix")) {
    case "add": return x + y * w;
    case "multiply": return x * y;
    case "max": return Math.max(x, y);
    case "mix":
    default: return x + (y - x) * clamp(w, 0, 1);
  }
}

// ModulatorParams::remap: input range, response curve, output range, clamp.
export function remapModulator(params, raw) {
  const p = params || {};
  const inMin = Number.isFinite(Number(p.input_min)) ? Number(p.input_min) : 0;
  const inMax = Number.isFinite(Number(p.input_max)) ? Number(p.input_max) : 1;
  const outMin = Number.isFinite(Number(p.output_min)) ? Number(p.output_min) : 0;
  const outMax = Number.isFinite(Number(p.output_max)) ? Number(p.output_max) : 1;
  const rangeMin = Number.isFinite(Number(p.range_min)) ? Number(p.range_min) : -100;
  const rangeMax = Number.isFinite(Number(p.range_max)) ? Number(p.range_max) : 100;
  const low = Math.min(inMin, inMax), high = Math.max(inMin, inMax);
  const span = high - low;
  let t = Math.abs(span) < 1e-6 ? 0 : clamp((raw - low) / span, 0, 1);
  const exponent = Number.isFinite(Number(p.response)) ? Math.max(0.01, Number(p.response)) : 1;
  t = t ** exponent;
  const out = outMin + (outMax - outMin) * t;
  return clamp(out, Math.min(rangeMin, rangeMax), Math.max(rangeMin, rangeMax));
}

// Resolve a graph from a graph object or a project.
export function graphOf(value) {
  if (!value) return null;
  if (Array.isArray(value.nodes)) return value;
  if (value.document && value.document.graph) return value.document.graph;
  if (value.graph && Array.isArray(value.graph.nodes)) return value.graph;
  return null;
}

// Modulator input ids for `id`, in desktop order: sorted, unique node ids.
export function modulatorInputIds(graph, id) {
  const g = graphOf(graph);
  if (!g) return [];
  const ids = [];
  for (const link of g.links || []) {
    if (Number(link.to?.node) !== Number(id)) continue;
    if ((link.to?.pin?.kind || "") !== "modulator") continue;
    if ((link.to?.pin?.direction || "input") !== "input") continue;
    const from = Number(link.from?.node);
    if (Number.isFinite(from) && !ids.includes(from)) ids.push(from);
  }
  ids.sort((a, b) => a - b);
  return ids;
}

function nodeById(graph, id) {
  const g = graphOf(graph);
  if (!g) return null;
  return (g.nodes || []).find((n) => Number(n.id) === Number(id)) || null;
}

function paramRead(node, path) {
  const parts = String(path || "").split(".");
  let cur = node;
  for (const part of parts) {
    if (cur === null || cur === undefined) return undefined;
    cur = Array.isArray(cur) ? cur[Number(part)] : cur[part];
  }
  return typeof cur === "number" && Number.isFinite(cur) ? cur : undefined;
}

// The modulator object for one node: web nodes store params flat, with the
// desktop parameter names. Returns null for kinds without linear modulator
// params.
function modulatorParams(node) {
  if (!node) return null;
  switch (node.type) {
    case "modulator":
    case "mod_constant":
    case "mod_cycle":
    case "mod_combine":
    case "mod_adsr":
      return node;
    default:
      return null;
  }
}

function nodeKind(node) {
  if (node.type === "mod_constant") return "constant";
  if (node.type === "mod_cycle") return "cycle";
  if (node.type === "mod_combine") return "combine";
  if (node.type === "mod_adsr") return "adsr";
  return String(node.kind || "oscillator");
}

function valueDepth(graph, nodeOrId, frame, fps, depth) {
  if (depth > 16) return 0;
  const node = typeof nodeOrId === "object" ? nodeOrId : nodeById(graph, nodeOrId);
  if (!node) return 0;
  const seconds = Number(frame) / Math.max(1.0e-3, Number(fps) || 60);
  if (node.type === "oscillator") return oscillatorValue(node, seconds);
  const params = modulatorParams(node);
  if (!params) return 0;
  const value = Number.isFinite(Number(params.value)) ? Number(params.value) : 1;
  const kind = nodeKind(node);
  const ids = modulatorInputIds(graph, node.id);
  const read = (slot) => {
    const child = ids[slot];
    return child === undefined ? value : valueDepth(graph, child, frame, fps, depth + 1);
  };
  switch (kind) {
    case "constant":
      return value;
    case "oscillator": {
      const shape = WAVE_SHAPES.includes(params.shape) ? params.shape : "sine";
      const rate = Number.isFinite(Number(params.rate)) ? Number(params.rate) : 0.5;
      const phase = Number.isFinite(Number(params.phase)) ? Number(params.phase) : 0;
      return wave(shape, seconds * rate + phase) * value;
    }
    case "cycle": {
      const mode = Number(Array.isArray(params.cycle_modes) ? params.cycle_modes[0] : 0);
      if (mode === 0) return 0;
      const frequency = Number(params.frequency) || 0;
      const period = Math.max(1, Number(params.period) || 60);
      const raw = frequency > 0 ? (seconds * frequency) - Math.floor(seconds * frequency) : (frame / period) - Math.floor(frame / period);
      const w = mode === 1 ? raw * 2 - 1 : 1 - raw * 2;
      return w * value;
    }
    case "math": {
      const result = mathOpApply(params.operation, read(0), read(1));
      return clamp(result, -10000, 10000);
    }
    case "time_shift": {
      const child = ids[0];
      const offset = Number.isFinite(Number(params.offset)) ? Number(params.offset) : 0;
      return child === undefined ? value : valueDepth(graph, child, frame - offset, fps, depth + 1);
    }
    case "combine":
      return blendApply(params.blend, read(0), read(1), params.weight);
    case "adsr": {
      const at = Math.max(0, Number(frame));
      const attack = Math.max(0, Number(params.attack) || 0);
      const decay = Math.max(0, Number(params.decay) || 0);
      const release = Math.max(0, Number(params.release) || 0);
      const sustain = clamp(Number.isFinite(Number(params.sustain)) ? Number(params.sustain) : 0.4, 0, 1);
      if (at < attack) return attack <= 0 ? 1 : at / attack;
      if (at < attack + decay) {
        const f = decay <= 0 ? 1 : (at - attack) / decay;
        return 1 + (sustain - 1) * f;
      }
      const held = Math.max(attack + decay, 1);
      if (at < held + release) return sustain;
      if (at < held + release * 2) {
        const f = (at - held - release) / Math.max(1.0e-3, release);
        return sustain * (1 - f);
      }
      return 0;
    }
    default:
      return null;
  }
}

// ModulatorParams::value for one web node, including the desktop source
// remap and final range clamp. Returns null when the kind has no evaluated
// maths in the browser.
export function modulatorValue(graph, nodeOrId, frame, fps) {
  const node = typeof nodeOrId === "object" ? nodeOrId : nodeById(graph, nodeOrId);
  if (!node) return null;
  const g = graphOf(graph);
  const params = modulatorParams(node);
  if (params && params.source && typeof params.source === "object" && node.type !== "oscillator") {
    const targetNode = nodeById(g, params.source.node);
    const raw = targetNode ? paramRead(targetNode, params.source.param) : undefined;
    return remapModulator(params, raw ?? 0);
  }
  const raw = valueDepth(g, node, frame, fps, 0);
  if (raw === null) return null;
  if (node.type === "oscillator") return raw;
  if (params) {
    const low = Number.isFinite(Number(params.range_min)) ? Number(params.range_min) : -100;
    const high = Number.isFinite(Number(params.range_max)) ? Number(params.range_max) : 100;
    return clamp(raw, Math.min(low, high), Math.max(low, high));
  }
  return raw;
}

// Value of an evaluated web node at `frame` with `fps` frames per second.
// `graph` is needed for math, combine and time shift because they read their
// wired modulator inputs. Returns null for kinds not evaluated in the browser.
export function modulatorNodeValue(node, frame, fps, graph = null) {
  if (!node) return null;
  const seconds = Number(frame) / Math.max(1.0e-3, Number(fps) || 60);
  if (node.type === "oscillator") return oscillatorValue(node, seconds);
  if (node.type === "mod_constant" || node.type === "mod_combine" || node.type === "mod_cycle" || node.type === "mod_adsr") {
    return modulatorValue(graph, node, frame, fps);
  }
  if (node.type === "modulator") {
    const kind = String(node.kind || "oscillator");
    if (kind === "constant" || kind === "oscillator" || kind === "cycle" || kind === "math" || kind === "time_shift" || kind === "combine" || kind === "adsr") {
      return modulatorValue(graph, node, frame, fps);
    }
  }
  return null;
}

// ---- v0.69.0 volume processing node maths -------------------------------
// Pure ports of crates/openember-graph/src/params/volume_ops.rs,
// volume_processing.rs and crates/openember-render/src/blend.rs, using the
// desktop serde field names from web/src/node-schemas.js.
const MOD_SOURCE_CODES = { none: 0, smoke: 1, temperature: 2, fuel: 3, flames: 4, velocity: 5, vorticity: 6, height: 7, post_processed_smoke: 8, pre_processed_smoke: 9, masking_shapes_sdf: 10, noise: 11, constant: 12 };
const MOD_TARGET_CODES = { smoke: 1, temperature: 2, fuel: 3, flames: 4, all: 5 };
const MOD_OPERATOR_CODES = { replace: 0, add_sub: 1, min: 2, max: 3, multiply: 4 };
const CURVE_INTERP_CODES = { linear: 0, smooth: 1, constant: 2 };
const CHANNEL_STYLE_CODES = { none: 0, box: 1, gaussian: 2 };
const POST_PROCESS_CODES = { none: 0, motion_blur: 1, sharpen: 2, dilate: 3 };
const SLICE_AXIS_CODES = { x: 0, y: 1, z: 2 };
const VOLUME_BLEND_MODES = ["mix", "add", "max", "multiply"];

function vector3Or(value, fallback) {
  const a = Array.isArray(value) ? value : [];
  return [finiteOr(a[0], fallback[0]), finiteOr(a[1], fallback[1]), finiteOr(a[2], fallback[2])];
}
function safeScale3(scale) {
  return scale.map((v) => (Math.abs(v) < 1.0e-3 ? (v < 0 ? -1.0e-3 : 1.0e-3) : v));
}
function codeOf(map, value, fallback) {
  const key = String(value ?? "").toLowerCase();
  return Object.prototype.hasOwnProperty.call(map, key) ? map[key] : fallback;
}
function arrayOr(value, len, fallback) {
  return Array.from({ length: len }, (_, i) => finiteOr(Array.isArray(value) ? value[i] : undefined, fallback[i] ?? 0));
}

// RemapParams::sample for the merged Remap node.
export function volumeRemapSample(node, density) {
  const p = node || {};
  const low = finiteOr(p.low, 0.02), high = finiteOr(p.high, 1.0);
  const curve = Math.max(0.05, finiteOr(p.curve, 1.0));
  const shouldClamp = p.clamp === undefined ? true : Boolean(p.clamp);
  const span = Math.max(1.0e-4, high - low);
  let value = (finiteOr(density, 0) - low) / span;
  if (shouldClamp) value = clamp(value, 0, 1);
  return Math.pow(Math.max(0, value), curve);
}

// volume_processing.rs curve_sample, including Smooth and Constant joins.
export function volumeCurveSample(points, interpolation, value) {
  const p = arrayOr(points, 4, [0, 1 / 3, 2 / 3, 1]);
  const x = clamp(finiteOr(value, 0), 0, 1);
  if (x >= 1) return p[3];
  const scale = x * 3;
  const index = Math.min(2, Math.floor(scale));
  const t = scale - index;
  const a = p[index], b = p[index + 1];
  switch (String(interpolation || "linear")) {
    case "smooth": { const s = t * t * (3 - 2 * t); return a + (b - a) * s; }
    case "constant": return a;
    case "linear":
    default: return a + (b - a) * t;
  }
}

// VolumeRemapParams::remap for the split Volume Processing: Remap node.
export function volumeRemapTransform(node, source, target, mask) {
  const p = node || {};
  const sourceRange = arrayOr(p.source_range, 2, [0, 1]);
  const targetRange = arrayOr(p.target_range, 2, [0, 1]);
  const maskingRange = arrayOr(p.masking_range, 2, [0, 1]);
  const curve = arrayOr(p.remapping_curve, 4, [0, 1 / 3, 2 / 3, 1]);
  const span = Math.max(1.0e-4, sourceRange[1] - sourceRange[0]);
  const normalized = clamp((finiteOr(source, 0) - sourceRange[0]) / span, 0, 1);
  const curved = volumeCurveSample(curve, p.interpolation || "linear", normalized);
  const value = targetRange[0] + (targetRange[1] - targetRange[0]) * curved;
  const t = finiteOr(target, 0);
  let changed;
  switch (String(p.operator || "multiply")) {
    case "replace": changed = value; break;
    case "add_sub": changed = t + value; break;
    case "min": changed = Math.min(t, value); break;
    case "max": changed = Math.max(t, value); break;
    case "multiply":
    default: changed = t * value; break;
  }
  const maskLow = maskingRange[0];
  const maskWidth = Math.max(1.0e-4, maskingRange[1] - maskLow);
  const maskGain = clamp((finiteOr(mask, 0) - maskLow) / maskWidth, 0, 1);
  const gain = String(p.masking_source || "none") === "none" ? 1 : maskGain;
  return t + (changed - t) * gain;
}

// VolumeTransformParams::slice_sample at box coordinate u.
export function volumeSliceSample(node, u) {
  const p = node || {};
  if (!p.slice_on) return 1;
  const width = Math.max(1.0e-4, finiteOr(p.slice_width, 0.1));
  const t = clamp((finiteOr(u, 0) - finiteOr(p.slice_offset, 0)) / width, 0, 1);
  return Math.pow(t, Math.max(0.05, finiteOr(p.slice_ramp, 1.0)));
}

// render blend.rs blended(): the same arithmetic the desktop blend shader and
// test use for one cell.
export function volumeBlendCell(mode, a, b, factor, addBound = 1) {
  const x = Number(a), y = Number(b), f = clamp(finiteOr(factor, 0.5), 0, 1);
  switch (String(mode || "mix")) {
    case "add": return Math.min(addBound, x + y * f);
    case "max": return x + (Math.max(x, y) - x) * f;
    case "multiply": return x + (x * y - x) * f;
    case "mix":
    default: return x + (y - x) * f;
  }
}

// blend_map.rs ready check: both Volume and Simulation inputs are wired.
function volumeBlendReady(graph, id) {
  const g = graphOf(graph);
  if (!g) return false;
  const wired = new Set();
  for (const link of g.links || []) {
    if (Number(link.to?.node) !== Number(id)) continue;
    if ((link.to?.pin?.direction || "input") !== "input") continue;
    const kind = String(link.to?.pin?.kind || "");
    if (kind === "volume" || kind === "simulation") wired.add(kind);
  }
  return wired.has("volume") && wired.has("simulation");
}

// Volume processing node value: the plan the desktop builds in volume_ops.rs
// and blend_map.rs, or null for other kinds.
export function volumeNodeValue(node, graph = null) {
  if (!node) return null;
  const p = node;
  switch (node.type) {
    case "blur": {
      const radius = Math.max(0, finiteOr(p.radius, 2.0));
      const rawPasses = finiteOr(p.passes, 2);
      const passes = clamp(Math.trunc(rawPasses), 1, 3);
      return { kind: "blur", on: radius > 0 && rawPasses > 0, radius, passes };
    }
    case "remap": {
      return { kind: "remap", on: true, low: finiteOr(p.low, 0.02), high: finiteOr(p.high, 1.0), curve: Math.max(0.05, finiteOr(p.curve, 1.0)), clamp: p.clamp === undefined ? true : Boolean(p.clamp) };
    }
    case "transform": {
      const position = vector3Or(p.position, [0, 0, 0]);
      const rotation = vector3Or(p.rotation, [0, 0, 0]);
      const scale = vector3Or(p.scale, [1, 1, 1]);
      const on = position.some((v) => v !== 0) || rotation.some((v) => v !== 0) || scale.some((v) => Math.abs(v - 1) > 1.0e-6);
      return { kind: "transform", on, position, rotation_rad: rotation.map((v) => v * Math.PI / 180), scale: safeScale3(scale) };
    }
    case "blend": {
      const onRaw = p.on === undefined ? true : Boolean(p.on);
      const mode = VOLUME_BLEND_MODES.includes(String(p.mode)) ? String(p.mode) : "mix";
      const factor = clamp(finiteOr(p.factor, 0.5), 0, 1);
      return { kind: "blend", on: onRaw && volumeBlendReady(graph, p.id), mode, factor, smoke: true, temperature: true, age: true };
    }
    case "volume_blur": {
      const onRaw = p.on === undefined ? true : Boolean(p.on);
      const postProcess = Object.prototype.hasOwnProperty.call(POST_PROCESS_CODES, String(p.post_process)) ? String(p.post_process) : "none";
      const intensity = Math.max(0, finiteOr(p.motion_blur_intensity, 0.5));
      const sharpen = arrayOr(p.sharpen, 5, [0, 0, 0, 0, 0]);
      const dilate = arrayOr(p.dilate, 5, [0, 0, 0, 0, 0]);
      const isOn = onRaw && (postProcess === "motion_blur" ? intensity > 0 : postProcess === "sharpen" ? sharpen.some((v) => Math.abs(v) > 1.0e-6) : postProcess === "dilate" ? dilate.some((v) => Math.abs(v) > 1.0e-6) : false);
      return { kind: "volume_blur", on: isOn, mode: isOn ? POST_PROCESS_CODES[postProcess] : 0, post_process: postProcess, motion_blur_intensity: intensity, styles: [codeOf(CHANNEL_STYLE_CODES, p.smoke_style, 1), codeOf(CHANNEL_STYLE_CODES, p.temperature_style, 1), codeOf(CHANNEL_STYLE_CODES, p.fuel_style, 1), codeOf(CHANNEL_STYLE_CODES, p.flames_style, 1)], sharpen, dilate, dilate_softness: Math.max(0, finiteOr(p.dilate_softness, 0)) };
    }
    case "volume_remap": {
      const onRaw = p.on === undefined ? true : Boolean(p.on);
      const active = Boolean(p.active);
      const sourceRange = arrayOr(p.source_range, 2, [0, 1]);
      const targetRange = arrayOr(p.target_range, 2, [0, 1]);
      const maskingRange = arrayOr(p.masking_range, 2, [0, 1]);
      return { kind: "volume_remap", on: onRaw && active, active, source: codeOf(MOD_SOURCE_CODES, p.source, 1), target: codeOf(MOD_TARGET_CODES, p.target, 1), operator: codeOf(MOD_OPERATOR_CODES, p.operator, 4), interpolation: codeOf(CURVE_INTERP_CODES, p.interpolation, 0), source_range: sourceRange, target_range: targetRange, curve: arrayOr(p.remapping_curve, 4, [0, 1 / 3, 2 / 3, 1]), masking: codeOf(MOD_SOURCE_CODES, p.masking_source, 0), masking_range: maskingRange, noise_seed: Math.trunc(finiteOr(p.noise_seed, 1)), noise_scale: finiteOr(p.noise_scale, 1.0), noise_position: vector3Or(p.noise_position, [0, 0, 0]), noise_speed: finiteOr(p.noise_speed, 0), noise_octaves: Math.trunc(finiteOr(p.noise_octaves, 3)), noise_lacunarity: finiteOr(p.noise_lacunarity, 2.0), noise_gain: finiteOr(p.noise_gain, 0.5), constant: finiteOr(p.constant_amplitude, 1.0) };
    }
    case "volume_transform": {
      const onRaw = p.on === undefined ? true : Boolean(p.on);
      const position = vector3Or(p.position, [0, 0, 0]);
      const rotation = vector3Or(p.rotation, [0, 0, 0]);
      const scale = vector3Or(p.scale, [1, 1, 1]);
      const sliceOn = Boolean(p.slice_on);
      const moves = position.some((v) => v !== 0) || rotation.some((v) => v !== 0) || scale.some((v) => Math.abs(v - 1) > 1.0e-6);
      const axis = Object.prototype.hasOwnProperty.call(SLICE_AXIS_CODES, String(p.slice_axis)) ? String(p.slice_axis) : "x";
      return { kind: "volume_transform", on: onRaw && (moves || sliceOn), xform_on: onRaw && moves, slice_on: onRaw && sliceOn, position, rotation_rad: rotation.map((v) => v * Math.PI / 180), scale: safeScale3(scale), slice_offset: finiteOr(p.slice_offset, 0), slice_width: finiteOr(p.slice_width, 0.1), slice_ramp: finiteOr(p.slice_ramp, 1.0), slice_axis: SLICE_AXIS_CODES[axis] };
    }
    case "volume_blend": {
      const onRaw = p.on === undefined ? true : Boolean(p.on);
      const smoke = p.blend_smoke === undefined ? true : Boolean(p.blend_smoke);
      const temperature = p.blend_temperature === undefined ? true : Boolean(p.blend_temperature);
      const age = p.blend_age === undefined ? true : Boolean(p.blend_age);
      const mode = VOLUME_BLEND_MODES.includes(String(p.mode)) ? String(p.mode) : "mix";
      const factor = clamp(finiteOr(p.factor, 0.5), 0, 1);
      const isOn = onRaw && (smoke || temperature || age);
      return { kind: "volume_blend", on: isOn && volumeBlendReady(graph, p.id), mode, factor, smoke, temperature, age };
    }
    default:
      return null;
  }
}

export function isVolumeNode(type) {
  return type === "blur" || type === "remap" || type === "transform" || type === "blend" || type === "volume_blur" || type === "volume_remap" || type === "volume_transform" || type === "volume_blend";
}

// True for node kinds whose value the browser evaluates.
export function isEvaluatedNode(node) {
  if (!node) return false;
  if (node.type === "oscillator" || node.type === "mod_constant" || node.type === "mod_combine" || node.type === "mod_cycle" || node.type === "mod_adsr") return true;
  if (node.type === "modulator") {
    const kind = String(node.kind || "oscillator");
    return kind === "constant" || kind === "oscillator" || kind === "cycle" || kind === "math" || kind === "time_shift" || kind === "combine" || kind === "adsr";
  }
  if (node.type === "import" || node.type === "mesh_import" || node.type === "vdb_import") return true;
  if (isVolumeNode(node.type)) return true;
  return false;
}

// ---- v0.66.0 import node playback ---------------------------------------
// Import node file contents stay desktop-only in the browser (the browser
// does not read local OBJ, VDB, camera or MIDI files), but mesh and VDB
// playback are pure functions of saved parameters. These port
// MeshFlowParams::frame_at / frame_path and VdbImportParams::frame_at /
// frame_path / path_at from crates/openember-graph/src/params/import.rs.

function finiteOr(value, fallback) {
  const n = Number(value);
  return Number.isFinite(n) ? n : fallback;
}

function uintOf(value, fallback = 0) {
  const n = finiteOr(value, fallback);
  return Math.max(0, Math.min(4294967295, Math.trunc(n)));
}

function playbackMode(value) {
  const mode = String(value || "loop");
  return mode === "once" || mode === "ping_pong" ? mode : "loop";
}

function pickPlayback(raw, count, mode) {
  if (mode === "once") return Math.min(raw, count - 1);
  if (mode === "ping_pong") {
    const period = (count - 1) * 2;
    const phase = raw % period;
    return phase < count ? phase : period - phase;
  }
  return raw % count;
}

// MeshFlowParams::frame_at at scene `time` seconds.
export function meshImportFrameAt(params, time) {
  const p = params || {};
  const frames = uintOf(p.animation_frames, 0);
  if (frames <= 1 || p.playback_enabled === false) return 0;
  const fps = finiteOr(p.animation_fps, 24) > 0 ? finiteOr(p.animation_fps, 24) : 24;
  const rate = finiteOr(p.playback_rate, 1);
  const offset = finiteOr(p.playback_offset, 0);
  const t = finiteOr(time, 0);
  const seconds = Math.max(0, t - offset);
  const step = Math.floor(seconds * fps * Math.abs(rate));
  const raw = step < 0 ? 0 : Math.min(4294967295, step);
  return pickPlayback(raw, frames, playbackMode(p.playback_mode));
}

// MeshFlowParams::frame_path for one sequence index.
export function meshImportFramePath(params, index) {
  const p = params || {};
  const base = p.path === undefined || p.path === null ? "" : String(p.path);
  const frames = uintOf(p.animation_frames, 0);
  if (frames <= 1 || !base.trim()) return base;
  const number = Math.min(4294967295, uintOf(p.first_frame, 0) + uintOf(index, 0));
  const width = Math.max(1, Math.min(8, uintOf(p.frame_padding, 4)));
  const padded = String(number).padStart(width, "0");
  if (base.includes("{frame}")) return base.split("{frame}").join(padded);
  const slash = base.lastIndexOf("/");
  const folder = slash >= 0 ? base.slice(0, slash + 1) : "";
  const name = slash >= 0 ? base.slice(slash + 1) : base;
  const dot = name.lastIndexOf(".");
  if (dot >= 0) return `${folder}${name.slice(0, dot)}_${padded}${name.slice(dot)}`;
  return `${folder}${name}_${padded}`;
}

// VdbImportParams::sequence_count.
export function vdbImportSequenceCount(params) {
  const p = params || {};
  const first = uintOf(p.first_frame, 0);
  const last = uintOf(p.last_frame, 0);
  return p.sequence ? Math.max(last, first) - first + 1 : 1;
}

// VdbImportParams::frame_at for a timeline frame.
export function vdbImportFrameAt(params, timelineFrame) {
  const p = params || {};
  const first = uintOf(p.first_frame, 0);
  const count = vdbImportSequenceCount(p);
  if (!p.sequence || count <= 1) return first;
  const timeline = uintOf(timelineFrame, 0);
  const raw = Math.max(0, timeline - first);
  const phase = pickPlayback(raw, count, playbackMode(p.playback));
  return Math.min(4294967295, first + phase);
}

// VdbImportParams::frame_path for one absolute file number.
export function vdbImportFramePath(params, frame) {
  const p = params || {};
  const base = p.path === undefined || p.path === null ? "" : String(p.path);
  if (!p.sequence) return base;
  const number = uintOf(frame, 0);
  const width = Math.max(1, Math.min(8, uintOf(p.frame_padding, 4)));
  const padded = String(number).padStart(width, "0");
  if (base.includes("{frame}")) return base.split("{frame}").join(padded);
  const slash = Math.max(base.lastIndexOf("/"), base.lastIndexOf("\\"));
  const folder = slash >= 0 ? base.slice(0, slash + 1) : "";
  const name = slash >= 0 ? base.slice(slash + 1) : base;
  const dot = name.lastIndexOf(".");
  const stem = dot >= 0 ? name.slice(0, dot) : name;
  const extension = dot >= 0 ? name.slice(dot) : "";
  const digits = (stem.match(/[0-9]*$/) || [""])[0].length;
  if (digits > 0) {
    return `${folder}${stem.slice(0, stem.length - digits)}${padded}${extension}`;
  }
  return `${folder}${stem}_${padded}${extension}`;
}

// VdbImportParams::path_at: frame number and path for a timeline frame.
export function vdbImportPathAt(params, timelineFrame) {
  const p = params || {};
  const first = uintOf(p.first_frame, 0);
  const base = p.path === undefined || p.path === null ? "" : String(p.path);
  if (!p.sequence) return { frame: first, path: base };
  const frame = vdbImportFrameAt(p, timelineFrame);
  return { frame, path: vdbImportFramePath(p, frame) };
}

function meshState(node, frame, fps) {
  const p = node || {};
  const base = p.mesh && typeof p.mesh === "object" && p.mesh.path !== undefined ? String(p.mesh.path) : "";
  const frames = uintOf(p.animation_frames, 0);
  const animated = frames > 1;
  const seconds = Number(frame) / Math.max(1.0e-3, Number(fps) || 60);
  const index = meshImportFrameAt({ ...p, path: base }, seconds);
  const path = meshImportFramePath({ ...p, path: base }, index);
  const active = p.use_mesh === undefined ? base.trim() !== "" : Boolean(p.use_mesh) && base.trim() !== "";
  return { kind: "mesh", frame: index, path, animated, active, time: seconds };
}

function vdbState(params, timeline, activeOverride) {
  const p = params || {};
  const count = vdbImportSequenceCount(p);
  const at = vdbImportPathAt(p, timeline);
  const active = activeOverride === undefined ? String(p.path || "").trim() !== "" : activeOverride && String(p.path || "").trim() !== "";
  return { kind: "vdb", frame: at.frame, path: at.path, sequence: Boolean(p.sequence), sequence_count: count, active };
}

// Evaluated import state at `frame` with `fps`. Mesh Import and VDB Import
// return their selected file number and path; Import returns both the mesh
// and volume halves. File contents are not read in the browser.
export function importNodeValue(node, frame, fps = 60) {
  if (!node) return null;
  const timeline = Math.max(0, Math.trunc(finiteOr(frame, 0)));
  if (node.type === "mesh_import") return meshState(node, frame, fps);
  if (node.type === "vdb_import") return vdbState(node, timeline);
  if (node.type !== "import") return null;
  const volume = node.volume && typeof node.volume === "object" ? node.volume : {};
  return {
    kind: "import",
    mesh: meshState(node, frame, fps),
    volume: vdbState(volume, timeline, node.use_volume === true),
  };
}

// ---- v0.69.0 camera and MIDI file loading -------------------------------
// Camera and MIDI files are read in the page from the user's chosen file.
// These mirror the desktop readers: read_camera in
// crates/openember-app/src/import_files.rs and MidiFile in
// crates/openember-graph/src/midi.rs. Loaded data is runtime state, not saved.

const CAMERA_BASE_EYE = [0.85, 0.55, 1.05];
const CAMERA_ZOOM_MIN = 0.35;
const CAMERA_ZOOM_MAX = 2.8;
const CAMERA_PITCH_LIMIT = 1.2;

function unitVec3(v) {
  const length = Math.hypot(v[0], v[1], v[2]);
  return length > 0 ? [v[0] / length, v[1] / length, v[2] / length] : [0, 0, 0];
}

// Rust openember_graph::camera::aim: yaw and pitch that aim the orbit eye
// along `direction`.
export function cameraAim(direction) {
  const base = unitVec3(CAMERA_BASE_EYE);
  const d = unitVec3(direction);
  const flat = Math.hypot(base[1], base[2]);
  const phi = Math.atan2(base[2], base[1]);
  const pitch = Math.acos(Math.max(-1, Math.min(1, d[1] / flat))) - phi;
  const sp = Math.sin(pitch), cp = Math.cos(pitch);
  const z = base[1] * sp + base[2] * cp;
  const yaw = Math.atan2(z, base[0]) - Math.atan2(d[2], d[0]);
  const wrap = (a) => { let w = a % (Math.PI * 2); if (w > Math.PI) w -= Math.PI * 2; if (w < -Math.PI) w += Math.PI * 2; return w; };
  return [wrap(yaw), Math.max(-CAMERA_PITCH_LIMIT, Math.min(CAMERA_PITCH_LIMIT, pitch))];
}

// Rust openember_graph::camera::orbit_direction, used by the fixed-input
// check to prove the aim round trip.
export function cameraOrbitDirection(yaw, pitch) {
  const base = unitVec3(CAMERA_BASE_EYE);
  const sp = Math.sin(pitch), cp = Math.cos(pitch);
  const sy = Math.sin(yaw), cy = Math.cos(yaw);
  const x = base[0];
  const y = base[1] * cp - base[2] * sp;
  const z = base[1] * sp + base[2] * cp;
  return [x * cy + z * sy, y, -x * sy + z * cy];
}

// The camera placement a loaded shot gives, or null when the direction is too
// short (the desktop apply_camera returns without changing the camera).
export function cameraShotPose(shot) {
  if (!shot) return null;
  const direction = [
    shot.target[0] - shot.position[0],
    shot.target[1] - shot.position[1],
    shot.target[2] - shot.position[2],
  ];
  const length = Math.hypot(direction[0], direction[1], direction[2]);
  if (!(length >= 1.0e-5)) return null;
  const [yaw, pitch] = cameraAim(direction);
  const base = Math.hypot(...CAMERA_BASE_EYE);
  return {
    yaw,
    pitch,
    zoom: Math.max(CAMERA_ZOOM_MIN, Math.min(CAMERA_ZOOM_MAX, length / base)),
    field_of_view: shot.field_of_view,
  };
}

// Desktop read_camera: position/target arrays of three numbers and a finite
// field of view strictly between 1 and 170 degrees. `fov`, `field_of_view`
// and `fov_degrees` are accepted (serde aliases on the desktop).
export function parseCameraFile(text, name = "camera.json") {
  let file;
  try {
    file = JSON.parse(String(text));
  } catch (err) {
    throw new Error(`camera ${name} is not valid JSON: ${err.message}`);
  }
  const bad = (reason) => new Error(`camera ${name} is not valid JSON: ${reason}`);
  if (!file || typeof file !== "object" || Array.isArray(file)) throw bad("expected a JSON object");
  const vec = (value, label) => {
    if (!Array.isArray(value) || value.length !== 3) throw bad(`${label} must be an array of 3 numbers`);
    return value.map((raw) => {
      if (typeof raw !== "number" || !Number.isFinite(raw)) throw bad(`${label} must be an array of 3 numbers`);
      if (!Number.isFinite(Math.fround(raw))) throw bad("number out of range");
      return raw;
    });
  };
  const position = vec(file.position, "position");
  const target = vec(file.target, "target");
  const key = ["fov", "field_of_view", "fov_degrees"].find((k) => Object.prototype.hasOwnProperty.call(file, k));
  if (!key) throw bad("missing field `fov`");
  if (typeof file[key] !== "number" || !Number.isFinite(file[key])) throw bad("fov must be a number");
  if (!Number.isFinite(Math.fround(file[key]))) throw bad("number out of range");
  const field_of_view = Number(file[key]);
  if (!(field_of_view > 1.0 && field_of_view < 170.0)) {
    throw new Error(`camera ${name} needs a field of view between 1 and 170 degrees, found ${field_of_view}`);
  }
  return { position, target, field_of_view };
}

function midiBe16(bytes, at) { return (bytes[at] << 8) | bytes[at + 1]; }
function midiBe32(bytes, at) { return ((bytes[at] << 24) | (bytes[at + 1] << 16) | (bytes[at + 2] << 8) | bytes[at + 3]) >>> 0; }
function midiVlq(bytes, cursor) {
  let value = 0;
  for (let i = 0; i < 4; i++) {
    if (cursor.at >= bytes.length) return null;
    const byte = bytes[cursor.at++];
    value = (value << 7) | (byte & 0x7f);
    if ((byte & 0x80) === 0) return value >>> 0;
  }
  return value >>> 0;
}
function midiTicksToSeconds(ticks, ticksPerBeat, tempo) {
  const bpm = tempo > 0 ? tempo : 120.0;
  return (ticks / ticksPerBeat) * (60.0 / bpm);
}
function midiReadTrack(bytes, ticksPerBeat, out) {
  let at = 0;
  let tick = 0;
  let status = 0;
  const held = [];
  const cursor = { at: 0 };
  while (at < bytes.length) {
    cursor.at = at;
    const delta = midiVlq(bytes, cursor);
    if (delta === null) break;
    at = cursor.at;
    tick += delta;
    if (at >= bytes.length) break;
    const byte = bytes[at];
    if (byte & 0x80) {
      status = byte;
      at += 1;
    }
    if (status >= 0xf0) {
      if (status === 0xff) {
        if (at >= bytes.length) break;
        const kind = bytes[at];
        at += 1;
        cursor.at = at;
        const length = midiVlq(bytes, cursor);
        if (length === null) break;
        at = cursor.at;
        const stop = Math.min(at + length, bytes.length);
        const data = bytes.subarray(at, stop);
        if (kind === 0x51 && data.length >= 3 && out.tempo <= 0) {
          const micros = (data[0] << 16) | (data[1] << 8) | data[2];
          if (micros > 0) out.tempo = 60000000.0 / micros;
        } else if (kind === 0x03) {
          try {
            const name = new TextDecoder("utf-8", { fatal: true }).decode(data).trim();
            if (name) out.tracks.push(name);
          } catch (err) { /* invalid UTF-8 track name is skipped, as on desktop */ }
        } else if (kind === 0x2f) {
          return;
        }
        at = stop;
      } else {
        cursor.at = at;
        const length = midiVlq(bytes, cursor);
        if (length === null) break;
        at = Math.min(cursor.at + length, bytes.length);
      }
      continue;
    }
    const kind = status & 0xf0;
    const channel = status & 0x0f;
    const dataLen = kind === 0xc0 || kind === 0xd0 ? 1 : 2;
    if (at + dataLen > bytes.length) break;
    const first = bytes[at];
    const second = dataLen > 1 ? bytes[at + 1] : 0;
    at += dataLen;
    if (kind === 0x90 && second > 0) {
      held.push([channel, first, tick, second / 127.0]);
    } else if (kind === 0x80 || kind === 0x90) {
      const index = held.findIndex(([heldChannel, pitch]) => heldChannel === channel && pitch === first);
      if (index >= 0) {
        const [heldChannel, pitch, start, velocity] = held.splice(index, 1)[0];
        const length = midiTicksToSeconds(tick, ticksPerBeat, out.tempo) - midiTicksToSeconds(start, ticksPerBeat, out.tempo);
        out.notes.push({
          time: midiTicksToSeconds(start, ticksPerBeat, out.tempo),
          length: Math.max(0.05, length),
          channel: heldChannel,
          note: pitch,
          velocity,
        });
      }
    }
  }
  for (const [channel, pitch, start, velocity] of held) {
    out.notes.push({
      time: midiTicksToSeconds(start, ticksPerBeat, out.tempo),
      length: 0.12,
      channel,
      note: pitch,
      velocity,
    });
  }
}

// Desktop MidiFile::load/parse/parse_json: `.json` names are a note list,
// anything else is a Standard MIDI File. The error names the file and reason.
export function parseMidiFile(bytes, name = "notes.mid") {
  const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const fail = (reason) => new Error(`MIDI ${name}: ${reason}`);
  if (String(name).toLowerCase().endsWith(".json")) {
    let raw;
    try {
      raw = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(data));
    } catch (err) {
      throw new Error(`note list ${name} is not valid JSON: ${err.message}`);
    }
    const bad = (reason) => new Error(`note list ${name} is not valid JSON: ${reason}`);
    if (!Array.isArray(raw)) throw bad("expected a list of notes");
    const notes = raw.map((note, index) => {
      if (!note || typeof note !== "object" || Array.isArray(note)) throw bad(`note ${index} must be an object`);
      if (typeof note.time !== "number" || !Number.isFinite(note.time)) throw bad(`note ${index} time must be a number`);
      const length = note.length === undefined ? 0.12 : note.length;
      if (typeof length !== "number" || !Number.isFinite(length)) throw bad(`note ${index} length must be a number`);
      if (!Number.isInteger(note.channel) || note.channel < 0 || note.channel > 255) throw bad(`note ${index} channel must be an integer 0..255`);
      if (!Number.isInteger(note.note) || note.note < 0 || note.note > 255) throw bad(`note ${index} note must be an integer 0..255`);
      if (typeof note.velocity !== "number" || !Number.isFinite(note.velocity)) throw bad(`note ${index} velocity must be a number`);
      return { time: note.time, length, channel: note.channel, note: note.note, velocity: note.velocity };
    });
    for (const note of notes) {
      if (!Number.isFinite(note.time) || note.time < 0) {
        throw new Error(`note list ${name} has a note before zero seconds`);
      }
    }
    return { tempo: 120.0, tracks: [], notes };
  }
  if (data.length < 14 || data[0] !== 0x4d || data[1] !== 0x54 || data[2] !== 0x68 || data[3] !== 0x64) {
    throw fail("not a Standard MIDI File (no MThd header)");
  }
  const headerLen = midiBe32(data, 4);
  if (data.length < 8 + headerLen) throw fail("the header is cut short");
  const trackCount = midiBe16(data, 10);
  const division = midiBe16(data, 12);
  if (division & 0x8000) throw fail("SMPTE timing is not read");
  const ticksPerBeat = Math.max(division, 1);
  const out = { tempo: 0.0, tracks: [], notes: [] };
  let at = 8 + headerLen;
  let tracksRead = 0;
  while (at + 8 <= data.length && tracksRead < trackCount) {
    const id = String.fromCharCode(data[at], data[at + 1], data[at + 2], data[at + 3]);
    if (id !== "MTrk") {
      const length = midiBe32(data, at + 4);
      at += 8 + length;
      continue;
    }
    const length = midiBe32(data, at + 4);
    const start = at + 8;
    const end = Math.min(start + length, data.length);
    if (end <= start) throw fail("a track is cut short");
    midiReadTrack(data.subarray(start, end), ticksPerBeat, out);
    tracksRead += 1;
    at = start + length;
  }
  if (!(out.tempo > 0)) out.tempo = 120.0;
  out.notes.sort((left, right) => left.time - right.time || 0);
  return out;
}

// Runtime bytes kept for a parsed MIDI note list, same method as desktop:
// one Note per note (16 bytes: f32 time, f32 length, u8 channel, u8 note,
// 2 pad, f32 velocity) plus the UTF-8 track name bytes.
export function midiRuntimeBytes(loaded) {
  const notes = Array.isArray(loaded?.notes) ? loaded.notes : [];
  const tracks = Array.isArray(loaded?.tracks) ? loaded.tracks : [];
  const names = tracks.reduce((n, name) => n + new TextEncoder().encode(String(name)).length, 0);
  return notes.length * 16 + names;
}

// Desktop MidiFile::velocity_at_frame: strongest sounding note on a channel at
// frame, 0 between notes.
export function midiVelocityAt(loaded, channel, frame, fps = 60) {
  if (!loaded || !Array.isArray(loaded.notes)) return 0;
  const rate = Math.max(1, Number(fps) || 60);
  const seconds = Math.max(0, Number(frame) || 0) / rate;
  return loaded.notes
    .filter((note) => note.channel === channel)
    .filter((note) => seconds + 1.0e-4 >= note.time && seconds < note.time + note.length)
    .reduce((best, note) => Math.max(best, note.velocity), 0);
}

// Desktop MidiImportParams::value_at: offset + velocity * gain for a route.
export function midiRouteValue(loaded, route, frame, fps = 60) {
  if (!route) return 0;
  return (Number(route.offset) || 0) + midiVelocityAt(loaded, Number(route.channel) || 0, frame, fps) * (Number(route.gain) || 0);
}

// Rust integer fields (u32/u64/usize). `write_param` sends every value as a
// JSON float (f64), so serde rejects any write to one of these fields; the
// runtime keeps the stored integer. Keep the web probe/display helper in step
// with that rule.
const INTEGER_TARGET_PATHS = {
  simulation: new Set([
    "pressure_iterations", "substeps", "grid_resolution", "turbulence_seed",
    "burner_holes", "subgrid_octaves", "max_substeps", "turbulence_octaves",
    "grids.density", "grids.velocity", "grids.temperature", "grids.fuel",
    "grids.custom_a", "grids.custom_b",
  ]),
  force: new Set(["octaves", "seed", "vorticles"]),
  collider: new Set(["side"]),
  cylinder_collider: new Set(["side"]),
  shape: new Set([]),
  shape_noise: new Set(["seed"]),
  burst: new Set(["count", "seed"]),
  particle_emitter: new Set([
    "count", "seed", "burst_size", "entanglement_count", "clumped_count",
    "particle.count", "particle.seed", "particle.burst_size",
    "particle.entanglement_count", "particle.clumped_count",
  ]),
  modulator: new Set(["cycle_modes.0", "cycle_modes.1", "cycle_modes.2"]),
  volume_remap: new Set(["noise_seed", "noise_octaves"]),
  camera_look_at: new Set(["coordinate_space"]),
  render: new Set([
    "render_resolution", "render_samples", "shadow_steps", "self_shadow_steps",
    "swizzle", "style", "alpha_blend", "emissive_alpha", "invert_alpha",
    "shapes_rendering", "invert_shapes_alpha", "volume_occlude_particles",
    "particles_occlude_volume", "render_volume", "render_particles",
    "render_fuel", "motion_samples", "ao_active", "render_flames",
    "flames_remap_clamp", "flames_coloring", "flames_translucent",
    "render_smoke", "smoke_remap_temperature", "smoke_coloring", "supersample",
  ]),
  volume_shade: new Set([
    "steps", "ao_active", "render_flames", "flames_remap_clamp",
    "flames_coloring", "flames_translucent", "render_smoke",
    "smoke_remap_temperature", "smoke_coloring", "render_fuel", "render_volume",
    "render_particles", "alpha_blend", "emissive_alpha", "invert_alpha",
    "shapes_rendering", "invert_shapes_alpha", "volume_occlude_particles",
    "particles_occlude_volume",
  ]),
  export_particles: new Set([
    "spawn_range.0", "spawn_range.1", "frame_step", "frame_range.0", "frame_range.1",
  ]),
  blur: new Set(["passes"]),
  volume_blur: new Set(["passes"]),
  import: new Set(["first_frame", "last_frame", "frame_padding", "animation_frames", "frames_loaded", "current_frame"]),
  mesh_import: new Set(["first_frame", "last_frame", "frame_padding", "animation_frames", "frames_loaded", "current_frame", "triangles"]),
  vdb_import: new Set(["first_frame", "last_frame", "frame_padding", "animation_frames", "frames_loaded", "loaded_frame"]),
  camera_import: new Set(["first_frame", "last_frame", "frame_padding", "animation_frames", "frames_loaded", "current_frame"]),
  midi_import: new Set(["first_frame", "last_frame", "frame_padding", "animation_frames", "frames_loaded", "current_frame"]),
  directional_light: new Set(["direction_mode"]),
  skybox: new Set(["coordinate_space"]),
  ground: new Set(["coordinate_space"]),
  camera: new Set(["coordinate_space"]),
  point_light: new Set(["direction_mode"]),
  spot_light: new Set(["direction_mode"]),
};
const DOMAIN_INTEGER_PATH = /^domains\.\d+\.(resolution|substeps|seed|pressure_iterations|subgrid_octaves)$/;
// ShapeParams stores integer fields directly, under `shape.` / `particle.shape.`
// and recursively inside `clip.` and `blend.other.` optional shapes.
const SHAPE_INTEGER_PATH = /^(?:(?:particle\.)?shape\.)?(?:(?:clip|blend\.other)\.)*(?:ring_noise_octaves|ring_noise_seed|mesh\.samples|mesh\.seed|noise\.seed)$/;

export function isIntegerTarget(type, path) {
  const name = String(path || "");
  if (DOMAIN_INTEGER_PATH.test(name)) return true;
  if (SHAPE_INTEGER_PATH.test(name)) return true;
  const paths = INTEGER_TARGET_PATHS[type];
  return Boolean(paths && paths.has(name));
}

// Write `value` at a dotted numeric path on a web node, matching desktop
// write_target: only an existing finite numeric slot is written, and writes
// onto integer fields are refused like Rust's failed deserialization.
function paramWrite(node, path, value) {
  if (!node || !Number.isFinite(value)) return false;
  if (isIntegerTarget(node.type, path)) return false;
  const parts = String(path || "").split(".");
  let cur = node;
  for (let i = 0; i < parts.length - 1; i++) {
    const part = parts[i];
    cur = Array.isArray(cur) ? cur[Number(part)] : cur?.[part];
    if (cur === null || cur === undefined) return false;
  }
  const last = parts[parts.length - 1];
  const old = Array.isArray(cur) ? cur[Number(last)] : cur?.[last];
  if (typeof old !== "number" || !Number.isFinite(old)) return false;
  if (Array.isArray(cur)) cur[Number(last)] = value;
  else cur[last] = value;
  return true;
}

// The desktop `generic_writes` list: oscillator `target` and modulator
// `target_param` writes onto another node's numeric parameter, in node order.
// Both use desktop parameter paths such as `strength` or `gravity.1`.
export function genericWrites(graph, frame, fps) {
  const g = graphOf(graph);
  if (!g) return [];
  const out = [];
  const seconds = Number(frame) / Math.max(1.0e-3, Number(fps) || 60);
  for (const node of g.nodes || []) {
    if (node.type === "oscillator") {
      const target = node.target;
      if (target && typeof target === "object" && Number(target.node) !== Number(node.id)) {
        const other = nodeById(g, target.node);
        if (other && paramRead(other, target.param) !== undefined) {
          out.push({ node: Number(target.node), param: String(target.param), value: oscillatorValue(node, seconds) });
        }
      }
      continue;
    }
    const params = modulatorParams(node);
    if (!params) continue;
    const target = params.target_param;
    if (!target || typeof target !== "object" || Number(target.node) === Number(node.id)) continue;
    const other = nodeById(g, target.node);
    if (!other || paramRead(other, target.param) === undefined) continue;
    const value = modulatorValue(g, node, frame, fps);
    if (value === null) continue;
    out.push({ node: Number(target.node), param: String(target.param), value });
  }
  return out;
}

// Applies the generic writes onto the graph (desktop `apply_generic`). Each
// write is absolute, so calling it again on the same frame gives the same
// value. Returns the number of parameters written.
export function applyGenericWrites(graph, frame, fps) {
  const g = graphOf(graph);
  if (!g) return 0;
  let count = 0;
  for (const write of genericWrites(g, frame, fps)) {
    const other = nodeById(g, write.node);
    if (other && paramWrite(other, write.param, write.value)) count++;
  }
  return count;
}

// ---------- colour graph kinds (desktop params/colour.rs and colour_map.rs) ----------
export const RAMP_CHANNELS = ["age", "density", "temperature", "speed"];

function colour3(value, fallback = [0, 0, 0]) {
  if (!Array.isArray(value) || value.length < 3) return fallback.slice();
  return [Number(value[0]) || 0, Number(value[1]) || 0, Number(value[2]) || 0];
}

// Desktop ColourRampParams default stops (serde default when `stops` is absent).
export const DEFAULT_COLOUR_RAMP_STOPS = [
  { at: 0, color: [0.02, 0.02, 0.03] },
  { at: 1, color: [0.98, 0.95, 0.90] },
];

// ColourRampParams::ordered: clamp stop positions to 0..1 and sort by position.
// A missing `stops` field uses the desktop default; explicit `stops: []` stays empty.
export function colourRampOrdered(params) {
  const p = params || {};
  const rawStops = p.stops === undefined ? DEFAULT_COLOUR_RAMP_STOPS : (Array.isArray(p.stops) ? p.stops : []);
  const stops = rawStops.map((stop) => ({
    at: clamp(Number(stop?.at) || 0, 0, 1),
    color: colour3(stop?.color),
  }));
  stops.sort((a, b) => a.at - b.at);
  return stops;
}

// ColourRampParams::sample: colour at `t`, held flat outside the first and last stop.
export function colourRampSample(params, t) {
  const stops = colourRampOrdered(params);
  if (!stops.length) return [0, 0, 0];
  const first = stops[0];
  const last = stops[stops.length - 1];
  if (t <= first.at || stops.length === 1) return first.color.slice();
  if (t >= last.at) return last.color.slice();
  for (let i = 0; i < stops.length - 1; i++) {
    const low = stops[i], high = stops[i + 1];
    if (t >= low.at && t <= high.at) {
      const span = high.at - low.at;
      const frac = span > 0 ? (t - low.at) / span : 0;
      return [0, 1, 2].map((c) => low.color[c] + (high.color[c] - low.color[c]) * frac);
    }
  }
  return last.color.slice();
}

// ColourRampParams::packed: four control points [position, r, g, b] at 0, 1/3, 2/3, 1.
export function colourRampPacked(params) {
  return [0, 1, 2, 3].map((i) => {
    const at = i / 3;
    const color = colourRampSample(params, at);
    return [at, color[0], color[1], color[2]];
  });
}

// ColourRampParams::source_code: temperature 0, density 1, age 2 (smoke age 4), speed 3.
export function colourRampSourceCode(params) {
  const p = params || {};
  const channel = RAMP_CHANNELS.includes(p.channel) ? p.channel : "age";
  if (channel === "age" && p.age_field) return 4;
  return { temperature: 0, density: 1, age: 2, speed: 3 }[channel];
}

// ColourSelectorParams::sample_with: a wired ramp is sampled at `position`;
// otherwise the fixed ember ramp is used.
export function colourSelectorSample(params, gradientStops = null) {
  const p = params || {};
  const position = Number.isFinite(Number(p.position)) ? Number(p.position) : 0.5;
  if (Array.isArray(gradientStops) && gradientStops.length) {
    return colourRampSample({ stops: gradientStops }, position);
  }
  const t = clamp(position, 0, 1);
  const stops = [
    [0.0, [0.08, 0.02, 0.12]],
    [0.35, [0.85, 0.14, 0.05]],
    [0.70, [1.0, 0.62, 0.12]],
    [1.0, [1.0, 0.96, 0.82]],
  ];
  for (let i = 0; i < stops.length - 1; i++) {
    const left = stops[i], right = stops[i + 1];
    if (t <= right[0]) {
      const span = Math.max(right[0] - left[0], 1.0e-5);
      const k = clamp((t - left[0]) / span, 0, 1);
      return [0, 1, 2].map((c) => left[1][c] + (right[1][c] - left[1][c]) * k);
    }
  }
  return stops[3][1].slice();
}

// ColourAdjustParams::is_identity.
export function colourAdjustIsIdentity(params) {
  const p = params || {};
  const strength = Number.isFinite(Number(p.strength)) ? Number(p.strength) : 1;
  const hue = Number.isFinite(Number(p.hue)) ? Number(p.hue) : 0;
  const saturation = Number.isFinite(Number(p.saturation)) ? Number(p.saturation) : 1;
  const brightness = Number.isFinite(Number(p.brightness)) ? Number(p.brightness) : 1;
  const contrast = Number.isFinite(Number(p.contrast)) ? Number(p.contrast) : 1;
  return strength <= 0 || (hue === 0 && saturation === 1 && brightness === 1 && contrast === 1);
}

// params::colour::turn_hue, the usual hue rotation matrix around the grey axis.
export function turnHue(color, degrees) {
  const rgb = colour3(color);
  const deg = Number(degrees) || 0;
  if (deg === 0) return rgb;
  const angle = deg * Math.PI / 180;
  const sin = Math.sin(angle), cos = Math.cos(angle);
  const matrix = [
    [0.213 + cos * 0.787 - sin * 0.213, 0.715 - cos * 0.715 - sin * 0.715, 0.072 - cos * 0.072 + sin * 0.928],
    [0.213 - cos * 0.213 + sin * 0.143, 0.715 + cos * 0.285 + sin * 0.140, 0.072 - cos * 0.072 - sin * 0.283],
    [0.213 - cos * 0.213 - sin * 0.787, 0.715 - cos * 0.715 + sin * 0.715, 0.072 + cos * 0.928 + sin * 0.072],
  ];
  return matrix.map((row) => row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]);
}

// ColourAdjustParams::apply: hue turn, saturation, contrast, brightness and
// strength mix. Values above 1 are kept; negative channels clamp to 0.
export function colourAdjustApply(params, color) {
  const p = params || {};
  const rgb = colour3(color);
  if (colourAdjustIsIdentity(p)) return rgb;
  const hue = Number.isFinite(Number(p.hue)) ? Number(p.hue) : 0;
  const saturation = Number.isFinite(Number(p.saturation)) ? Number(p.saturation) : 1;
  const brightness = Number.isFinite(Number(p.brightness)) ? Number(p.brightness) : 1;
  const contrast = Number.isFinite(Number(p.contrast)) ? Number(p.contrast) : 1;
  const strength = Number.isFinite(Number(p.strength)) ? Number(p.strength) : 1;
  const turned = turnHue(rgb, hue);
  const luma = turned[0] * 0.2126 + turned[1] * 0.7152 + turned[2] * 0.0722;
  const out = turned.map((channel) => {
    const saturated = luma + (channel - luma) * Math.max(saturation, 0);
    const contrasted = (saturated - 0.5) * Math.max(contrast, 0) + 0.5;
    return Math.max(contrasted * Math.max(brightness, 0), 0);
  });
  const mix = clamp(strength, 0, 1);
  return [0, 1, 2].map((c) => rgb[c] + (out[c] - rgb[c]) * mix);
}

// Desktop colour_map::chain: colour nodes wired into the Render Colour pin,
// nearest first, stopping at a loop after at most 8 hops.
export function colourChain(graph, renderId) {
  const g = graphOf(graph);
  if (!g) return [];
  const out = [];
  let current = Number(renderId);
  for (let step = 0; step < 8; step++) {
    const link = (g.links || []).find((l) => l && Number(l.to?.node) === current
      && (l.to?.pin?.kind || "") === "colour"
      && (l.to?.pin?.direction || "input") === "input");
    if (!link) break;
    const next = Number(link.from?.node);
    if (!Number.isFinite(next) || out.includes(next)) break;
    out.push(next);
    current = next;
  }
  return out;
}

function colourGradientOf(graph, selectorId) {
  const g = graphOf(graph);
  if (!g) return null;
  const link = (g.links || []).find((l) => l && Number(l.to?.node) === Number(selectorId)
    && (l.to?.pin?.kind || "") === "gradient"
    && (l.to?.pin?.direction || "input") === "input");
  if (!link) return null;
  const node = nodeById(g, link.from?.node);
  if (!node || node.type !== "colour_ramp") return null;
  if (node.stops === undefined) return DEFAULT_COLOUR_RAMP_STOPS;
  return Array.isArray(node.stops) ? node.stops : null;
}

// Packed ramp positions with desktop kelvin or 0..1000 scaling.
function packRampParams(params) {
  const out = colourRampPacked(params);
  const channel = RAMP_CHANNELS.includes(params.channel) ? params.channel : "age";
  for (const point of out) point[0] = channel === "temperature" ? 300 + point[0] * 620 : point[0] * 1000;
  return out;
}

// Pure port of desktop colour_map::apply on a small look object. `base` has
// `ramp` (4 x [position, r, g, b]), `ramp_blackbody`, `ramp_source`,
// `ramp_scale`, `shade_colour`, `shade_colour_on`, `background_top`,
// `background_bottom` (same names as desktop LookSettings). Returns
// `{ changed, look }`; the input is not mutated.
export function colourLook(graph, renderId, base = {}) {
  const g = graphOf(graph);
  const look = {
    ramp: Array.isArray(base.ramp) ? base.ramp.map((p) => p.slice()) : [[0, 0, 0, 0], [333.3333, 0, 0, 0], [666.6667, 0, 0, 0], [1000, 0, 0, 0]],
    ramp_blackbody: base.ramp_blackbody ?? 1,
    ramp_source: base.ramp_source ?? 0,
    ramp_scale: base.ramp_scale ?? 1,
    shade_colour: colour3(base.shade_colour, [0.88, 0.92, 0.96]),
    shade_colour_on: base.shade_colour_on ?? 0,
    background_top: colour3(base.background_top, [0.1, 0.13, 0.17]),
    background_bottom: colour3(base.background_bottom, [0.03, 0.04, 0.055]),
  };
  let changed = false;
  let rampTemperature = false;
  const chain = colourChain(g, renderId);
  for (const id of chain.slice().reverse()) {
    const node = nodeById(g, id);
    if (!node) continue;
    if (node.type === "colour_ramp") {
      const rawStrength = node.strength ?? 1;
      const strength = Number.isFinite(Number(rawStrength)) ? Number(rawStrength) : 1;
      // Explicit zero strength turns the ramp off and leaves the prior look
      // unchanged (including the blackbody fallback).
      if (strength <= 0) continue;
      look.ramp = packRampParams(node);
      look.ramp_blackbody = 0;
      const channel = RAMP_CHANNELS.includes(node.channel) ? node.channel : "age";
      rampTemperature = channel === "temperature";
      look.ramp_source = node.age_field && channel === "age" ? 4 : colourRampSourceCode(node);
      // Only temperature packs kelvin control points (300..920); every other
      // source, including smoke age source 4, uses the 0..1000 axis.
      look.ramp_scale = rampTemperature ? 1 : 1000;
      changed = true;
    } else if (node.type === "gradient_map") {
      const rawStrength = node.strength ?? 1;
      const gain = Math.max(Number.isFinite(Number(rawStrength)) ? Number(rawStrength) : 1, 0);
      for (const point of look.ramp) { point[1] *= gain; point[2] *= gain; point[3] *= gain; }
      if (node.invert) {
        const span = rampTemperature ? 1220 : 1000;
        for (const point of look.ramp) point[0] = span - point[0];
        look.ramp.reverse();
      }
      changed = true;
    } else if (node.type === "colour_adjust") {
      for (const point of look.ramp) {
        const colour = colourAdjustApply(node, [point[1], point[2], point[3]]);
        point[1] = colour[0]; point[2] = colour[1]; point[3] = colour[2];
      }
      look.background_top = colourAdjustApply(node, look.background_top);
      look.background_bottom = colourAdjustApply(node, look.background_bottom);
      changed = true;
    } else if (node.type === "colour") {
      if (node.enabled !== false) {
        look.shade_colour = colour3(node.color, [0.9, 0.36, 0.12]);
        look.shade_colour_on = 1;
      } else {
        look.shade_colour_on = 0;
      }
      changed = true;
    } else if (node.type === "colour_selector") {
      if (node.enabled !== false) {
        look.shade_colour = colourSelectorSample(node, colourGradientOf(g, id));
        look.shade_colour_on = 1;
      } else {
        look.shade_colour_on = 0;
      }
      changed = true;
    }
  }
  return { changed, look };
}

// 0.64.0 flame ramp mirror of desktop look_ramp/LookSettings::ramp_color and
// the web flame shader (flameRampColour / flameColour in renderer.js).
// `ramp` is the packed 4 x [position, r, g, b] look ramp; `coordinate` is in
// the ramp's own units (kelvin for temperature, 0..1000 otherwise).
export function flameRampColour(ramp, coordinate) {
  const points = Array.isArray(ramp) && ramp.length ? ramp : [[0, 0, 0, 0]];
  let colour = [points[0][1] ?? 0, points[0][2] ?? 0, points[0][3] ?? 0];
  let previous = points[0][0] ?? 0;
  for (let i = 1; i < points.length; i++) {
    const point = points[i];
    const at = point[0] ?? 0;
    if (at > previous) {
      const k = Math.max(0, Math.min(1, (coordinate - previous) / (at - previous)));
      colour = [
        colour[0] + ((point[1] ?? 0) - colour[0]) * k,
        colour[1] + ((point[2] ?? 0) - colour[1]) * k,
        colour[2] + ((point[3] ?? 0) - colour[2]) * k,
      ];
      previous = at;
    }
  }
  return colour;
}

// Ramp coordinate for one flame sample with desktop colour_map source codes:
// 0 temperature (300 + t * 620), 1 density, 2 age height, 3 speed * 0.25,
// 4 smoke age field (the web shader uses height as its age fallback).
export function flameRampCoordinate(source, scale, sample = {}) {
  const code = Math.round(Number(source) || 0);
  if (code === 0) return 300 + (Number(sample.temperature) || 0) * 620;
  const value = code === 2 || code === 4
    ? Number(sample.height) || 0
    : code === 3 ? (Number(sample.speed) || 0) * 0.25 : Number(sample.density) || 0;
  return Math.max(0, Math.min(1, value)) * (Number(scale) || 1000);
}

// Evaluated summary for one colour node, shown in the web node panel and
// exposed by window.__openember.colourValue. `graph` is needed for a Colour
// Selector wired to a Colour Ramp.
export function colourNodeValue(graph, nodeOrId) {
  const g = graphOf(graph);
  const node = typeof nodeOrId === "object" ? nodeOrId : nodeById(g, nodeOrId);
  if (!node) return null;
  switch (node.type) {
    case "colour":
      return { kind: "colour", enabled: node.enabled !== false, color: colour3(node.color, [0.9, 0.36, 0.12]) };
    case "colour_selector":
      return { kind: "colour_selector", enabled: node.enabled !== false, position: Number(node.position ?? 0.5), color: colourSelectorSample(node, colourGradientOf(g, node.id)) };
    case "colour_ramp":
      return { kind: "colour_ramp", source: node.age_field && (node.channel || "age") === "age" ? 4 : colourRampSourceCode(node), packed: colourRampPacked(node), ordered: colourRampOrdered(node) };
    case "gradient_map":
      return { kind: "gradient_map", strength: Number(node.strength ?? 1), invert: Boolean(node.invert) };
    case "colour_adjust":
      return { kind: "colour_adjust", identity: colourAdjustIsIdentity(node), hue: Number(node.hue ?? 0), saturation: Number(node.saturation ?? 1), brightness: Number(node.brightness ?? 1), contrast: Number(node.contrast ?? 1), strength: Number(node.strength ?? 1) };
    default:
      return null;
  }
}

export function isColourNode(node) {
  return Boolean(node && ["colour", "colour_selector", "colour_ramp", "gradient_map", "colour_adjust"].includes(node.type));
}
