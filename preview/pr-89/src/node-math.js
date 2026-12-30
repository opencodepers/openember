// Pure node maths shared by the web node graph.
//
// The formulas are direct ports of crates/openember-graph/src/params/
// modulator.rs and osculator.rs so the browser gives the same values as the
// desktop app for the same node parameters. Evaluated kinds: Modulator:
// Constant (mod_constant), Oscillator (oscillator), Modulator: Combine
// (mod_combine) and the generic Modulator with kind math or time_shift.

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
  if (node.type === "mod_constant") return constantModulatorValue(node);
  if (node.type === "mod_combine") return modulatorValue(graph, node, frame, fps);
  if (node.type === "modulator") {
    const kind = String(node.kind || "oscillator");
    if (kind === "math" || kind === "time_shift" || kind === "combine") {
      return modulatorValue(graph, node, frame, fps);
    }
  }
  return null;
}

// True for node kinds whose value the browser evaluates.
export function isEvaluatedNode(node) {
  if (!node) return false;
  if (node.type === "oscillator" || node.type === "mod_constant" || node.type === "mod_combine") return true;
  if (node.type === "modulator") {
    const kind = String(node.kind || "oscillator");
    return kind === "math" || kind === "time_shift" || kind === "combine";
  }
  return false;
}

// Write `value` at a dotted numeric path on a web node, matching desktop
// write_target: only an existing finite numeric slot is written.
function paramWrite(node, path, value) {
  if (!node || !Number.isFinite(value)) return false;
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
