#!/usr/bin/env node
// Fixed-input comparison for the node kinds evaluated in the web graph:
// Modulator: Constant, Oscillator, Combine and the generic Math and Time
// shift modes. The Rust twin tests are
// crates/openember-graph/tests/v061_web_node_math.rs and v062_web_node_math.rs.
import { wave, oscillatorValue, constantModulatorValue, modulatorNodeValue, importNodeValue, meshImportFrameAt, meshImportFramePath, vdbImportFrameAt, vdbImportFramePath, vdbImportPathAt, vdbImportSequenceCount, isEvaluatedNode, genericWrites, applyGenericWrites, isIntegerTarget, colourRampSample, colourRampPacked, colourRampSourceCode, colourSelectorSample, colourAdjustApply, colourAdjustIsIdentity, colourChain, colourLook, colourNodeValue, flameRampColour, flameRampCoordinate, volumeNodeValue, volumeRemapSample, volumeCurveSample, volumeRemapTransform, volumeSliceSample, volumeBlendCell, isVolumeNode, parseCameraFile, parseMidiFile, cameraAim, cameraOrbitDirection, cameraShotPose, midiVelocityAt, midiRouteValue } from "../src/node-math.js";
import { webLightPlan, webLightNodes, lightIsOn, spotLightDirection, directionalLightDirection, WEB_VOLUME_LIGHT_LIMIT } from "../src/light-list.js";
import { applyVolumeProcessingChain, volumeProcessingChain, VOLUME_CPU_MAX_CELLS } from "../src/volume-processing.js";
import { secondSimulationNode, secondSimulationProject } from "../src/second-solver.js";
import { NODE_SCHEMAS } from "../src/node-schemas.js";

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

// ---- v0.65.0: generic Modulator Oscillator, Cycle and ADSR modes ------
// The same formulas as desktop modulator.rs; fixed frame/fps inputs.
{
  // Generic oscillator: value 2 depth, sine 1 Hz, frame 15 at 60 fps = 90 deg.
  const osc = { id: 1, type: "modulator", ...baseMod("oscillator", { shape: "sine", rate: 1.0, phase: 0, value: 2.0 }) };
  const gotOsc = modulatorNodeValue(osc, 15, 60, { nodes: [osc], links: [] });
  check("generic modulator oscillator frame 15 sine 1 Hz depth 2 -> 2", near(gotOsc, 2.0), String(gotOsc));
  check("generic modulator oscillator is evaluated", isEvaluatedNode(osc));
  // Cycle mode 1 normal, period 60 frames, depth 3: frame 15 -> raw .25 -> w=-.5.
  const cyc = { id: 2, type: "mod_cycle", ...baseMod("cycle", { cycle_modes: [1, 0, 0], period: 60, frequency: 0, value: 3.0 }) };
  const gotCyc = modulatorNodeValue(cyc, 15, 60, { nodes: [cyc], links: [] });
  check("mod_cycle normal frame 15/60 depth 3 -> -1.5", near(gotCyc, -1.5), String(gotCyc));
  check("mod_cycle is evaluated", isEvaluatedNode(cyc));
  // Cycle mode 2 inverted: w=1-raw*2 = .5 -> 1.5; frequency 2 Hz at 0.3 s
  // gives raw .6 -> w=-.2 -> -0.6.
  const cycInv = { id: 3, type: "modulator", ...baseMod("cycle", { cycle_modes: [2, 0, 0], period: 60, frequency: 0, value: 3.0 }) };
  const gotInv = modulatorNodeValue(cycInv, 15, 60, { nodes: [cycInv], links: [] });
  check("generic modulator cycle inverted frame 15/60 depth 3 -> 1.5", near(gotInv, 1.5), String(gotInv));
  const cycHz = { id: 4, type: "mod_cycle", ...baseMod("cycle", { cycle_modes: [2, 0, 0], period: 60, frequency: 2.0, value: 3.0 }) };
  const gotHz = modulatorNodeValue(cycHz, 18, 60, { nodes: [cycHz], links: [] });
  check("mod_cycle inverted 2 Hz at 0.3 s depth 3 -> -0.6", near(gotHz, -0.6), String(gotHz));
  // ADSR: attack 20, decay 30, sustain 0.4, release 40.
  const adsr = { id: 5, type: "mod_adsr", ...baseMod("adsr", { attack: 20, decay: 30, sustain: 0.4, release: 40 }) };
  const gotAdsr = modulatorNodeValue(adsr, 25, 60, { nodes: [adsr], links: [] });
  const wantAdsr = 1 + (0.4 - 1) * ((25 - 20) / 30);
  check("mod_adsr frame 25 decay -> 0.9", near(gotAdsr, wantAdsr), String(gotAdsr));
  check("mod_adsr is evaluated", isEvaluatedNode(adsr));
  const adsrA = { id: 6, type: "modulator", ...baseMod("adsr", { attack: 20, decay: 30, sustain: 0.4, release: 40 }) };
  check("generic modulator adsr attack frame 10 -> 0.5", near(modulatorNodeValue(adsrA, 10, 60, { nodes: [adsrA], links: [] }), 0.5));
}
// ---- v0.71.0 item 5b: generic Constant, Oscillator clamp and Source remap
// Shared with crates/openember-graph/tests/v071_web_node_math.rs.
{
  const genericConst = { id: 1, type: "modulator", ...baseMod("constant", { value: 250, range_min: -100, range_max: 100 }) };
  check("generic modulator constant 250 clamps to 100", near(modulatorNodeValue(genericConst, 0, 60, { nodes: [genericConst], links: [] }), 100), String(modulatorNodeValue(genericConst, 0, 60, { nodes: [genericConst], links: [] })));
  check("generic modulator constant is evaluated", isEvaluatedNode(genericConst));
  const genericConst42 = { id: 1, type: "modulator", ...baseMod("constant", { value: 2.75, range_min: -100, range_max: 100 }) };
  check("generic modulator constant 2.75 at frame 42 stays 2.75", near(modulatorNodeValue(genericConst42, 42, 60, { nodes: [genericConst42], links: [] }), 2.75));
  const genericConstClamp = { id: 1, type: "modulator", ...baseMod("constant", { value: -5, range_min: -2, range_max: 3 }) };
  check("generic modulator constant -5 clamps to -2", near(modulatorNodeValue(genericConstClamp, 0, 60, { nodes: [genericConstClamp], links: [] }), -2));
  const genericOsc = { id: 1, type: "modulator", ...baseMod("oscillator", { shape: "sine", rate: 1.0, phase: 0, value: 3.0, range_min: -1, range_max: 1 }) };
  check("generic modulator oscillator frame 15 depth 3 clamps to 1", near(modulatorNodeValue(genericOsc, 15, 60, { nodes: [genericOsc], links: [] }), 1), String(modulatorNodeValue(genericOsc, 15, 60, { nodes: [genericOsc], links: [] })));
  check("generic modulator oscillator range clamp is evaluated", isEvaluatedNode(genericOsc));
  // Source remap: force strength 4, input 0..10, response 2, output 0..1 -> .16.
  const force = { id: 9, type: "force", name: "Force", strength: 4.0 };
  const remap = { id: 2, type: "mod_constant", kind: "constant", value: 0, input_min: 0, input_max: 10, output_min: 0, output_max: 1, response: 2, range_min: -100, range_max: 100, source: { node: 9, param: "strength" } };
  const remapGraph = { nodes: [force, remap], links: [] };
  check("mod_constant source remap strength 4 -> 0.16", near(modulatorNodeValue(remap, 0, 60, remapGraph), 0.16), String(modulatorNodeValue(remap, 0, 60, remapGraph)));
  const genericRemap = { id: 3, type: "modulator", ...baseMod("constant", { value: 0, input_min: 0, input_max: 10, output_min: 0, output_max: 1, response: 2, source: { node: 9, param: "strength" } }) };
  check("generic modulator constant source remap strength 4 -> 0.16", near(modulatorNodeValue(genericRemap, 0, 60, { nodes: [force, genericRemap], links: [] }), 0.16));
  const missing = { id: 4, type: "mod_constant", kind: "constant", value: 7, input_min: 0, input_max: 10, output_min: 0, output_max: 1, response: 2, range_min: -100, range_max: 100, source: { node: 99, param: "strength" } };
  check("mod_constant missing source node reads 0 before remap", near(modulatorNodeValue(missing, 0, 60, { nodes: [missing], links: [] }), 0));
  const writeTarget = { id: 8, type: "force", name: "Force", strength: 1.0 };
  const remapWrite = { ...remap, id: 5, target_param: { node: 8, param: "strength" } };
  const rw = genericWrites({ nodes: [writeTarget, remapWrite, force], links: [] }, 0, 60).find((w) => w.node === 8 && w.param === "strength");
  check("source remap value reaches generic Output target 0.16", rw && near(rw.value, 0.16), rw ? String(rw.value) : "missing");
}
// ---- v0.62.0 item 3: modulator parameter wiring -------------------------
// Worked example shared with crates/openember-graph/tests/v062_modulator_wiring.rs.
{
  const force = { id: 1, type: "force", name: "Force", strength: 1.25, direction: [0, 1, 0] };
  const emitter = { id: 2, type: "emitter", name: "Emitter", fuel: 1.2, rate: 1.0 };
  const oscillator = { id: 3, type: "oscillator", shape: "sine", rate: 1.0, amplitude: 2.0, phase: 0, offset: 0, target: { node: 2, param: "fuel" } };
  const constant = { id: 4, type: "mod_constant", kind: "constant", value: 3.0, range_min: -100, range_max: 100, target_param: { node: 1, param: "strength" } };
  const g = { nodes: [force, emitter, oscillator, constant], links: [] };
  const writes = genericWrites(g, 15, 60);
  const fuel = writes.find((w) => w.node === 2 && w.param === "fuel");
  const strength = writes.find((w) => w.node === 1 && w.param === "strength");
  check("wiring oscillator writes emitter.fuel = 2 at frame 15", fuel && near(fuel.value, 2.0), fuel ? String(fuel.value) : "missing");
  check("wiring constant writes force.strength = 3 at frame 15", strength && near(strength.value, 3.0), strength ? String(strength.value) : "missing");
  const count = applyGenericWrites(g, 15, 60);
  check("apply wiring writes two parameters", count === 2, String(count));
  check("wired force strength is 3", near(force.strength, 3.0), String(force.strength));
  check("wired emitter fuel is 2", near(emitter.fuel, 2.0), String(emitter.fuel));
  applyGenericWrites(g, 15, 60);
  check("wiring repeated frame is stable", near(force.strength, 3.0), String(force.strength));
  // Broken target path writes nothing.
  const broken = { id: 4, type: "mod_constant", kind: "constant", value: 3.0, range_min: -100, range_max: 100, target_param: { node: 1, param: "not_a_field" } };
  const g2 = { nodes: [{ ...force, strength: 1.25 }, broken], links: [] };
  check("broken target path writes nothing", genericWrites(g2, 15, 60).length === 0);
  // Desktop ParamTarget JSON names are the web property names.
  check("ParamTarget JSON fields are node and param", JSON.stringify({ node: 7, param: "gravity.1" }) === '{"node":7,"param":"gravity.1"}');
  // Typed target acceptance: Rust u32 fields reject f64 writes from write_param.
  const sim = { id: 1, type: "simulation", substeps: 2, pressure_iterations: 20 };
  const int15 = { id: 2, type: "mod_constant", kind: "constant", value: 1.5, range_min: -100, range_max: 100, target_param: { node: 1, param: "substeps" } };
  const gi = { nodes: [sim, int15], links: [] };
  check("substeps is an integer target", isIntegerTarget("simulation", "substeps"));
  check("domain step_scale is a float target", !isIntegerTarget("simulation", "domains.0.step_scale"));
  check("integer target refuses fractional write", applyGenericWrites(gi, 0, 60) === 0 && sim.substeps === 2, `count/substeps ${sim.substeps}`);
  int15.value = 2.0;
  check("integer target refuses integral float write like Rust", applyGenericWrites(gi, 0, 60) === 0 && sim.substeps === 2, `substeps ${sim.substeps}`);
  const pressure = { id: 3, type: "mod_constant", kind: "constant", value: 7.5, range_min: -100, range_max: 100, target_param: { node: 1, param: "pressure_iterations" } };
  check("pressure_iterations rejects float write", applyGenericWrites({ nodes: [sim, pressure], links: [] }, 0, 60) === 0 && sim.pressure_iterations === 20);
  check("force strength still accepts float writes", applyGenericWrites(g, 15, 60) === 2);
  // Parity fixtures shared with crates/openember-graph/src/params/param.rs
  // (`shape_and_other_integer_paths_refuse_float_writes`): every integer path
  // rejects the write and leaves the value unchanged.
  const intPaths = [
    ["shape_noise", "seed", { seed: 1 }, "1"],
    ["volume_remap", "noise_seed", { noise_seed: 1 }, "1"],
    ["volume_remap", "noise_octaves", { noise_octaves: 3 }, "3"],
    ["modulator", "cycle_modes.0", { cycle_modes: [1, 0, 0] }, "1"],
    ["camera_look_at", "coordinate_space", { coordinate_space: 1 }, "1"],
    ["shape", "noise.seed", { noise: { seed: 1 } }, "1"],
    ["shape", "mesh.samples", { mesh: { samples: 1 } }, "1"],
    ["collider", "shape.blend.other.clip.noise.seed", { shape: { blend: { other: { clip: { noise: { seed: 1 } } } } } }, "1"],
    ["cylinder_collider", "shape.mesh.seed", { shape: { mesh: { seed: 1 } } }, "1"],
    ["volume_mask", "shape.ring_noise_seed", { shape: { ring_noise_seed: 1 } }, "1"],
    ["emitter", "shape.mesh.seed", { shape: { mesh: { seed: 1 } } }, "1"],
    ["particle_emitter", "particle.shape.clip.mesh.samples", { particle: { shape: { clip: { mesh: { samples: 1 } } } } }, "1"],
  ];
  for (const [type, path, fields, literal] of intPaths) {
    check(`${type}.${path} is an integer target`, isIntegerTarget(type, path));
    const target = { id: 1, type, ...fields };
    const writer = { id: 2, type: "mod_constant", kind: "constant", value: 1.5, range_min: -100, range_max: 100, target_param: { node: 1, param: path } };
    const before = JSON.stringify(target);
    check(`${type}.${path} rejects float write unchanged`, applyGenericWrites({ nodes: [target, writer], links: [] }, 0, 60) === 0 && JSON.stringify(target) === before);
    if (literal !== undefined) {
      const read = path.split(".").reduce((cur, part) => cur?.[part], target);
      check(`${type}.${path} keeps integer value ${literal}`, String(read) === literal, `got ${read}`);
    }
  }
  check("domain step_scale still accepts float writes", !isIntegerTarget("simulation", "domains.0.step_scale"));
}

