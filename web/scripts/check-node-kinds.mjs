#!/usr/bin/env node
// Fixed-input comparison for the two node kinds evaluated in the web graph:
// Modulator: Constant and Oscillator. The Rust twin test is
// crates/openember-graph/tests/v061_web_node_math.rs.
import { wave, oscillatorValue, constantModulatorValue } from "../src/node-math.js";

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

if (failed) { console.log(`node kinds check failed: ${failed}`); process.exit(1); }
console.log("node kinds check passed: mod_constant and oscillator match the desktop fixtures");
