// Pure node maths shared by the web node graph.
//
// The formulas are direct ports of crates/openember-graph/src/params/
// modulator.rs and osculator.rs so the browser gives the same values as the
// desktop app for the same node parameters. Two desktop node kinds are
// evaluated here: Modulator: Constant (mod_constant) and Oscillator
// (oscillator). Other modulator kinds stay edit/save only for now.

export const WAVE_SHAPES = ["sine", "triangle", "saw", "square", "noise", "constant"];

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
  const value = Number.isFinite(Number(p.value)) ? Number(p.value) : 0;
  const a = Number.isFinite(Number(p.range_min)) ? Number(p.range_min) : -100;
  const b = Number.isFinite(Number(p.range_max)) ? Number(p.range_max) : 100;
  return clamp(value, Math.min(a, b), Math.max(a, b));
}

// Value of an evaluated web node at `frame` with `fps` frames per second.
// Returns null for kinds whose maths is not evaluated in the browser.
export function modulatorNodeValue(node, frame, fps) {
  if (!node) return null;
  const seconds = Number(frame) / Math.max(1.0e-3, Number(fps) || 60);
  if (node.type === "oscillator") return oscillatorValue(node, seconds);
  if (node.type === "mod_constant") return constantModulatorValue(node);
  return null;
}