// ---- v0.62.0 item 4: colour graph kinds --------------------------------
// Fixtures shared with crates/openember-app/src/colour_map.rs
// (`v062_colour_fixtures_match_the_web_check`).
{
  const tripleNear = (a, b, tol = 2e-3) => Array.isArray(a) && a.length === 3 && a.every((v, i) => near(v, b[i], tol));
  const ramp = { stops: [{ at: 0, color: [0, 0, 1] }, { at: 1, color: [0.8, 0.6, 0.4] }, { at: 0.5, color: [1, 0.5, 0] }], channel: "age", age_field: false, strength: 1 };
  const sample25 = colourRampSample(ramp, 0.25);
  const sample75 = colourRampSample(ramp, 0.75);
  check("colour_ramp ordered sample .25", tripleNear(sample25, [0.5, 0.25, 0.5]), JSON.stringify(sample25));
  check("colour_ramp ordered sample .75", tripleNear(sample75, [0.9, 0.55, 0.2]), JSON.stringify(sample75));
  check("colour_ramp holds flat below first stop", tripleNear(colourRampSample(ramp, -0.1), [0, 0, 1]));
  check("colour_ramp holds flat above last stop", tripleNear(colourRampSample(ramp, 2), [0.8, 0.6, 0.4]));
  const packed = colourRampPacked(ramp);
  check("colour_ramp packed four points", packed.length === 4 && tripleNear(packed[1].slice(1), [0.6666667, 0.33333334, 0.33333334]) && tripleNear(packed[2].slice(1), [0.93333334, 0.53333336, 0.13333334]), JSON.stringify(packed));
  check("colour_ramp source codes age/temperature/age_field", colourRampSourceCode(ramp) === 2 && colourRampSourceCode({ channel: "temperature" }) === 0 && colourRampSourceCode({ channel: "density" }) === 1 && colourRampSourceCode({ channel: "speed" }) === 3 && colourRampSourceCode({ channel: "age", age_field: true }) === 4);
  const sel5 = colourSelectorSample({ position: 0.5 }, null);
  const sel85 = colourSelectorSample({ position: 0.85 }, null);
  check("colour_selector fixed ember ramp at .5", tripleNear(sel5, [0.9142857, 0.3457143, 0.08]), JSON.stringify(sel5));
  check("colour_selector fixed ember ramp at .85", tripleNear(sel85, [1.0, 0.79, 0.47]), JSON.stringify(sel85));
  const selGrad = colourSelectorSample({ position: 0.25 }, ramp.stops);
  check("colour_selector wired ramp at .25", tripleNear(selGrad, [0.5, 0.25, 0.5]), JSON.stringify(selGrad));
  const grey = colourAdjustApply({ saturation: 0, hue: 0, brightness: 1, contrast: 1, strength: 1 }, [0.2, 0.6, 0.9]);
  check("colour_adjust saturation 0 gives luma grey", tripleNear(grey, [0.53662, 0.53662, 0.53662]), JSON.stringify(grey));
  check("colour_adjust identity is identity", colourAdjustIsIdentity({ hue: 0, saturation: 1, brightness: 1, contrast: 1, strength: 1 }) && tripleNear(colourAdjustApply({}, [0.2, 0.6, 0.9]), [0.2, 0.6, 0.9]));
  const hue90 = colourAdjustApply({ hue: 90, saturation: 1, brightness: 1, contrast: 1, strength: 1 }, [0.2, 0.6, 0.9]);
  check("colour_adjust hue 90 turn", tripleNear(hue90, [0.9, 0.3943, 0.8728]), JSON.stringify(hue90));
  const contrast0 = colourAdjustApply({ contrast: 0, saturation: 1, brightness: 1, hue: 0, strength: 1 }, [0.2, 0.6, 0.9]);
  check("colour_adjust contrast 0 flattens to .5", tripleNear(contrast0, [0.5, 0.5, 0.5]), JSON.stringify(contrast0));

  const wire = (from, to, kind = "colour") => ({ from: { node: from, pin: { kind: "colour" } }, to: { node: to, pin: { kind } } });
  const base = { ramp: [[0, 0, 0, 0], [1000, 0, 0, 0], [2000, 0, 0, 0], [3000, 0, 0, 0]], ramp_blackbody: 1, ramp_source: 0, ramp_scale: 1, shade_colour: [0.88, 0.92, 0.96], shade_colour_on: 0, background_top: [0.1, 0.13, 0.17], background_bottom: [0.03, 0.04, 0.055] };
  const chainGraph = {
    nodes: [{ id: 1, type: "colour_ramp", ...ramp }, { id: 2, type: "colour_adjust", hue: 0, saturation: 0, brightness: 1, contrast: 1, strength: 1 }, { id: 3, type: "gradient_map", strength: 0.5, invert: false }, { id: 4, type: "render" }],
    links: [wire(1, 2), wire(2, 3), wire(3, 4)],
  };
  check("colour chain order nearest first", JSON.stringify(colourChain(chainGraph, 4)) === "[3,2,1]");
  const look = colourLook(chainGraph, 4, base);
  check("colour chain changes look and clears blackbody", look.changed && look.look.ramp_blackbody === 0 && look.look.ramp_source === 2 && near(look.look.ramp_scale, 1000), JSON.stringify({ b: look.look.ramp_blackbody, s: look.look.ramp_source, sc: look.look.ramp_scale }));
  const r0 = look.look.ramp[0], r3 = look.look.ramp[3];
  check("gradient_map halves end colour and adjust greys it", tripleNear([r0[1], r0[2], r0[3]], [0.0361, 0.0361, 0.0361]) && tripleNear([r3[1], r3[2], r3[3]], [0.31404, 0.31404, 0.31404]) && near(r3[0], 1000), JSON.stringify(look.look.ramp));

  const invertGraph = {
    nodes: [{ id: 1, type: "colour_ramp", ...ramp }, { id: 2, type: "gradient_map", strength: 1, invert: true }, { id: 3, type: "render" }],
    links: [wire(1, 2), wire(2, 3)],
  };
  const inv = colourLook(invertGraph, 3, base).look;
  check("gradient_map invert swaps ramp ends", tripleNear(inv.ramp[0].slice(1), [0.8, 0.6, 0.4]) && tripleNear(inv.ramp[3].slice(1), [0, 0, 1]) && near(inv.ramp[3][0], 1000), JSON.stringify(inv.ramp));

  const colourGraph = { nodes: [{ id: 1, type: "colour", color: [0.2, 0.6, 0.9], enabled: true }, { id: 2, type: "render" }], links: [wire(1, 2)] };
  const cOn = colourLook(colourGraph, 2, base).look;
  check("colour enabled sets shade colour", cOn.shade_colour_on === 1 && tripleNear(cOn.shade_colour, [0.2, 0.6, 0.9]), JSON.stringify(cOn.shade_colour));
  colourGraph.nodes[0].enabled = false;
  check("colour disabled turns shading off", colourLook(colourGraph, 2, base).look.shade_colour_on === 0);

  const selectorGraph = {
    nodes: [{ id: 1, type: "colour_ramp", ...ramp }, { id: 2, type: "colour_selector", position: 0.25, enabled: true }, { id: 3, type: "render" }],
    links: [{ from: { node: 1, pin: { kind: "gradient" } }, to: { node: 2, pin: { kind: "gradient" } } }, wire(2, 3)],
  };
  check("colour_selector chain reaches selector", JSON.stringify(colourChain(selectorGraph, 3)) === "[2]");
  const sOn = colourLook(selectorGraph, 3, base).look;
  check("colour_selector wired ramp sets shade colour", sOn.shade_colour_on === 1 && tripleNear(sOn.shade_colour, [0.5, 0.25, 0.5]), JSON.stringify(sOn.shade_colour));
  selectorGraph.nodes[1].position = 0.5;
  selectorGraph.nodes[1].enabled = true;
  selectorGraph.links.splice(0, 1);
  const sFixed = colourLook(selectorGraph, 3, base).look;
  check("colour_selector fixed ramp sets shade colour", sFixed.shade_colour_on === 1 && tripleNear(sFixed.shade_colour, [0.9142857, 0.3457143, 0.08]), JSON.stringify(sFixed.shade_colour));

  const summary = colourNodeValue(colourGraph, 1);
  check("colour node summary reports enabled/color", summary && summary.kind === "colour" && summary.enabled === false && tripleNear(summary.color, [0.2, 0.6, 0.9]), JSON.stringify(summary));
  check("colour ramp summary reports source and packed", colourNodeValue({ nodes: [{ id: 1, type: "colour_ramp", ...ramp }], links: [] }, 1).source === 2);
  check("colour selector summary samples fixed ramp", tripleNear(colourNodeValue({ nodes: [{ id: 1, type: "colour_selector", position: 0.5, enabled: true }], links: [] }, 1).color, [0.9142857, 0.3457143, 0.08]));
  check("gradient map and adjust summaries", colourNodeValue({ nodes: [{ id: 1, type: "gradient_map", strength: 0.5, invert: true }], links: [] }, 1).invert === true && colourNodeValue({ nodes: [{ id: 2, type: "colour_adjust", saturation: 0, hue: 0, brightness: 1, contrast: 1, strength: 1 }], links: [] }, 2).identity === false);

  // Missing-field defaults match desktop serde defaults; explicit empty/zero stay explicit.
  const defaultRampSample = colourRampSample({}, 0.5);
  check("colour_ramp missing stops uses desktop default ramp", tripleNear(defaultRampSample, [0.5, 0.485, 0.465]), JSON.stringify(defaultRampSample));
  const emptyRampSample = colourRampSample({ stops: [] }, 0.5);
  check("colour_ramp explicit empty stops stays black", tripleNear(emptyRampSample, [0, 0, 0]), JSON.stringify(emptyRampSample));
  const defaultRampGraph = {
    nodes: [{ id: 1, type: "colour_ramp" }, { id: 2, type: "colour_selector", position: 0.5, enabled: true }, { id: 3, type: "render" }],
    links: [{ from: { node: 1, pin: { kind: "gradient" } }, to: { node: 2, pin: { kind: "gradient" } } }, wire(2, 3)],
  };
  const defaultSel = colourNodeValue(defaultRampGraph, 2);
  check("colour_selector wired ramp without stops uses desktop default ramp", defaultSel && tripleNear(defaultSel.color, [0.5, 0.485, 0.465]), JSON.stringify(defaultSel));
  defaultRampGraph.nodes[0].stops = [];
  const emptySel = colourNodeValue(defaultRampGraph, 2);
  check("colour_selector wired empty stops falls back to fixed ember ramp", emptySel && tripleNear(emptySel.color, [0.9142857, 0.3457143, 0.08]), JSON.stringify(emptySel));
  const mapBase = { ...base, ramp: [[0, 0.2, 0.4, 0.6], [1000, 0.3, 0.5, 0.7], [2000, 0.4, 0.6, 0.8], [3000, 0.5, 0.7, 0.9]] };
  const mapNoStrength = colourLook({ nodes: [{ id: 1, type: "gradient_map" }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, mapBase).look;
  check("gradient_map missing strength defaults to 1", tripleNear(mapNoStrength.ramp[0].slice(1), [0.2, 0.4, 0.6]) && tripleNear(mapNoStrength.ramp[3].slice(1), [0.5, 0.7, 0.9]), JSON.stringify(mapNoStrength.ramp));
  const mapZero = colourLook({ nodes: [{ id: 1, type: "gradient_map", strength: 0 }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, mapBase).look;
  check("gradient_map explicit zero strength stays zero", tripleNear(mapZero.ramp[0].slice(1), [0, 0, 0]) && tripleNear(mapZero.ramp[3].slice(1), [0, 0, 0]), JSON.stringify(mapZero.ramp));
  check("colour summary rejects missing channel output", tripleNear([], [0, 0, 0]) === false && tripleNear([0, 0], [0, 0, 0]) === false);
  const lookBase = { ...base, background_top: [0.2, 0.3, 0.4], background_bottom: [0.05, 0.06, 0.07], shade_colour: [0.82, 0.83, 0.86], shade_colour_on: 0 };
  const rampLook = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...ramp }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, lookBase);
  check("colourLook wired ramp packs the look ramp and keeps background", rampLook.changed && tripleNear(rampLook.look.ramp[0].slice(1), [0, 0, 1]) && tripleNear(rampLook.look.background_top, [0.2, 0.3, 0.4]) && tripleNear(rampLook.look.background_bottom, [0.05, 0.06, 0.07]), JSON.stringify(rampLook.look.ramp));
}

// ---- v0.64.0 item 2: flame ramp sampling, desktop cross-check -------------
{
  const tripleNear = (a, b, tol = 2e-3) => Array.isArray(a) && a.length === 3 && a.every((v, i) => near(v, b[i], tol) || Math.abs(v - b[i]) < tol);
  const wire = (a, b) => ({ from: { node: a, pin: { kind: "colour", direction: "output" } }, to: { node: b, pin: { kind: "colour", direction: "input" } } });
  const ramp = { stops: [{ at: 0, color: [0, 0, 1] }, { at: 1, color: [0.8, 0.6, 0.4] }, { at: 0.5, color: [1, 0.5, 0] }], channel: "age", age_field: false, strength: 1 };
  const base = { ramp: [[0, 0, 0, 0], [1000, 0, 0, 0], [2000, 0, 0, 0], [3000, 0, 0, 0]], ramp_blackbody: 1, ramp_source: 0, ramp_scale: 1, shade_colour: [0.88, 0.92, 0.96], shade_colour_on: 0, background_top: [0.1, 0.13, 0.17], background_bottom: [0.03, 0.04, 0.055] };
  const age = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...ramp }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, base).look;
  check("flame ramp age source/scale", age.ramp_source === 2 && near(age.ramp_scale, 1000), JSON.stringify([age.ramp_source, age.ramp_scale]));
  check("flame ramp age colour at 0/250/500/750/1000", tripleNear(flameRampColour(age.ramp, 0), [0, 0, 1]) && tripleNear(flameRampColour(age.ramp, 250), [0.5, 0.25, 0.5]) && tripleNear(flameRampColour(age.ramp, 500), [0.8, 0.43333334, 0.23333333]) && tripleNear(flameRampColour(age.ramp, 750), [0.9, 0.55, 0.2]) && tripleNear(flameRampColour(age.ramp, 1000), [0.8, 0.6, 0.4]), JSON.stringify([0, 250, 500, 750, 1000].map(c => flameRampColour(age.ramp, c))));
  const temp = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...ramp, channel: "temperature" }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, base).look;
  check("flame ramp temperature source/scale", temp.ramp_source === 0 && near(temp.ramp_scale, 1), JSON.stringify([temp.ramp_source, temp.ramp_scale]));
  const tcoord = flameRampCoordinate(temp.ramp_source, temp.ramp_scale, { temperature: 0.5 });
  check("flame ramp temperature coordinate 300 + t*620", near(tcoord, 610) && tripleNear(flameRampColour(temp.ramp, tcoord), [0.8, 0.43333334, 0.23333333]), JSON.stringify([tcoord, flameRampColour(temp.ramp, tcoord)]));
  check("flame ramp temperature ends 300/920", tripleNear(flameRampColour(temp.ramp, 300), [0, 0, 1]) && tripleNear(flameRampColour(temp.ramp, 920), [0.8, 0.6, 0.4]), JSON.stringify([flameRampColour(temp.ramp, 300), flameRampColour(temp.ramp, 920)]));
  check("flame ramp density/speed/height coordinates", near(flameRampCoordinate(1, 1000, { density: 0.5 }), 500) && near(flameRampCoordinate(2, 1000, { height: 0.25 }), 250) && near(flameRampCoordinate(3, 1000, { speed: 2 }), 500) && near(flameRampCoordinate(4, 1000, { height: 0.25 }), 250), "500/250/500/250");
  check("flame ramp blackbody fallback ramp untouched", age.ramp_blackbody === 0 && colourLook({ nodes: [{ id: 2, type: "render" }], links: [] }, 2, base).look.ramp_blackbody === 1, JSON.stringify([age.ramp_blackbody, colourLook({ nodes: [{ id: 2, type: "render" }], links: [] }, 2, base).look.ramp_blackbody]));

  // Review follow-ups: age_field source/scale, ramp strength 0, inverted
  // temperature reflection pivot. Shared with desktop colour_map.rs
  // (`v064_review_colour_ramp_edges_match_the_web_check`).
  const rbRamp = { stops: [{ at: 0, color: [1, 0, 0] }, { at: 1, color: [0, 0, 1] }], channel: "age", age_field: true, strength: 1 };
  const ageField = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...rbRamp }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, base).look;
  check("flame ramp age_field source/scale derives 4/1000", ageField.ramp_source === 4 && near(ageField.ramp_scale, 1000), JSON.stringify([ageField.ramp_source, ageField.ramp_scale]));
  check("flame ramp age_field height 0.25 red-to-blue", tripleNear(flameRampColour(ageField.ramp, flameRampCoordinate(ageField.ramp_source, ageField.ramp_scale, { height: 0.25 })), [0.75, 0, 0.25]), JSON.stringify([ageField.ramp_source, ageField.ramp_scale]));
  const zeroRamp = { ...rbRamp, strength: 0, age_field: false };
  const zeroLook = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...zeroRamp }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, base);
  check("flame ramp explicit zero strength leaves look unchanged", !zeroLook.changed && zeroLook.look.ramp_blackbody === 1 && JSON.stringify(zeroLook.look.ramp) === JSON.stringify(base.ramp), JSON.stringify([zeroLook.changed, zeroLook.look.ramp_blackbody]));
  const missingStrength = { ...rbRamp, age_field: false };
  delete missingStrength.strength;
  const missingLook = colourLook({ nodes: [{ id: 1, type: "colour_ramp", ...missingStrength }, { id: 2, type: "render" }], links: [wire(1, 2)] }, 2, base);
  check("flame ramp missing strength defaults to 1", missingLook.changed && missingLook.look.ramp_blackbody === 0);
  const tempRamp = { ...rbRamp, channel: "temperature", age_field: false };
  const invGraph = { nodes: [{ id: 1, type: "colour_ramp", ...tempRamp }, { id: 2, type: "gradient_map", invert: true, strength: 1 }, { id: 3, type: "render" }], links: [wire(1, 2), wire(2, 3)] };
  const inv = colourLook(invGraph, 3, base).look;
  const tcoordInv = flameRampCoordinate(inv.ramp_source, inv.ramp_scale, { temperature: 0.5 });
  check("inverted temperature ramp reflects about 1220", near(inv.ramp[0][0], 300) && near(inv.ramp[3][0], 920) && near(tcoordInv, 610) && tripleNear(flameRampColour(inv.ramp, 300), [0, 0, 1]) && tripleNear(flameRampColour(inv.ramp, 920), [1, 0, 0]) && tripleNear(flameRampColour(inv.ramp, tcoordInv), [0.5, 0, 0.5]), JSON.stringify([inv.ramp.map(p => p[0]), tcoordInv, flameRampColour(inv.ramp, tcoordInv)]));
}

