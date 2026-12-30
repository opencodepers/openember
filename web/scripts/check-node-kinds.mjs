#!/usr/bin/env node
// Fixed-input comparison for the node kinds evaluated in the web graph:
// Modulator: Constant, Oscillator, Combine and the generic Math and Time
// shift modes. The Rust twin tests are
// crates/openember-graph/tests/v061_web_node_math.rs and v062_web_node_math.rs.
import { wave, oscillatorValue, constantModulatorValue, modulatorNodeValue } from "../src/node-math.js";

const near = (a, b) => Math.abs(a - b) < 1e-4;
let failed = 0;
const check = (name, ok, detail = "") => {
  if (!ok) failed++;
  console.log(`${ok ? "ok" : "FAIL"} ${name}${detail ? ` (${detail})` : ""}`);
};

check("wave sine 0.125", near(wave("sine", 0.125), 0.70710677), String(wave("sine", 0.125)));
check("wave triangle 0.125", near(wave("triangle", 0.125), 0.5), String(wave("triangle", 0.125)));
check("wave saw 0.125", near(wave("saw", 0.125), -0.75), String(wave("saw", 0.125)));
check("wave square 0.125", near(wave("square", 0.125), 1.0));
check("wave square 0.875", near(wave("square", 0.875), -1.0));
check("wave constant 0.37", near(wave("constant", 0.37), 1.0));
const noise3 = wave("noise", 3.0);
check("wave noise cycle 3", near(noise3, 0.72539854), String(noise3));

// Oscillator fixture: frame 18 at 60 fps = 0.3 s; t = 0.85 cycles.
const triangle = oscillatorValue({ shape: "triangle", rate: 2.5, amplitude: 3.0, phase: 0.1, offset: 0.25 }, 0.3);
check("oscillator triangle fixture", near(triangle, 1.45), String(triangle));
// frame 15 at 60 fps = 0.25 s; t = 0.125 cycles.
const sine = oscillatorValue({ shape: "sine", rate: 0.5, amplitude: 2.0, phase: 0, offset: 0.5 }, 0.25);
check("oscillator sine fixture", near(sine, 0.5 + 2.0 * 0.70710677), String(sine));

// Constant fixtures: value, clamp to default range, clamp to custom range.
check("constant 2.75", near(constantModulatorValue({ value: 2.75, range_min: -100, range_max: 100 }), 2.75));
check("constant 250 clamps to 100", near(constantModulatorValue({ value: 250, range_min: -100, range_max: 100 }), 100));
check("constant -5 clamps to -2", near(constantModulatorValue({ value: -5, range_min: -2, range_max: 3 }), -2));

// ---- v0.62.0: generic Math, Combine and Time shift ---------------------
// Node and link objects use the same JSON shape as a web project graph.
function graphWith(parent, children, links = null) {
  const nodes = [...children, parent];
  const parentId = parent.id;
  const actualLinks = links || children.map((c) => ({ from: { node: c.id, pin: { kind: "modulator", direction: "output" } }, to: { node: parentId, pin: { kind: "modulator", direction: "input" } } }));
  return { nodes, links: actualLinks };
}
const modNode = (id, fields) => ({ id, type: "mod_constant", kind: "constant", value: 0, range_min: -100, range_max: 100, ...fields });
const baseMod = (kind, extra = {}) => ({ kind, value: 1.0, amount: 1.0, shape: "sine", rate: 0.5, phase: 0.0, period: 60, operation: "add", offset: 0, blend: "mix", weight: 0.5, attack: 20, decay: 30, sustain: 0.4, release: 40, cycle_modes: [1, 0, 0], frequency: 0, range_min: -100, range_max: 100, ...extra });

// Math: inputs 6 and 4, linked in node id order (first = 6).
const mathCases = [["add", 10], ["subtract", 2], ["multiply", 24], ["divide", 1.5], ["min", 4], ["max", 6], ["power", 1296]];
for (const [operation, expected] of mathCases) {
  const a = modNode(1, { id: 1, value: 6 }), b = modNode(2, { id: 2, value: 4 });
  const math = { id: 3, type: "modulator", ...baseMod("math", { operation, range_min: -2000, range_max: 2000 }) };
  const g = graphWith(math, [a, b]);
  const got = modulatorNodeValue(math, 0, 60, g);
  check(`math ${operation} 6,4 -> ${expected}`, near(got, expected), String(got));
}
{
  const a = modNode(1, { id: 1, value: 6 });
  const math = { id: 2, type: "modulator", ...baseMod("math", { operation: "add", value: 1 }) };
  const g = graphWith(math, [a]);
  const got = modulatorNodeValue(math, 0, 60, g);
  check("math add with missing second input uses own value 1 -> 7", near(got, 7), String(got));
}
// Combine: inputs 2 and 10.
const combineCases = [["mix", 0.25, 4], ["add", 0.5, 7], ["multiply", 0.25, 20], ["max", 0.25, 10]];
for (const [blend, weight, expected] of combineCases) {
  const a = modNode(1, { id: 1, value: 2 }), b = modNode(2, { id: 2, value: 10 });
  const combine = { id: 3, type: "mod_combine", ...baseMod("combine", { blend, weight }) };
  const g = graphWith(combine, [a, b]);
  const got = modulatorNodeValue(combine, 0, 60, g);
  check(`combine ${blend} weight ${weight} 2,10 -> ${expected}`, near(got, expected), String(got));
}
// Time shift: oscillator frame 30 shifted back 12 frames -> frame 18.
{
  const osc = { id: 1, type: "oscillator", shape: "sine", rate: 1.0, amplitude: 2.0, phase: 0, offset: 1.0 };
  const shift = { id: 2, type: "modulator", ...baseMod("time_shift", { offset: 12, value: 1.0 }) };
  const g = graphWith(shift, [osc]);
  const got = modulatorNodeValue(shift, 30, 60, g);
  check("time shift frame 30 offset 12 on oscillator -> 2.902113", near(got, 2.902113), String(got));
  const solo = { id: 2, type: "modulator", ...baseMod("time_shift", { offset: 12, value: 1.0 }) };
  const gotSolo = modulatorNodeValue(solo, 30, 60, { nodes: [solo], links: [] });
  check("time shift with no input gives own value 1", near(gotSolo, 1.0), String(gotSolo));
}

if (failed) { console.log(`node kinds check failed: ${failed}`); process.exit(1); }
console.log("node kinds check passed: mod_constant, oscillator, generic math, combine and time shift match the desktop fixtures");