// ---- v0.66.0 item 5: import kind playback evaluation --------------------
// Fixtures shared with crates/openember-graph/src/params/import.rs tests and
// crates/openember-graph/tests/v066_web_import_math.rs.
{
  const meshFlow = (extra = {}) => ({
    animation_frames: 4, first_frame: 0, frame_padding: 4, animation_fps: 24,
    playback_enabled: true, playback_rate: 1, playback_mode: "loop",
    playback_offset: 0, preview_time: 0, ...extra,
  });
  const mesh = meshFlow();
  check("mesh frame_at 0 s -> 0", meshImportFrameAt(mesh, 0) === 0);
  check("mesh frame_at 0.1 s -> 2", meshImportFrameAt(mesh, 0.1) === 2);
  check("mesh frame_at 0.5 s loops to 0", meshImportFrameAt(mesh, 0.5) === 0);
  check("mesh frame_at once holds frame 3", meshImportFrameAt(meshFlow({ playback_mode: "once" }), 0.5) === 3);
  const ping = meshFlow({ playback_mode: "ping_pong" });
  check("mesh frame_at ping-pong 0.2 s -> 2", meshImportFrameAt(ping, 0.2) === 2);
  check("mesh frame_at ping-pong 0.25 s -> 0", meshImportFrameAt(ping, 0.25) === 0);
  const fast = meshFlow({ playback_mode: "ping_pong", playback_rate: 2, playback_offset: 0.05 });
  check("mesh frame_at rate 2 offset 0.05 at 0.05 s -> 0", meshImportFrameAt(fast, 0.05) === 0);
  check("mesh frame_at rate 2 offset 0.05 at 0.15 s -> 2", meshImportFrameAt(fast, 0.15) === 2);
  check("mesh paused holds frame 0", meshImportFrameAt(meshFlow({ playback_enabled: false }), 1.0) === 0);

  const pulse = { ...mesh, path: "assets/meshes/anim/pulse.obj" };
  check("mesh frame_path index 0", meshImportFramePath(pulse, 0) === "assets/meshes/anim/pulse_0000.obj", meshImportFramePath(pulse, 0));
  check("mesh frame_path index 3", meshImportFramePath(pulse, 3) === "assets/meshes/anim/pulse_0003.obj", meshImportFramePath(pulse, 3));
  const tokenMesh = { ...mesh, first_frame: 10, path: "assets/meshes/anim/frame_{frame}.obj" };
  check("mesh frame_path token first_frame 10 index 2", meshImportFramePath(tokenMesh, 2) === "assets/meshes/anim/frame_0012.obj", meshImportFramePath(tokenMesh, 2));

  const meshNode = { id: 1, type: "mesh_import", mesh: { path: "assets/meshes/anim/pulse.obj" }, ...mesh };
  const meshAt3 = importNodeValue(meshNode, 3, 24);
  check("mesh_import evaluated at frame 3 24 fps", meshAt3 && meshAt3.frame === 3 && meshAt3.path === "assets/meshes/anim/pulse_0003.obj", JSON.stringify(meshAt3));
  check("mesh_import is evaluated", isEvaluatedNode(meshNode));
  check("mesh_import static mesh keeps base path", meshImportFramePath({ ...mesh, animation_frames: 1, path: "one.obj" }, 0) === "one.obj");

  const vdb = vdbFlow();
  function vdbFlow(extra = {}) {
    return { path: "shots/fireball_0002.vdb", sequence: true, first_frame: 2, last_frame: 4, frame_padding: 4, playback: "loop", ...extra };
  }
  check("vdb sequence_count 2..4 -> 3", vdbImportSequenceCount(vdb) === 3);
  check("vdb frame_path 2", vdbImportFramePath(vdb, 2) === "shots/fireball_0002.vdb", vdbImportFramePath(vdb, 2));
  check("vdb frame_path 4", vdbImportFramePath(vdb, 4) === "shots/fireball_0004.vdb", vdbImportFramePath(vdb, 4));
  check("vdb path_at timeline 3", JSON.stringify(vdbImportPathAt(vdb, 3)) === JSON.stringify({ frame: 3, path: "shots/fireball_0003.vdb" }), JSON.stringify(vdbImportPathAt(vdb, 3)));
  check("vdb frame_at before start holds 2", vdbImportFrameAt(vdb, 0) === 2);
  check("vdb frame_at 2,3,4 -> 2,3,4", [2, 3, 4].every((f) => vdbImportFrameAt(vdb, f) === f));
  check("vdb frame_at loops 5 -> 2 and 7 -> 4", vdbImportFrameAt(vdb, 5) === 2 && vdbImportFrameAt(vdb, 7) === 4);
  const onceVdb = vdbFlow({ playback: "once" });
  check("vdb once holds first before start and last after", vdbImportFrameAt(onceVdb, 1) === 2 && vdbImportFrameAt(onceVdb, 9) === 4);
  const onceZero = vdbFlow({ playback: "once", first_frame: 0, last_frame: 2 });
  check("vdb once 0..2 -> 0,1,2,2", [0, 1,2,9].map((f) => vdbImportFrameAt(onceZero, f)).join(",") === "0,1,2,2");
  const pingVdb = vdbFlow({ playback: "ping_pong", first_frame: 0, last_frame: 2 });
  check("vdb ping-pong 0..6 -> 0,1,2,1,0,1,2", [0,1,2,3,4,5,6].map((f) => vdbImportFrameAt(pingVdb, f)).join(",") === "0,1,2,1,0,1,2");
  const tokenVdb = vdbFlow({ path: "shots/fireball_{frame}.vdb" });
  check("vdb token path 12", vdbImportFramePath(tokenVdb, 12) === "shots/fireball_0012.vdb", vdbImportFramePath(tokenVdb, 12));
  const plainVdb = vdbFlow({ path: "shots/plume.vdb" });
  check("vdb plain path gets frame suffix", vdbImportFramePath(plainVdb, 12) === "shots/plume_0012.vdb", vdbImportFramePath(plainVdb, 12));
  check("vdb static file ignores frame", vdbImportFramePath({ ...plainVdb, sequence: false }, 12) === "shots/plume.vdb");
  const vdbNode = { id: 2, type: "vdb_import", ...vdb };
  const vdbAt5 = importNodeValue(vdbNode, 5, 24);
  check("vdb_import evaluated timeline 5 -> frame 2", vdbAt5 && vdbAt5.frame === 2 && vdbAt5.path === "shots/fireball_0002.vdb", JSON.stringify(vdbAt5));
  check("vdb_import is evaluated", isEvaluatedNode(vdbNode));

  const importNode = {
    id: 3, type: "import", use_mesh: true, use_volume: true,
    mesh: { path: "assets/meshes/anim/pulse.obj" }, ...mesh,
    volume: vdb,
  };
  const both = importNodeValue(importNode, 3, 24);
  check("import evaluates mesh and VDB halves at frame 3", both && both.mesh.frame === 3 && both.mesh.path === "assets/meshes/anim/pulse_0003.obj" && both.volume.frame === 3 && both.volume.path === "shots/fireball_0003.vdb", JSON.stringify(both));
  check("import is evaluated", isEvaluatedNode(importNode));

  // ---- v0.69.0 camera and MIDI file readers (desktop fixtures) ----------
  const camera = { id: 4, type: "camera_import", path: "cam.json", position: [2, 1, 2], target: [0, 0, 0], field_of_view: 45 };
  const midi = { id: 5, type: "midi_import", path: "notes.mid", tempo: 120 };
  check("camera_import has no saved playback value; local file load is separate", !isEvaluatedNode(camera) && importNodeValue(camera, 0, 60) === null);
  check("midi_import has no saved playback value; local file load is separate", !isEvaluatedNode(midi) && importNodeValue(midi, 0, 60) === null);

  const shot = parseCameraFile('{"position":[1.0,2.0,3.0],"target":[0.0,0.5,0.0],"fov":35.0}', "shot.json");
  check("camera JSON reads position, target and fov 35", near(shot.field_of_view, 35) && near(shot.position[2], 3) && near(shot.target[1], 0.5), JSON.stringify(shot));
  check("camera JSON accepts field_of_view alias", near(parseCameraFile('{"position":[1,2,3],"target":[0,0,0],"field_of_view":50}', "a.json").field_of_view, 50));
  check("camera JSON accepts fov_degrees alias", near(parseCameraFile('{"position":[1,2,3],"target":[0,0,0],"fov_degrees":60}', "a.json").field_of_view, 60));
  let cameraErr = "";
  try { parseCameraFile('{"position":[1,2,3],"target":[0,0,0],"fov":400}', "shot.json"); } catch (err) { cameraErr = String(err.message || err); }
  check("camera JSON refuses fov 400 with file name and field of view", /shot\.json/.test(cameraErr) && /field of view/.test(cameraErr), cameraErr);
  cameraErr = "";
  try { parseCameraFile("not json", "broken.json"); } catch (err) { cameraErr = String(err.message || err); }
  check("camera JSON refuses malformed text with file name", /broken\.json/.test(cameraErr) && /not valid JSON/.test(cameraErr), cameraErr);
  cameraErr = "";
  try { parseCameraFile('{"position":[1,2],"target":[0,0,0],"fov":45}', "short.json"); } catch (err) { cameraErr = String(err.message || err); }
  check("camera JSON refuses a short position array", /short\.json/.test(cameraErr) && /position/.test(cameraErr), cameraErr);

  // camera aim and orbit_direction round trip (Rust camera.rs fixtures).
  for (const dir of [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0], [0.3, 0.5, -0.4]]) {
    const [yaw, pitch] = cameraAim(dir);
    const back = cameraOrbitDirection(yaw, pitch);
    const len = Math.hypot(dir[0], dir[1], dir[2]);
    const want = dir.map((v) => v / len);
    check(`camera aim round trip ${dir.join(",")}`, Math.hypot(back[0] - want[0], back[1] - want[1], back[2] - want[2]) < 1e-4, `${back.map((v) => v.toFixed(4))} vs ${want.map((v) => v.toFixed(4))}`);
  }
  const pose = cameraShotPose(shot);
  check("camera shot pose gives zoom 3.5 / |BASE_EYE| and fov 35", pose && near(pose.zoom, 3.5 / Math.hypot(0.85, 0.55, 1.05)) && near(pose.field_of_view, 35), pose ? `yaw ${pose.yaw.toFixed(5)} pitch ${pose.pitch.toFixed(5)} zoom ${pose.zoom.toFixed(5)}` : "null");

  function midiVlq(value) {
    const bytes = [value & 0x7f];
    value >>= 7;
    while (value > 0) { bytes.unshift((value & 0x7f) | 0x80); value >>= 7; }
    return bytes;
  }
  function sampleMidi() {
    const track = [0x00, 0xff, 0x03, 0x05, ...Array.from(new TextEncoder().encode("Drums")), 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20];
    for (let beat = 0; beat < 4; beat++) {
      track.push(...midiVlq(beat === 0 ? 0 : 420), 0x99, 0x24, 0x64, ...midiVlq(60), 0x89, 0x24, 0x00);
    }
    track.push(0x00, 0xff, 0x2f, 0x00);
    const head = [0x4d, 0x54, 0x68, 0x64, 0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xe0];
    const chunk = [0x4d, 0x54, 0x72, 0x6b, (track.length >>> 24) & 0xff, (track.length >>> 16) & 0xff, (track.length >>> 8) & 0xff, track.length & 0xff];
    return new Uint8Array([...head, ...chunk, ...track]);
  }
  const midiLoaded = parseMidiFile(sampleMidi(), "drums.mid");
  check("MIDI binary reads tempo 120, Drums track and 4 notes", near(midiLoaded.tempo, 120) && midiLoaded.tracks.length === 1 && midiLoaded.tracks[0] === "Drums" && midiLoaded.notes.length === 4, JSON.stringify({ tempo: midiLoaded.tempo, tracks: midiLoaded.tracks, notes: midiLoaded.notes.length }));
  const n0 = midiLoaded.notes[0];
  check("MIDI first note is channel 9 pitch 36 velocity 100/127 at 0 s", n0.channel === 9 && n0.note === 36 && near(n0.velocity, 100 / 127) && near(n0.time, 0) && near(n0.length, 0.0625), JSON.stringify(n0));
  check("MIDI notes land at 0.5, 1.0 and 1.5 s", near(midiLoaded.notes[1].time, 0.5) && near(midiLoaded.notes[2].time, 1.0) && near(midiLoaded.notes[3].time, 1.5), midiLoaded.notes.map((n) => n.time).join(","));
  check("MIDI velocity at frame 36 at 24 fps is 100/127 and frame 30 is 0", near(midiVelocityAt(midiLoaded, 9, 36, 24), 100 / 127) && midiVelocityAt(midiLoaded, 9, 30, 24) === 0, `${midiVelocityAt(midiLoaded, 9, 36, 24)} / ${midiVelocityAt(midiLoaded, 9, 30, 24)}`);
  check("MIDI route value 0.2 + (100/127) * 3.0 = 2.562205", near(midiRouteValue(midiLoaded, { channel: 9, gain: 3.0, offset: 0.2 }, 36, 24), 0.2 + (100 / 127) * 3.0), String(midiRouteValue(midiLoaded, { channel: 9, gain: 3.0, offset: 0.2 }, 36, 24)));
  const jsonMidi = parseMidiFile(new TextEncoder().encode(JSON.stringify([{ time: 1.5, channel: 9, note: 36, velocity: 0.8 }])), "notes.json");
  check("MIDI JSON note list takes tempo 120 and default 0.12 s length", jsonMidi.tempo === 120 && jsonMidi.tracks.length === 0 && jsonMidi.notes.length === 1 && near(jsonMidi.notes[0].time, 1.5) && near(jsonMidi.notes[0].length, 0.12), JSON.stringify(jsonMidi));
  let midiErr = "";
  try { parseMidiFile(new Uint8Array([0, 1, 2]), "broken.mid"); } catch (err) { midiErr = String(err.message || err); }
  check("MIDI binary refuses non-MThd bytes with file name", /MIDI broken\.mid/.test(midiErr) && /MThd/.test(midiErr), midiErr);
  midiErr = "";
  try { parseMidiFile(new Uint8Array([0x4d, 0x54, 0x68, 0x64, 0, 0, 0, 6, 0, 1, 0, 1, 0xe7, 0x28]), "smpte.mid"); } catch (err) { midiErr = String(err.message || err); }
  check("MIDI binary refuses SMPTE timing", /SMPTE timing is not read/.test(midiErr), midiErr);
  midiErr = "";
  try { parseMidiFile(new TextEncoder().encode("[{\"time\":-1,\"channel\":9,\"note\":36,\"velocity\":0.8}]"), "bad.json"); } catch (err) { midiErr = String(err.message || err); }
  check("MIDI JSON note list refuses a note before zero seconds", /before zero seconds/.test(midiErr), midiErr);
  midiErr = "";
  try { parseMidiFile(new TextEncoder().encode("not json"), "bad.json"); } catch (err) { midiErr = String(err.message || err); }
  check("MIDI JSON note list refuses malformed text", /note list bad\.json is not valid JSON/.test(midiErr), midiErr);
}

// ---- v0.69.0: volume processing node kinds ------------------------------
{
  // Merge RemapParams::sample fixtures.
  check("remap default sample 0.51 -> 0.5", near(volumeRemapSample({ low: 0.02, high: 1.0, curve: 1.0, clamp: true }, 0.51), 0.5), String(volumeRemapSample({ low: 0.02, high: 1.0, curve: 1.0, clamp: true }, 0.51)));
  check("remap curve 2 sample 0.51 -> 0.25", near(volumeRemapSample({ low: 0.02, high: 1.0, curve: 2.0, clamp: true }, 0.51), 0.25));
  check("remap open clamp sample 1.5 -> 1.510204", near(volumeRemapSample({ low: 0.02, high: 1.0, curve: 1.0, clamp: false }, 1.5), 1.510204));
  check("volume curve smooth at 0.5 -> 0.5", near(volumeCurveSample([0, 0.2, 0.8, 1], "smooth", 0.5), 0.5));

  // Split Volume Processing: Remap fixtures.
  const vr = { id: 1, type: "volume_remap", on: true, active: true, source: "smoke", source_range: [0, 2], target_range: [0.1, 1.5], interpolation: "smooth", remapping_curve: [0, 0.2, 0.8, 1], operator: "add_sub", masking_source: "none", masking_range: [0, 1] };
  check("volume_remap add_sub source 1 target 0.1 -> 0.9", near(volumeRemapTransform(vr, 1.0, 0.1, 0.0), 0.9), String(volumeRemapTransform(vr, 1.0, 0.1, 0.0)));
  const vrm = { ...vr, masking_source: "height", masking_range: [0.1, 0.9] };
  check("volume_remap masked height 0.5 -> 0.5", near(volumeRemapTransform(vrm, 1.0, 0.1, 0.5), 0.5), String(volumeRemapTransform(vrm, 1.0, 0.1, 0.5)));
  for (const [operator, want] of [["replace", 0.8], ["min", 0.1], ["max", 0.8], ["multiply", 0.08]]) {
    const got = volumeRemapTransform({ ...vr, operator }, 1.0, 0.1, 0.0);
    check(`volume_remap ${operator} -> ${want}`, near(got, want), String(got));
  }
  check("volume_remap inactive is off", volumeNodeValue({ id: 1, type: "volume_remap", on: true, active: false }).on === false);
  const vrPlan = volumeNodeValue({ ...vr, source: "noise", target: "all", operator: "add_sub", interpolation: "smooth", masking_source: "height" });
  check("volume_remap plan codes match desktop enums", vrPlan.on === true && vrPlan.source === 11 && vrPlan.target === 5 && vrPlan.operator === 1 && vrPlan.interpolation === 1 && vrPlan.masking === 7, JSON.stringify(vrPlan));

  // Transform slice mask and plan.
  const sliceNode = { id: 2, type: "volume_transform", slice_on: true, slice_offset: 0.2, slice_width: 0.3, slice_ramp: 1.5 };
  check("volume slice sample 0.35 -> 0.35355338", near(volumeSliceSample(sliceNode, 0.35), 0.35355338), String(volumeSliceSample(sliceNode, 0.35)));
  check("volume slice off -> 1", volumeSliceSample({ ...sliceNode, slice_on: false }, 0.35) === 1);
  const trPlan = volumeNodeValue({ id: 2, type: "volume_transform", on: true, position: [0.5, 0, 0], rotation: [0, 45, 0], scale: [1, 0, -0.0005], slice_on: true, slice_axis: "z" });
  check("volume_transform plan radians, safe scale and axis", trPlan.on === true && trPlan.xform_on === true && trPlan.slice_on === true && near(trPlan.rotation_rad[1], Math.PI / 4) && near(trPlan.scale[1], 0.001) && near(trPlan.scale[2], -0.001) && trPlan.slice_axis === 2, JSON.stringify(trPlan));
  check("volume_transform default is off", volumeNodeValue({ id: 2, type: "volume_transform" }).on === false);

  // Blend cell arithmetic from crates/openember-render/src/blend.rs.
  for (const [mode, want] of [["mix", 0.5], ["add", 0.6], ["max", 0.5], ["multiply", 0.38]]) {
    const got = volumeBlendCell(mode, 0.4, 0.8, 0.25);
    check(`volume blend cell ${mode} a=0.4 b=0.8 f=0.25 -> ${want}`, near(got, want), String(got));
  }
  const blendNode = { id: 3, type: "blend", on: true, mode: "multiply", factor: 0.75 };
  const blendWires = [{ from: { node: 1, pin: { kind: "volume", direction: "output" } }, to: { node: 3, pin: { kind: "volume", direction: "input" } } }, { from: { node: 2, pin: { kind: "simulation", direction: "output" } }, to: { node: 3, pin: { kind: "simulation", direction: "input" } } }];
  const blendPlan = volumeNodeValue(blendNode, { nodes: [blendNode], links: blendWires });
  check("blend plan is on only with both wires", blendPlan.on === true && blendPlan.mode === "multiply" && near(blendPlan.factor, 0.75) && blendPlan.smoke && blendPlan.temperature && blendPlan.age && volumeNodeValue(blendNode, { nodes: [blendNode], links: [] }).on === false, JSON.stringify(blendPlan));

  // Merged Blur, Remap, Transform plans.
  const blurPlan = volumeNodeValue({ id: 4, type: "blur", radius: 3, passes: 7 });
  check("blur plan clamps passes to 3", blurPlan.on === true && blurPlan.radius === 3 && blurPlan.passes === 3, JSON.stringify(blurPlan));
  check("blur radius 0 is off", volumeNodeValue({ id: 4, type: "blur", radius: 0, passes: 2 }).on === false);
  const remapPlan = volumeNodeValue({ id: 5, type: "remap" });
  check("remap plan defaults match desktop", remapPlan.on === true && remapPlan.low === 0.02 && remapPlan.high === 1 && remapPlan.curve === 1 && remapPlan.clamp === true, JSON.stringify(remapPlan));
  const trMerged = volumeNodeValue({ id: 6, type: "transform", position: [0.5, 0, 0], rotation: [0, 90, 0], scale: [1, 0, -0.0005] });
  check("merged transform plan radians and safe scale", trMerged.on === true && near(trMerged.rotation_rad[1], Math.PI / 2) && near(trMerged.scale[1], 0.001) && near(trMerged.scale[2], -0.001), JSON.stringify(trMerged));
  check("merged transform default is off", volumeNodeValue({ id: 6, type: "transform" }).on === false);

  // Split Volume Processing: Blur plan.
  const vbPlan = volumeNodeValue({ id: 7, type: "volume_blur", on: true, post_process: "sharpen", motion_blur_intensity: 0.8, smoke_style: "gaussian", temperature_style: "box", fuel_style: "none", flames_style: "gaussian", sharpen: [0, 0.2, 0, 0, 0], dilate: [0.1, 0.2, 0.3, 0.4, 0.5], dilate_softness: 0.2 });
  check("volume_blur sharpen plan matches desktop codes", vbPlan.on === true && vbPlan.mode === 2 && vbPlan.styles.join(",") === "2,1,0,2" && vbPlan.sharpen[1] === 0.2 && near(vbPlan.motion_blur_intensity, 0.8) && near(vbPlan.dilate_softness, 0.2), JSON.stringify(vbPlan));
  check("volume_blur default is off", volumeNodeValue({ id: 7, type: "volume_blur" }).on === false && volumeNodeValue({ id: 7, type: "volume_blur" }).mode === 0);

  // Split Volume Processing: Blend plan.
  const vblend = { id: 8, type: "volume_blend", on: true, mode: "add", factor: 0.4, blend_smoke: true, blend_temperature: true, blend_age: true };
  const vbWires = [{ from: { node: 1, pin: { kind: "volume", direction: "output" } }, to: { node: 8, pin: { kind: "volume", direction: "input" } } }, { from: { node: 2, pin: { kind: "simulation", direction: "output" } }, to: { node: 8, pin: { kind: "simulation", direction: "input" } } }];
  const vblendPlan = volumeNodeValue(vblend, { nodes: [vblend], links: vbWires });
  check("volume_blend plan on with wires, off without", vblendPlan.on === true && vblendPlan.mode === "add" && near(vblendPlan.factor, 0.4) && volumeNodeValue(vblend, { nodes: [vblend], links: [] }).on === false, JSON.stringify(vblendPlan));
  check("volume_blend all channels off is off", volumeNodeValue({ ...vblend, blend_smoke: false, blend_temperature: false, blend_age: false }, { nodes: [vblend], links: vbWires }).on === false);

  for (const type of ["blur", "remap", "transform", "blend", "volume_blur", "volume_remap", "volume_transform", "volume_blend"]) {
    const node = { id: 9, type };
    check(`${type} is an evaluated volume node`, isVolumeNode(type) && isEvaluatedNode(node) && volumeNodeValue(node) !== null);
  }
}

if (failed) { console.log(`node kinds check failed: ${failed}`); process.exit(1); }
console.log("node kinds check passed: mod_constant, oscillator, generic math, combine, time shift, import playback, volume processing plans, parameter wiring and colour graph kinds match the desktop fixtures");

// ---- v0.69.0 item 7: desktop light node kinds in the web volumetric list ----
{
  const graph = (nodes) => ({ nodes, links: [] });
  const volume = { id: 1, type: "volume_light", name: "Key volume", enabled: true, kind: "point", position: [0, 0.2, 0], color: [1, 0.5, 0.25], intensity: 3.0, falloff: 2.5, angle: 15, shadow_density: 0.75 };
  const point = { id: 2, type: "point_light", name: "Lamp", color: [1, 0.78, 0.52], intensity: 1.2, radius: 0.55, falloff: 2.0, position: [0.45, -0.30, 0.35] };
  const spot = { id: 3, type: "spot_light", name: "Cone", active: true, color: [1, 0.82, 0.58], intensity: 2.0, position: [0.9, 0.9, 0.9], direction_mode: 0, target: [0, 0, 0], cone_angle: 28, azimuth: -45, elevation: 45 };
  const dir = { id: 4, type: "directional_light", name: "Sun", color: [1, 0.96, 0.9], intensity: 1.05, azimuth: -52, elevation: 55 };
  const ambient = { id: 5, type: "ambient", name: "Fill", color: [0.66, 0.7, 0.78], intensity: 0.14 };
  const extra = { id: 6, type: "volume_light", name: "Extra", enabled: true, kind: "directional", position: [0, 0, 0], direction: [0, -1, 0], intensity: 1.5, color: [0.5, 0.6, 0.9], falloff: 2, angle: 0, shadow_density: 1 };
  check("all five desktop light node types are listed", webLightNodes(graph([volume, point, spot, dir, ambient])).length === 5 && WEB_VOLUME_LIGHT_LIMIT === 4, String(webLightNodes(graph([volume, point, spot, dir, ambient])).length));
  const dirVec = directionalLightDirection(dir);
  check("directional_light direction matches Rust azimuth -52 elevation 55", near(dirVec[0], -0.4519844) && near(dirVec[1], 0.81915204) && near(dirVec[2], 0.35312892), JSON.stringify(dirVec));
  const spotVec = spotLightDirection(spot);
  check("spot_light target direction matches Rust", near(spotVec[0], -0.57735027) && near(spotVec[1], -0.57735027) && near(spotVec[2], -0.57735027), JSON.stringify(spotVec));
  const spotAngles = spotLightDirection({ ...spot, direction_mode: 1, azimuth: -45, elevation: 45 });
  check("spot_light angle direction matches Rust azimuth -45 elevation 45", near(spotAngles[0], -0.5) && near(spotAngles[1], 0.70710678) && near(spotAngles[2], 0.5), JSON.stringify(spotAngles));
  const plan = webLightPlan(graph([volume, point, spot, dir, ambient, extra]), {});
  check("four desktop lights pack and the fifth is skipped by the four-light limit", plan.packed.length === 4 && plan.skipped === 1 && plan.totalOn === 5 && plan.packed[3].id === 4, `${plan.packed.length} packed, ${plan.skipped} skipped`);
  const [p0, p1, p2, p3] = plan.packed;
  check("volume_light packs with desktop point fields", p0.id === 1 && p0.directional === false && near(p0.falloff, 2.5) && near(p0.angle, 15) && near(p0.shadowDensity, 0.75), JSON.stringify(p0));
  check("point_light packs at desktop position/colour/intensity with radius reach 0.55", p1.id === 2 && p1.directional === false && near(p1.position[0], 0.45) && near(p1.position[1], -0.3) && near(p1.position[2], 0.35) && near(p1.intensity, 1.2) && near(p1.color[0], 1) && near(p1.falloff, 0.55), JSON.stringify(p1));
  check("spot_light packs as point cone at desktop position with dist direction and 28 deg angle", p2.id === 3 && p2.directional === false && near(p2.direction[0], -0.57735027) && near(p2.angle, 28) && near(p2.falloff, 1.5588457), JSON.stringify(p2));
  check("directional_light packs as directional beam with desktop direction", p3.id === 4 && p3.directional === true && near(p3.direction[0], -0.4519844) && near(p3.direction[1], 0.81915204) && near(p3.direction[2], 0.35312892) && near(p3.intensity, 1.05), JSON.stringify(p3));
  check("ambient is listed with the uniform-fill skipped reason and the fifth light with the limit reason", plan.skippedReasons.length === 2 && plan.skippedReasons[0].type === "ambient" && plan.skippedReasons[0].reason === "ambient" && /uniform fill/.test(plan.skippedReasons[0].message) && plan.skippedReasons[1].id === 6 && plan.skippedReasons[1].reason === "limit", JSON.stringify(plan.skippedReasons));
  const offPlan = webLightPlan(graph([volume, point, spot, dir, ambient, extra]), { 1: true });
  check("a Render Settings off switch removes a light and lets the skipped light pack", offPlan.packed.length === 4 && offPlan.packed[0].id === 2 && offPlan.packed[3].id === 6 && offPlan.skipped === 0 && offPlan.skippedReasons.length === 1 && offPlan.skippedReasons[0].type === "ambient", JSON.stringify(offPlan.packed.map((p) => p.id)));
  check("switched-off, inactive and zero-intensity lights do not pack", !lightIsOn({ ...spot, active: false }) && !lightIsOn({ ...volume, enabled: false }) && !lightIsOn({ ...point, intensity: 0 }) && !lightIsOn({ ...dir, intensity: -1 }) && lightIsOn(spot));
}

// ---- v0.70.0 item 7: volume processing chain applied to the field copy ----
{
  const res = 4, cells = res * res * res;
  const makePayload = (fill = [0.5, 1, 0.2]) => {
    const fields = new Float32Array(cells * 4), velocity = new Float32Array(cells * 4);
    for (let i = 0; i < cells; i++) { fields[i * 4] = fill[0]; fields[i * 4 + 1] = fill[1]; fields[i * 4 + 2] = fill[2]; }
    return { kind: "webgl2", res, cells, fields, velocity };
  };
  const flow = (from, to, kind) => ({ from: { node: from, pin: { kind, direction: "output" } }, to: { node: to, pin: { kind, direction: "input" } } });
  const sim = { id: 1, type: "simulation" }, blur = { id: 2, type: "blur", radius: 1, passes: 2 }, remap = { id: 3, type: "remap", low: 0.02, high: 1, curve: 1, clamp: true }, render = { id: 4, type: "render" };
  const wired = { nodes: [sim, blur, remap, render], links: [flow(1, 2, "simulation"), flow(2, 3, "volume"), flow(3, 4, "volume")] };
  const chain = volumeProcessingChain(wired);
  check("volume chain walks solver -> Blur -> Remap -> Render in order", chain.length === 2 && chain[0].id === 2 && chain[0].type === "blur" && chain[1].id === 3 && chain[1].type === "remap", JSON.stringify(chain.map((p) => [p.id, p.kind])));
  check("volume chain is empty when no processing node feeds Render", volumeProcessingChain({ nodes: [sim, render], links: [flow(1, 4, "simulation")] }).length === 0 && volumeProcessingChain({ nodes: [sim, remap, render], links: [flow(1, 3, "simulation")] }).length === 0);
  const raw = makePayload();
  const before = raw.fields.slice();
  const remapped = applyVolumeProcessingChain(raw, [volumeNodeValue(remap)], { time: 0 });
  check("remap pass maps density .5 -> .4897959 and leaves temperature/fuel alone", near(remapped.fields[0], 0.4897959232330322) && remapped.fields[1] === 1 && near(remapped.fields[2], 0.2), String(remapped.fields[0]));
  check("volume pass copies fields and never mutates the solver payload", raw.fields !== remapped.fields && raw.fields.every((v, i) => v === before[i]) && raw.fields[0] === 0.5);
  const again = applyVolumeProcessingChain(raw, [volumeNodeValue(remap)], { time: 0 });
  check("volume pass is deterministic for fixed inputs", again.fields.every((v, i) => v === remapped.fields[i]));
  const oversized = { res: 73, cells: 73 ** 3, fields: new Float32Array(73 ** 3 * 4), velocity: new Float32Array(73 ** 3 * 4) };
  const atLimit = { res: 72, cells: 72 ** 3, fields: new Float32Array(72 ** 3 * 4), velocity: new Float32Array(72 ** 3 * 4) };
  check("empty chain and oversized grid return the same payload, 72³ runs and 73³ skips", applyVolumeProcessingChain(raw, [], {}) === raw && applyVolumeProcessingChain(oversized, [volumeNodeValue(remap)], {}) === oversized && applyVolumeProcessingChain(atLimit, [volumeNodeValue(remap)], {}) !== atLimit && VOLUME_CPU_MAX_CELLS === 72 ** 3);
  const hotBlend = { id: 11, type: "volume_blend", on: true, mode: "mix", factor: 0, blend_smoke: true, blend_temperature: true, blend_age: true };
  const hotWires = { nodes: [sim, { id: 12, type: "emitter" }, hotBlend, render], links: [flow(1, 11, "volume"), flow(1, 11, "simulation"), flow(11, 4, "volume")] };
  const hotOut = applyVolumeProcessingChain(makePayload([0.5, 5, 0.2]), [volumeNodeValue(hotBlend, hotWires)], {});
  check("blend factor 0 preserves values above 4", near(hotOut.fields[1], 5, 1e-6), String(hotOut.fields[1]));
  const dBlur = { id: 13, type: "volume_blur", on: true, post_process: "dilate", sharpen: [0, 0, 0, 0, 0], styles: [1, 1, 1, 1], motion_blur_intensity: 1, dilate: [0.0001, 0, 0, 0, 0], dilate_softness: 0 };
  const dPlan = volumeNodeValue(dBlur);
  const dInput = makePayload([0, 0, 0]);
  dInput.fields[(2 + res * (0 + res * 0)) * 4] = 1;
  dInput.fields[(2 + res * (0 + res * 0)) * 4 + 2] = 1;
  const dOut = applyVolumeProcessingChain(dInput, [dPlan], {});
  const dZero = { ...dPlan, dilate: [0, 1, 0, 0, 0] };
  const zOut = applyVolumeProcessingChain(dInput, [dZero], {});
  check("dilate keeps zero density reach and uses the max neighbour for fuel", dPlan && dPlan.on === true && zOut.fields[(1 + res * (0 + res * 0)) * 4] === 0 && dOut.fields[(1 + res * (0 + res * 0)) * 4 + 2] === 1, `${zOut.fields[(1 + res * (0 + res * 0)) * 4]}, ${dOut.fields[(1 + res * (0 + res * 0)) * 4 + 2]}`);

  const tr = { id: 5, type: "transform", position: [0.5, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1] };
  const impulse = makePayload([0, 0, 0]);
  for (let i = 0; i < cells; i++) impulse.fields[i * 4] = i === 1 ? 2 : 0; // cell x=1,y=0,z=0
  const shifted = applyVolumeProcessingChain(impulse, [volumeNodeValue(tr)], {});
  let sum = 0, peakX = -1;
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const v = shifted.fields[(x + res * (y + res * z)) * 4]; sum += v; if (v > 0.2) peakX = x;
  }
  check("transform pass resamples density with inverse move (impulse sum kept, peak moves +x)", Math.abs(sum - 2) < 0.05 && peakX >= 2, `sum ${sum.toFixed(4)}, peakX ${peakX}`);
  check("transform pass does not mutate its input", impulse.fields[1 * 4] === 2);

  const vremap = { id: 6, type: "volume_remap", on: true, active: true, source: "smoke", source_range: [0, 2], target_range: [0.1, 1.5], interpolation: "linear", remapping_curve: [0, 1 / 3, 2 / 3, 1], operator: "multiply", masking_source: "none", masking_range: [0, 1] };
  const vrOut = applyVolumeProcessingChain(makePayload(), [volumeNodeValue(vremap)], {});
  check("volume_remap multiply source 1 target 0.1 multiplier .45 -> density .225", near(vrOut.fields[0], 0.225, 1e-4) && vrOut.fields[1] === 1, String(vrOut.fields[0]));

  const vblend = { id: 7, type: "volume_blend", on: true, mode: "multiply", factor: 0.25, blend_smoke: true, blend_temperature: true, blend_age: true };
  const vbWires = { nodes: [sim, { id: 8, type: "emitter" }, vblend, render], links: [flow(1, 7, "volume"), flow(1, 7, "simulation"), flow(7, 4, "volume")] };
  const vbPlan = volumeNodeValue(vblend, vbWires);
  const vbOut = applyVolumeProcessingChain(makePayload([0.4, 0.8, 0.2]), [vbPlan], {});
  check("volume_blend multiply factor .25 mixes current .4 with processed .4 -> .34 and .8 -> .76", vbPlan && vbPlan.on === true && near(vbOut.fields[0], 0.34, 1e-4) && near(vbOut.fields[1], 0.76, 1e-4), `${vbOut.fields[0]}, ${vbOut.fields[1]}`);

  // v0.71.0 item 4: an upstream Volume Remap scales density .5 -> .225 and
  // temperature .8 -> .36 (multiplier .45). The Blend then multiplies .25
  // toward the processed volume instead of the raw solver snapshot:
  //   old (raw second):      den .225 + (.225*.5  - .225)*.25 = .196875
  //                           tmp .36  + (.36*.8   - .36)*.25  = .342
  //   new (processed second): den .225 + (.225*.225 - .225)*.25 = .18140625
  //                           tmp .36  + (.36*.36   - .36)*.25  = .3024
  const upstreamScale = { id: 14, type: "volume_remap", on: true, active: true, source: "smoke", target: "all", operator: "multiply", source_range: [0, 2], target_range: [0.1, 1.5], interpolation: "linear", remapping_curve: [0, 1 / 3, 2 / 3, 1], masking_source: "none", masking_range: [0, 1] };
  const downstreamBlend = { id: 15, type: "volume_blend", on: true, mode: "multiply", factor: 0.25, blend_smoke: true, blend_temperature: true, blend_age: true };
  const blendWires = { nodes: [sim, { id: 16, type: "emitter" }, upstreamScale, downstreamBlend, render], links: [flow(1, 15, "volume"), flow(1, 15, "simulation"), flow(15, 4, "volume")] };
  const blendPlans = [volumeNodeValue(upstreamScale), volumeNodeValue(downstreamBlend, blendWires)];
  const blendPayload = makePayload([0.5, 0.8, 0.2]);
  const blendOut = applyVolumeProcessingChain(blendPayload, blendPlans, {});
  const blendBeforeDen = volumeBlendCell("multiply", 0.225, 0.5, 0.25);
  const blendBeforeTmp = volumeBlendCell("multiply", 0.36, 0.8, 0.25);
  check("v0.71.0 blend uses processed volume: density .196875 -> .18140625, temperature .342 -> .3024", blendPlans[0].on === true && blendPlans[1].on === true && near(blendOut.fields[0], 0.18140625, 1e-4) && near(blendOut.fields[1], 0.3024, 1e-4) && near(blendBeforeDen, 0.196875, 1e-4) && near(blendBeforeTmp, 0.342, 1e-4), `before den ${blendBeforeDen.toFixed(6)} tmp ${blendBeforeTmp.toFixed(6)}; after den ${blendOut.fields[0].toFixed(8)} tmp ${blendOut.fields[1].toFixed(4)}`);
  check("v0.71.0 blend uses processed volume: fuel stays the processed .09 and input payload is unchanged", near(blendOut.fields[2], 0.09, 1e-4) && near(blendPayload.fields[0], 0.5) && near(blendPayload.fields[1], 0.8), `${blendOut.fields[2]}, ${blendPayload.fields[0]}, ${blendPayload.fields[1]}`);

  // Default mix and max blend the processed volume with itself (the second
  // operand is the processed volume at the Blend step), so they keep the
  // upstream result; multiply and add still change it.
  const blendModeOut = (mode, factor, id) => {
    const node = { ...downstreamBlend, id, mode, factor };
    const wires = { nodes: [sim, { id: 17, type: "emitter" }, upstreamScale, node, render], links: [flow(1, id, "volume"), flow(1, id, "simulation"), flow(id, 4, "volume")] };
    return applyVolumeProcessingChain(makePayload([0.5, 0.8, 0.2]), [volumeNodeValue(upstreamScale), volumeNodeValue(node, wires)], {});
  };
  const mixOut = blendModeOut("mix", 0.5, 18);
  const maxOut = blendModeOut("max", 1.0, 19);
  check("v0.71.0 blend mix after upstream keeps the processed result .225 / .36 (self-blend)", near(mixOut.fields[0], 0.225, 1e-4) && near(mixOut.fields[1], 0.36, 1e-4), `${mixOut.fields[0]}, ${mixOut.fields[1]}`);
  check("v0.71.0 blend max after upstream keeps the processed result .225 / .36 (self-blend)", near(maxOut.fields[0], 0.225, 1e-4) && near(maxOut.fields[1], 0.36, 1e-4), `${maxOut.fields[0]}, ${maxOut.fields[1]}`);

  const vblur = { id: 9, type: "volume_blur", on: true, post_process: "sharpen", sharpen: [0.5, 0, 0, 0, 0], styles: [1, 1, 1, 1], motion_blur_intensity: 0.5, dilate: [0, 0, 0, 0, 0], dilate_softness: 0 };
  const grad = makePayload([0, 0, 0]);
  for (let i = 0; i < cells; i++) grad.fields[i * 4] = (i % res) * 0.25;
  const vb = applyVolumeProcessingChain(grad, [volumeNodeValue(vblur)], {});
  check("volume_blur sharpen changes a density gradient and stays non-negative", vb.fields[0] >= 0 && Array.from(vb.fields).some((v, i) => i % 4 === 0 && Math.abs(v - grad.fields[i]) > 1e-3));

  const vt = { id: 10, type: "volume_transform", on: true, position: [0, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1], slice_on: true, slice_offset: 0.5, slice_width: 0.5, slice_ramp: 1, slice_axis: "x" };
  const vtOut = applyVolumeProcessingChain(makePayload([0.5, 1, 0.2]), [volumeNodeValue(vt)], {});
  const sliceCell = (x) => vtOut.fields[(x + res * (0 + res * 0)) * 4];
  check("volume_transform slice mask crops X cells 0-1 to zero and ramps cells 2-3", sliceCell(0) === 0 && sliceCell(1) === 0 && near(sliceCell(2), 0.125, 1e-4) && near(sliceCell(3), 0.375, 1e-4), `${sliceCell(0)},${sliceCell(1)},${sliceCell(2)},${sliceCell(3)}`);

  // v0.71.0 item 3: the Volume Remap Vorticity source is the desktop pressure
  // magnitude (ModSource::Vorticity, vp_source code 6 = abs(pressure_volume.r)),
  // read from raw pressure in velocity alpha. With
  // pressure .25, source range 0..0.5 maps to normalized .5, curve .5 and
  // target range .5..2.5 gives multiplier 1.5, so density .5 -> .75. The old
  // zero pressure returned multiplier .5 -> density .25.
  const pressureRemap = { id: 11, type: "volume_remap", on: true, active: true, source: "vorticity", source_range: [0, 0.5], target_range: [0.5, 2.5], interpolation: "linear", remapping_curve: [0, 1 / 3, 2 / 3, 1], operator: "multiply", masking_source: "none", masking_range: [0, 1], target: "smoke" };
  const pressurePayload = makePayload([0.5, 1, 0.2]);
  pressurePayload.pressureScale = 0.25;
  for (let i = 0; i < cells; i++) pressurePayload.velocity[i * 4 + 3] = (i % 2 === 0 ? 0.25 : -0.25);
  const pressureRawDensity = pressurePayload.fields[0];
  const pressureOut = applyVolumeProcessingChain(pressurePayload, [volumeNodeValue(pressureRemap)], {});
  const pressureDensityAt = (x, y, z) => pressureOut.fields[(x + res * (y + res * z)) * 4];
  check("volume_remap Vorticity (pressure) source reads raw velocity-alpha pressure: density .5 -> .75 and temp stays 1", near(pressureDensityAt(0, 0, 0), 0.75, 1e-4) && near(pressureDensityAt(1, 0, 0), 0.75, 1e-4) && near(pressureOut.fields[1], 1, 1e-4), `${pressureDensityAt(0, 0, 0)}, ${pressureOut.fields[1]}`);
  check("volume_remap pressure pass leaves its input unchanged and keeps packed velocity", pressurePayload.fields[0] === pressureRawDensity && near(pressureRawDensity, 0.5, 1e-6) && pressureOut.velocity === pressurePayload.velocity && near(pressureOut.velocity[3], 0.25, 1e-6), `${pressurePayload.fields[0]}, ${pressureOut.velocity[3]}`);
  const rawPressurePayload = { kind: "webgl1", res, cells, density: new Float32Array(cells).fill(0.5), temperature: new Float32Array(cells).fill(1), fuel: new Float32Array(cells).fill(0.2), velocity: new Float32Array(cells * 3) };
  const rawPressureOut = applyVolumeProcessingChain(rawPressurePayload, [volumeNodeValue(pressureRemap)], {});
  check("volume_remap Vorticity (pressure) source is 0 on the raw WebGL 1 path: density .5 -> .25", near(rawPressureOut.density[0], 0.25, 1e-4), String(rawPressureOut.density[0]));

  // v0.72.0 item 5: smoke age in the packed alpha channel and the raw field
  // travels through the volume chain like density and temperature.
  const agePack = makePayload([0.5, 1, 0.2]);
  for (let i = 0; i < cells; i++) agePack.fields[i * 4 + 3] = 0.75;
  const ageRemap = applyVolumeProcessingChain(agePack, [volumeNodeValue(upstreamScale)], {});
  check("volume_remap target all scales smoke age .75 -> .3375 with density .5 -> .225", near(ageRemap.fields[3], 0.3375, 1e-4) && near(ageRemap.fields[0], 0.225, 1e-4), `${ageRemap.fields[3]}, ${ageRemap.fields[0]}`);
  const ageBlend = { id: 21, type: "volume_blend", on: true, mode: "add", factor: 0.4, blend_smoke: true, blend_temperature: true, blend_age: true };
  const ageWires = { nodes: [sim, { id: 22, type: "emitter" }, ageBlend, render], links: [flow(1, 21, "volume"), flow(1, 21, "simulation"), flow(21, 4, "volume")] };
  const ageBlendOut = applyVolumeProcessingChain(agePack, [volumeNodeValue(ageBlend, ageWires)], {});
  check("volume_blend add factor .4 raises smoke age .75 -> 1.05 (desktop bound 120) while smoke stays .5 -> .7", near(ageBlendOut.fields[3], 1.05, 1e-4) && near(ageBlendOut.fields[0], 0.7, 1e-4), `${ageBlendOut.fields[3]}, ${ageBlendOut.fields[0]}`);
  const ageSlice = { id: 23, type: "volume_transform", on: true, slice_on: true, slice_axis: "x", slice_offset: 0.5, slice_width: 0.5, slice_ramp: 0.5, position: [0, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1] };
  const ageSliceOut = applyVolumeProcessingChain(agePack, [volumeNodeValue(ageSlice)], {});
  check("volume_transform slice mask keeps smoke age inside the mask and zero outside", near(ageSliceOut.fields[(3 + res * res * 0) * 4 + 3], 0.6495190262794495, 1e-5) && ageSliceOut.fields[(0 + res * res * 0) * 4 + 3] === 0, `${ageSliceOut.fields[(3 + res * res * 0) * 4 + 3]}, ${ageSliceOut.fields[0 * 4 + 3]}`);
  const rawAgePayload = { kind: "webgl1", res, cells, density: new Float32Array(cells).fill(0.5), temperature: new Float32Array(cells).fill(1), fuel: new Float32Array(cells).fill(0.2), age: new Float32Array(cells).fill(0.75), velocity: new Float32Array(cells * 3) };
  const rawAgeOut = applyVolumeProcessingChain(rawAgePayload, [volumeNodeValue(upstreamScale)], {});
  check("raw WebGL 1 volume pass carries smoke age .75 -> .3375", near(rawAgeOut.age[0], 0.3375, 1e-4) && near(rawAgeOut.density[0], 0.225, 1e-4), `${rawAgeOut.age[0]}, ${rawAgeOut.density[0]}`);
  // v0.72.0 item 4: Volume Transform moves velocity with the scalar fields.
  // Rotation +90 about Y maps an output point (px, py, pz) to source (-pz, py, px),
  // so a test field with vx = cell x index gives output vx [3, 2, 1, 0] along Z.
  const velPayload = makePayload([0.5, 1, 0.2]);
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) {
    const i = x + res * (y + res * z);
    velPayload.velocity[i * 4] = x;
    velPayload.velocity[i * 4 + 3] = 0.1 + i;
  }
  const velInput = velPayload.velocity.slice();
  const vtVelPlan = volumeNodeValue({ id: 21, type: "volume_transform", on: true, position: [0, 0, 0], rotation: [0, 90, 0], scale: [1, 1, 1], slice_on: false });
  const vtVelOut = applyVolumeProcessingChain(velPayload, [vtVelPlan], {});
  const velAt = (x, y, z, c = 0) => vtVelOut.velocity[(x + res * (y + res * z)) * 4 + c];
  check("volume_transform rotates velocity sampling like density: vx along Z is 3,2,1,0",
    near(velAt(0, 0, 0), 3) && near(velAt(1, 2, 1), 2) && near(velAt(3, 0, 2), 1) && near(velAt(2, 1, 3), 0),
    `${velAt(0, 0, 0)}, ${velAt(1, 2, 1)}, ${velAt(3, 0, 2)}, ${velAt(2, 1, 3)}`);
  check("volume_transform keeps raw pressure alpha on the raw grid and leaves its input velocity untouched",
    near(velAt(1, 2, 1, 3), 0.1 + (1 + res * (2 + res * 1))) && near(velPayload.velocity[0], velInput[0]) && near(velPayload.velocity[3], velInput[3]) && vtVelOut.velocity !== velPayload.velocity,
    `${velAt(1, 2, 1, 3)} vs ${0.1 + (1 + res * (2 + res * 1))}`);
  const rawVelPayload = { kind: "webgl1", res, cells, density: new Float32Array(cells).fill(0.5), temperature: new Float32Array(cells).fill(1), fuel: new Float32Array(cells).fill(0.2), velocity: new Float32Array(cells * 3) };
  for (let z = 0; z < res; z++) for (let y = 0; y < res; y++) for (let x = 0; x < res; x++) rawVelPayload.velocity[(x + res * (y + res * z)) * 3] = x;
  const rawVelOut = applyVolumeProcessingChain(rawVelPayload, [vtVelPlan], {});
  const rawVelAt = (x, y, z) => rawVelOut.velocity[(x + res * (y + res * z)) * 3];
  check("volume_transform rotates raw WebGL 1 velocity with stride 3: vx along Z is 3,2,1,0",
    near(rawVelAt(0, 0, 0), 3) && near(rawVelAt(0, 0, 1), 2) && near(rawVelAt(0, 0, 2), 1) && near(rawVelAt(0, 0, 3), 0),
    `${rawVelAt(0, 0, 0)}, ${rawVelAt(0, 0, 1)}, ${rawVelAt(0, 0, 2)}, ${rawVelAt(0, 0, 3)}`);
  const sliceOnlyPlan = volumeNodeValue({ id: 22, type: "volume_transform", on: true, position: [0, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1], slice_on: true, slice_offset: 0.5, slice_width: 0.5, slice_ramp: 1, slice_axis: "x" });
  const sliceInput = makePayload([0.5, 1, 0.2]);
  for (let i = 0; i < cells; i++) {
    sliceInput.velocity[i * 4] = (i % 9) + 1;
    sliceInput.velocity[i * 4 + 1] = -((i % 5) + 1);
    sliceInput.velocity[i * 4 + 2] = 0.25;
  }
  const sliceSnapshot = sliceInput.velocity.slice();
  const sliceOnly = applyVolumeProcessingChain(sliceInput, [sliceOnlyPlan], {});
  check("volume_transform slice-only pass leaves velocity untouched",
    sliceOnly.velocity.length === cells * 4 && sliceOnly.velocity.every((v, i) => v === sliceSnapshot[i]) && sliceOnly.velocity.some((v) => v !== 0),
    `${sliceOnly.velocity.length} values, first ${sliceOnly.velocity[0]}, input ${sliceSnapshot[0]}`);
  check("mesh rotation schema default is zero and has X/Y/Z rows",
    JSON.stringify(NODE_SCHEMAS.import.defaults.mesh.rotation) === "[0,0,0]" && JSON.stringify(NODE_SCHEMAS.mesh_import.defaults.mesh.rotation) === "[0,0,0]" && NODE_SCHEMAS.import.sections.some((sec) => sec.fields && sec.fields.some((f) => f.path === "mesh.rotation.0")),
    JSON.stringify(NODE_SCHEMAS.import.defaults.mesh.rotation));
}


// ---- v0.72.0 item 3: second Simulation solver and Blend second operand ----
{
  const g = {
    nodes: [
      { id: 1, type: "simulation" }, { id: 2, type: "emitter" },
      { id: 4, type: "simulation" }, { id: 6, type: "emitter" },
      { id: 7, type: "transform" },
      { id: 8, type: "blend", on: true, mode: "mix", factor: 0.5 },
      { id: 9, type: "render" },
    ],
    links: [
      { from: { node: 2, pin: { kind: "emitter", direction: "output" } }, to: { node: 1, pin: { kind: "emitter", direction: "input" } } },
      { from: { node: 6, pin: { kind: "emitter", direction: "output" } }, to: { node: 4, pin: { kind: "emitter", direction: "input" } } },
      { from: { node: 1, pin: { kind: "simulation", direction: "output" } }, to: { node: 7, pin: { kind: "simulation", direction: "input" } } },
      { from: { node: 7, pin: { kind: "volume", direction: "output" } }, to: { node: 8, pin: { kind: "volume", direction: "input" } } },
      { from: { node: 4, pin: { kind: "simulation", direction: "output" } }, to: { node: 8, pin: { kind: "simulation", direction: "input" } } },
      { from: { node: 8, pin: { kind: "volume", direction: "output" } }, to: { node: 9, pin: { kind: "volume", direction: "input" } } },
    ],
  };
  const project = { document: { graph: g } };
  const beforeOrder = g.nodes.map((n) => n.id).join(",");
  const second = secondSimulationNode(g);
  const secondJson = secondSimulationProject(project);
  const secondParsed = secondJson ? JSON.parse(secondJson) : null;
  const secondOrder = secondParsed ? secondParsed.document.graph.nodes.map((n) => n.id).join(",") : "";
  check("second Simulation helper picks the second Simulation node", second && second.id === 4, second ? String(second.id) : "none");
  check("second Simulation project puts the second Simulation first and leaves the input unchanged", secondOrder === "4,1,2,6,7,8,9" && g.nodes.map((n) => n.id).join(",") === beforeOrder && secondSimulationProject({ document: { graph: { nodes: [{ id: 1, type: "simulation" }], links: [] } } }) === null, secondOrder);
  const res = 4, cells = res * res * res;
  const make = (den, tmp) => { const fields = new Float32Array(cells * 4); for (let i = 0; i < cells; i++) { fields[i * 4] = den; fields[i * 4 + 1] = tmp; fields[i * 4 + 2] = 0.2; } return { kind: "webgl2", res, cells, fields, velocity: new Float32Array(cells * 4) }; };
  const plan = volumeNodeValue(g.nodes.find((n) => n.id === 8), g);
  const first = make(1, 2), secondPayload = make(3, 4);
  const mixed = applyVolumeProcessingChain(first, [plan], { second: secondPayload });
  const selfMixed = applyVolumeProcessingChain(make(1, 2), [plan], {});
  const maxPlan = volumeNodeValue({ id: 8, type: "blend", on: true, mode: "max", factor: 1.0 }, g);
  const maxed = applyVolumeProcessingChain(make(1, 2), [maxPlan], { second: secondPayload });
  check("Blend uses the second solver output as its second operand (mix 1,3 -> 2; temp 2,4 -> 3)", plan && plan.on && near(mixed.fields[0], 2, 1e-6) && near(mixed.fields[1], 3, 1e-6) && near(first.fields[0], 1, 1e-6), `${mixed.fields[0]}, ${mixed.fields[1]}`);
  check("Blend with one solver keeps the processed-self operand (mix 1,1 -> 1) and max with the second solver 1,3 -> 3", near(selfMixed.fields[0], 1, 1e-6) && near(selfMixed.fields[1], 2, 1e-6) && near(maxed.fields[0], 3, 1e-6), `${selfMixed.fields[0]}, ${selfMixed.fields[1]}, max ${maxed.fields[0]}`);
}

if (failed) { console.log(`node kinds check failed: ${failed}`); process.exit(1); }
console.log("node kinds check passed: mod_constant, oscillator, generic math, combine, time shift, import playback, volume processing plans and field passes, camera/MIDI file readers, parameter wiring, colour graph kinds and desktop light node mapping match the desktop fixtures");
