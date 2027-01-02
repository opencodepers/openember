// OpenEmber Web application.
//
// The page owns the project document (the same .ember JSON the desktop app
// writes), sends it to the WebAssembly engine for compiling and stepping, and
// draws the solver fields with the WebGL volume renderer. Every parameter row
// edits the project document and recompiles through the real Rust compiler.

import { icon } from "./icons.js";
import { loadEngine } from "./wasm.js";
import { VolumeRenderer, sixPointTerms } from "./renderer.js";
import { cameraLens, effectiveCamera, projectPoint } from "./camera.js";
import { WorkerRenderer } from "./render-client.js";
import { createSolverClient } from "./solver-client.js";
import { makeZip, encodeExrRgba, encodeExrLayers, encodeGif, srgbChannelToLinear, validateVdbHeader, fnv1a64Hex, particleFrameList, particleExpectedFiles, particleManifestPath, particleResumePlan, combineParticleFrames, rangeManifestPath, rangeFrameFileName, rangeExpectedFiles, rangeResumePlan, rangeManifest } from "./export-formats.js";
import { NODE_SCHEMAS, ADD_MENU_GROUPS, NODE_TYPE_LABELS } from "./node-schemas.js";
import { modulatorNodeValue, volumeNodeValue, isVolumeNode, importNodeValue, isEvaluatedNode, genericWrites, colourNodeValue, isColourNode, parseCameraFile, parseMidiFile, cameraShotPose, midiRuntimeBytes } from "./node-math.js";
import { hdrUrlFor, parseSkyHdr, parseSkyHdrStream } from "./sky-hdr.js";
import { webLightNodes, webLightPlan, lightIsOn, LIGHT_TYPE_LABELS, WEB_VOLUME_LIGHT_LIMIT } from "./light-list.js";
import { applyVolumeProcessingGraph, volumeProcessingChain, VOLUME_CPU_MAX_CELLS } from "./volume-processing.js";
import { secondSimulationProject } from "./second-solver.js";
import { PARTICLE_EXPORT_DEFAULTS, particleControlsFromNode, particleNodePatchFromControls } from "./particle-export.js";

const NODE_W = 156;
const NODE_H = 56;
const SHAPE_KINDS = ["box", "sphere", "cylinder", "cone", "torus", "plane", "capsule", "ring"];
const RESOLUTIONS = [24, 32, 40, 48, 56, 64, 72, 80, 96, 128, 256];
const ACCEPTED_RES = RESOLUTIONS;
const QUALITY_NAMES = ["auto", "low", "medium", "high"];
// Render settings parity with the desktop Render settings (v0.46.0): the same
// four tone maps and the AOV passes the CPU fields can show.
const TONEMAPS = ["aces", "linear", "reinhard", "filmic"];
const TONEMAP_LABELS = { aces: "ACES", linear: "Linear", reinhard: "Reinhard", filmic: "Filmic" };
// Desktop Render pass names in the desktop AOV order (docs/RENDER.md), with
// the legacy Fuel pass last. Values match `--aov` names in the CLI and manifest.
const AOVS = ["beauty", "emission", "density", "temperature", "velocity", "motion-vector", "depth", "normal", "shadow", "scattering", "fuel", "pressure", "six-point"];
const AOV_LABELS = { beauty: "Beauty", emission: "Emission", density: "Density", temperature: "Temperature", velocity: "Velocity", "motion-vector": "Motion Vector", depth: "Depth", normal: "Normal", shadow: "Shadow", scattering: "Scattering", fuel: "Fuel", pressure: "Pressure", "six-point": "Six Point" };
const AOV_MODES = { emission: 4, density: 1, temperature: 2, velocity: 3, "motion-vector": 8, depth: 5, normal: 7, shadow: 9, scattering: 10, fuel: 6, pressure: 12, "six-point": 13 };
const AOV_TABS = { beauty: 0, density: 1, temperature: 2, velocity: 3 };
const AOV_HINTS = {
  beauty: "Final lit image: scene, emission, smoke scattering, bloom, tone map and gamma.",
  emission: "Fuel-reaction weighted flame emission, before bloom and tone map.",
  density: "Smoke density along the view ray.",
  temperature: "Gas temperature as a blue-to-red ramp.",
  velocity: "Flow speed as a blue-to-red ramp.",
  "motion-vector": "Optical-depth weighted flow: red and green are X/Y biased to 0.5, blue is Z.",
  depth: "Front-to-back optical depth; bright means thicker smoke.",
  normal: "Optical-depth weighted density normal mapped from -1..1 to 0..1.",
  shadow: "Weighted light-ray transmittance: white is lit, black is shadowed.",
  scattering: "Lit smoke scattering without emission or background.",
  fuel: "Fuel reaction rate, white on black, like the desktop legacy Fuel pass.",
  pressure: "Last projection pressure field: grey with a warm positive and cool negative sign tint.",
  "six-point": "Volume shaded from six density probes around each sample, mapped to opposite pairs on red, green and blue.",
};
// Desktop solver facts measured in the same turn as this build (v0.48.0 solver
// performance pass). They are shown in the Status dialog and included in the
// hardware report; the web benchmark beside them is measured live by the page.
// Source and raw runs: docs/PERFORMANCE.md "Solver performance pass, v0.48.0".
const SOLVER_FACTS = {
  source: "docs/PERFORMANCE.md",
  measuredAt: "2026-12-27",
  host: "ca68ikfvwm",
  machine: "cloud VM, AMD Ryzen 7 3800X, 4 vCPU, 15 GiB RAM, Ubuntu 24.04, no hardware GPU",
  gpuBytesPerCell: { grid: 128, now: 88.0, before: 112.8 },
  gpuSolverMemory: {
    "512": { deviceBytes: 11806343168, deviceGb: 11.0, hostGb: 2.5, totalBytes: 14490697728, totalGb: 13.5 },
    "768": { deviceBytes: 39846408192, deviceGb: 37.11 },
  },
  cpu128: {
    steps: 3, substeps: 1, runs: 8,
    threads: {
      "1": { median: 173.06, min: 167.72, max: 183.55 },
      "2": { median: 101.47, min: 93.09, max: 124.43 },
      "4": { median: 74.94, min: 65.46, max: 157.35 },
    },
    speedup: { "2": 1.7, "4": 2.31 },
  },
};
const THEMES = ["dark", "light", "auto"];
// Parameters the timeline can key in the browser. The paths are the same
// .ember timeline paths the desktop inspector writes. Volume paths drive the
// solver and renderer; Emitter and Shape paths use the desktop's global
// per-parameter paths (``emitter.fuel``, ``shape.scale``...), so one key drives
// that parameter on every Emitter or Shape node in the scene.
const TIMELINE_VOLUME_PARAMS = [
  { path: "render.exposure", label: "Exposure", target: "render", min: 0.05, max: 8, step: 0.01 },
  { path: "render.emission", label: "Emission", target: "render", min: 0, max: 8, step: 0.01 },
  { path: "sim.buoyancy", label: "Buoyancy", target: "sim", min: -4, max: 20, step: 0.01 },
  { path: "sim.turbulence", label: "Turbulence", target: "sim", min: 0, max: 12, step: 0.01 },
  { path: "sim.vorticity", label: "Vorticity", target: "sim", min: 0, max: 12, step: 0.01 },
  { path: "camera.fov", label: "Camera FOV", target: "camera", min: 2, max: 150, step: 0.5 },
];
const TIMELINE_EMITTER_PARAMS = [
  { path: "emitter.fuel", label: "Fuel", target: "emitter", min: 0, max: 6, step: 0.01 },
  { path: "emitter.rate", label: "Rate ×", target: "emitter", min: 0, max: 3, step: 0.01 },
  { path: "emitter.temperature", label: "Temperature", target: "emitter", min: 0, max: 8, step: 0.01 },
  { path: "emitter.weight", label: "Blend weight", target: "emitter", min: 0, max: 1, step: 0.01 },
];
const TIMELINE_SHAPE_PARAMS = [
  { path: "shape.position.0", label: "Shape x", target: "shape", min: -1.5, max: 1.5, step: 0.01 },
  { path: "shape.position.1", label: "Shape y", target: "shape", min: -1.5, max: 1.5, step: 0.01 },
  { path: "shape.position.2", label: "Shape z", target: "shape", min: -1.5, max: 1.5, step: 0.01 },
  { path: "shape.rotation.0", label: "Shape pitch", target: "shape", min: -180, max: 180, step: 0.1 },
  { path: "shape.rotation.1", label: "Shape yaw", target: "shape", min: -180, max: 180, step: 0.1 },
  { path: "shape.rotation.2", label: "Shape roll", target: "shape", min: -180, max: 180, step: 0.1 },
  { path: "shape.scale", label: "Shape scale", target: "shape", min: 0.05, max: 5, step: 0.01 },
  { path: "shape.density", label: "Shape density", target: "shape", min: 0, max: 6, step: 0.01 },
  { path: "shape.temperature", label: "Shape temperature", target: "shape", min: 0, max: 8, step: 0.01 },
  { path: "shape.velocity", label: "Shape velocity", target: "shape", min: 0, max: 6, step: 0.01 },
];
// Particle Emitter and Burst keys use desktop-style shared paths as well
// (`particle.fuel`, `particle.rate`, `particle.heat`, `particle.weight`, and
// `burst.fuel`, `burst.heat`, `burst.weight`), so one key drives every
// Particle Emitter or Burst in the scene.
const TIMELINE_PARTICLE_PARAMS = [
  { path: "particle.fuel", label: "Particle fuel", target: "particles", min: 0, max: 6, step: 0.01 },
  { path: "particle.rate", label: "Particle rate", target: "particles", min: 0, max: 4000, step: 1 },
  { path: "particle.heat", label: "Particle heat", target: "particles", min: 0, max: 8, step: 0.01 },
  { path: "particle.weight", label: "Particle weight", target: "particles", min: 0, max: 1, step: 0.01 },
  { path: "burst.fuel", label: "Burst fuel", target: "particles", min: 0, max: 6, step: 0.01 },
  { path: "burst.heat", label: "Burst heat", target: "particles", min: 0, max: 8, step: 0.01 },
  { path: "burst.weight", label: "Burst weight", target: "particles", min: 0, max: 1, step: 0.01 },
];
const TIMELINE_PARAMS = [...TIMELINE_VOLUME_PARAMS, ...TIMELINE_EMITTER_PARAMS, ...TIMELINE_SHAPE_PARAMS, ...TIMELINE_PARTICLE_PARAMS];
const DELETABLE = new Set(["emitter", "particle_emitter", "burst", "shape", "force", "collider", "cylinder_collider", "volume_mask"]);

const NODE_META = {
  simulation: { label: "Simulation", accepts: ["emitter", "force", "collider", "mask"], out: "simulation" },
  emitter: { label: "Emitter", accepts: ["shape"], out: "emitter" },
  particle_emitter: { label: "Particle Emitter", accepts: ["shape"], out: "emitter" },
  burst: { label: "Burst", accepts: ["shape"], out: "emitter" },
  shape: { label: "Shape", accepts: [], out: "shape" },
  render: { label: "Render", accepts: ["simulation", "scene", "colour"], out: null },
  force: { label: "Force", accepts: ["force"], out: "force" },
  collider: { label: "Collider", accepts: ["collider", "shape"], out: "collider" },
  cylinder_collider: { label: "Cylinder Collider", accepts: ["collider", "shape"], out: "collider" },
  volume_mask: { label: "Mask", accepts: ["mask"], out: "mask" },
  skybox: { label: "Skybox", accepts: [], out: "scene" },
  ground: { label: "Ground", accepts: [], out: "scene" },
  directional_light: { label: "Directional Light", accepts: [], out: "scene" },
  point_light: { label: "Point Light", accepts: [], out: "scene" },
  spot_light: { label: "Spot Light", accepts: [], out: "scene" },
  ambient: { label: "Ambient", accepts: [], out: "scene" },
  camera: { label: "Camera", accepts: [], out: "scene" },
  tone_curve: { label: "Tone Curve", accepts: [], out: "scene" },
  volume_shade: { label: "Volume Shade", accepts: [], out: "scene" },
  camera_look_at: { label: "Camera: Look At", accepts: [], out: "scene" },
  colour_ramp: { label: "Colour Ramp", accepts: [], out: "colour" },
  colour: { label: "Colour", accepts: [], out: "colour" },
  colour_adjust: { label: "Colour Adjust", accepts: [], out: "colour" },
};

// Remaining desktop node kinds: labels, pins and defaults come from the schema
// file generated from the Rust node params. Every schema kind is deletable
// except the Simulation and Render nodes the web viewport depends on.
for (const [type, schema] of Object.entries(NODE_SCHEMAS)) {
  if (!NODE_META[type]) NODE_META[type] = { label: schema.label || NODE_TYPE_LABELS[type] || type, accepts: schema.accepts || [], out: schema.out || null };
  if (type !== "simulation" && type !== "render") DELETABLE.add(type);
}

const BROWSER_RUNS = new Set(["shape_transform", "shape_blend", "shape_modifier", "shape_noise", "volume_mask"]);
const BROWSER_NODE_NOTES = {
  shape_transform: "The browser solver compiles this node: it moves, turns and scales the shape wired into it before the emitter samples it.",
  shape_blend: "The browser solver compiles this node: it blends the two shapes wired into it with union, intersect or subtract.",
  shape_modifier: "The browser solver compiles this node: it inflates, sharpens or clips the shape wired into it.",
  shape_noise: "The browser solver compiles this node: it roughens the shape wired into it with seeded noise.",
  volume_mask: "The browser solver compiles this node: it scales emitted density, temperature or fuel where the mask shape covers the emitter.",
  export_particles: "Used by the Particle stream export in the Export dialog. Its parameters edit and save with the project; the solver does not run it.",
};
// Numeric parameter paths of a web node, using the desktop field names.
function numericPathsForNode(node) {
  if (!node) return [];
  const schema = NODE_SCHEMAS[node.type];
  const out = new Set();
  const walk = (value, prefix) => {
    if (typeof value === "number" && Number.isFinite(value) && prefix) out.add(prefix);
    else if (Array.isArray(value)) value.forEach((item, i) => walk(item, prefix ? `${prefix}.${i}` : String(i)));
    else if (value && typeof value === "object") for (const [k, item] of Object.entries(value)) walk(item, prefix ? `${prefix}.${k}` : k);
  };
  const base = schema?.defaults ? schema.defaults : Object.fromEntries(Object.entries(node).filter(([k]) => !["id", "name", "type", "canvas", "target", "target_param"].includes(k)));
  walk(base, "");
  return [...out].sort();
}
function targetChoicesFor(node) {
  const g = graph();
  if (!g) return [];
  const skip = new Set(["oscillator", "modulator", "mod_constant", "mod_cycle", "mod_combine", "mod_adsr"]);
  return (g.nodes || []).filter((n) => Number(n.id) !== Number(node.id) && !skip.has(n.type)).map((n) => {
    const paths = numericPathsForNode(n);
    return paths.length ? { id: Number(n.id), name: n.name || nodeMeta(n.type).label, paths } : null;
  }).filter(Boolean).sort((a, b) => a.id - b.id);
}
function paramTargetOf(node) {
  if (node.type === "oscillator") return node.target && typeof node.target === "object" ? node.target : null;
  return node.target_param && typeof node.target_param === "object" ? node.target_param : null;
}
function targetWiringHtml(node) {
  if (!(node.type === "oscillator" || node.type === "modulator" || node.type.startsWith("mod_") && node.type !== "mod_combine" || node.type === "mod_combine")) return "";
  if (node.type === "oscillator" || node.type === "modulator" || node.type.startsWith("mod_")) {
    const choices = targetChoicesFor(node);
    if (!choices.length) return `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Output</div><p class="oe-section-note spectrum-HelpText">No other node with a numeric parameter yet.</p></div>`;
    const current = paramTargetOf(node);
    const selected = current && choices.some((c) => c.id === Number(current.node)) ? String(current.node) : "none";
    const nodeOpts = [{ value: "none", label: "None" }, ...choices.map((c) => ({ value: String(c.id), label: `${c.name} (#${c.id})` }))];
    const setNode = (v) => {
      if (v === "none") { if (node.type === "oscillator") delete node.target; else delete node.target_param; return; }
      const id = Number(v);
      const choice = choices.find((c) => c.id === id);
      if (!choice) return;
      const target = { node: id, param: choice.paths[0] };
      if (node.type === "oscillator") node.target = target; else node.target_param = target;
    };
    const nodeId = addBinding({ kind: "select", label: "Target node", rerender: true, get: () => selected, set: setNode });
    let h = `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Output</div>`;
    h += `<p class="oe-section-note spectrum-HelpText">Write this node's value onto another node's parameter (desktop ParamTarget naming).</p>`;
    h += selectHtml(nodeId, "Target node", nodeOpts, selected, "Node whose numeric parameter this modulator writes.");
    if (selected !== "none") {
      const choice = choices.find((c) => c.id === Number(selected));
      if (choice) {
        const path = current && choice.paths.includes(current.param) ? current.param : choice.paths[0];
        const paramId = addBinding({ kind: "select", label: "Target parameter", rerender: false, get: () => path, set: (v) => {
          const target = paramTargetOf(node);
          if (target) target.param = v;
        } });
        h += selectHtml(paramId, "Target parameter", choice.paths.map((p) => ({ value: p, label: p })), path, "Numeric field name of the target node, as desktop ParamTarget stores it.");
        const writes = genericWrites(graph(), state.frame || 0, nodeValueFps()).filter((w) => Number(w.node) === Number(selected));
        if (writes.length) h += `<p class="oe-section-note spectrum-HelpText oe-node-write" id="oe-node-write">Writes at frame ${Math.round(state.frame || 0)}: #${writes[0].node} ${esc(writes[0].param)} = ${writes[0].value.toFixed(4)}</p>`;
      }
    }
    h += `</div>`;
    return h;
  }
  return "";
}
function genericNodeNote(type) {
  if (BROWSER_NODE_NOTES[type]) return BROWSER_NODE_NOTES[type];
  if (type === "mesh_import" || type === "import") {
    return "Playback is evaluated live in the browser: the selected sequence frame and file path follow the node's saved playback parameters and the project timeline. Import OBJ loads a local OBJ in this page and draws it in the viewport through the render worker with the Rendering rows (Show in viewport, Shaded fill, Wireframe, Mesh colour, Opacity) and the mesh Offset/Scale placement. Mesh bytes are runtime-only: choose the file again after a page reload. Full mesh flow and solver injection stay desktop work in this build.";
  }
  if (type === "vdb_import") {
    return "Playback is evaluated live in the browser: the selected sequence frame and file path follow the node's saved playback parameters and the project timeline. The browser build does not read local VDB sequence contents; the desktop app runs the file import, viewport and solver source.";
  }
  if (type === "camera_import" || type === "midi_import") {
    return "The browser reads the chosen local camera JSON or MIDI file in this page, validates it with the desktop rules, shows the imported values here, and names a bad file's problem. Loaded data is not saved; choose the file again after reopening the project. The desktop app reads the path relative to the project folder.";
  }
  if (type === "mod_constant" || type === "oscillator") {
    return "The browser evaluates this node with the same maths and parameter names as the desktop: Modulator: Constant applies the Source remap when a target parameter is chosen, then the range clamp; Oscillator gives offset + wave(shape, seconds * rate + phase) * amplitude at the project timeline frame rate. The Output rows set a target node and parameter with desktop parameter names; the evaluated write is applied to a runtime copy of the graph for the solver on every step (for example emitter Fuel and Force strength), without changing the saved project, and is exposed through window.__openember.modulatorWrites.";
  }
  if (type === "mod_combine") {
    return "The browser evaluates this node with the same maths and parameter names as the desktop: its sorted wired Modulator inputs are blended with mix, add, multiply or max and the node's Weight. The Output rows set a target node and parameter with desktop parameter names; the evaluated write is applied to a runtime copy of the graph for the solver on every step, without changing the saved project.";
  }
  if (type === "modulator") {
    return "The browser evaluates this node with the same maths and parameter names as the desktop for all seven kinds: Constant, Oscillator, Cycle, Math, Time shift, Combine and ADSR. Math, Combine and Time shift read sorted wired Modulator inputs (fallback value when an input is missing); Constant, Oscillator, Cycle and ADSR use their saved value/shape/rate/phase/period/frequency/attack/decay/sustain/release rows, then the range clamp. When a Source remap target is chosen, the browser reads that numeric parameter and applies the desktop input range, response curve, output range and clamp; a missing source node reads 0 before the remap. The Rust live solver applies the generic Output target to its runtime graph copy each step, and integer fields reject the float write as on the desktop.";
  }
  if (type === "mod_cycle" || type === "mod_adsr") {
    return "The browser evaluates this node with the same maths and parameter names as the desktop: Cycle gives the up/down ramp from the period or frequency and depth, and ADSR gives the attack/decay/sustain/release envelope in frames. The evaluated value shows here and is applied through the Output target (desktop ParamTarget naming) to the Rust live solver's runtime graph copy each step; the saved project is unchanged.";
  }
  if (type.startsWith("mod_")) {
    return "The browser panel does not show this modulator kind's value yet, but its generic Output target still reaches the Rust live solver through the runtime graph copy each step; parameters edit and save in the project.";
  }
  if (isVolumeNode(type)) {
    return type.startsWith("volume_")
      ? "The browser evaluates this Volume Processing node with the desktop maths and parameter names, shows the plan here and through window.__openember.nodeValue, and applies the active wired chain to a copy of the solver fields before the viewport upload (up to 72³; larger grids keep the plan only). Remap, Transform, Slice and Blend arithmetic match desktop; Blend uses the second live solver output as its second operand when the graph has a second Simulation node (matching desktop); with one solver volume it uses the processed volume at the Blend step (the result of upstream chain nodes), so Mix and Max return the first operand unchanged while Add and Multiply act on the processed field; the web fields carry a smoke age channel (Blend age switch and target all remap), and Volume Blur runs once per field cell rather than per ray sample."
      : "The browser evaluates this volume node with the desktop maths and parameter names, shows the plan here and through window.__openember.nodeValue, and applies the active wired chain to a copy of the solver fields before the viewport upload (up to 72³; larger grids keep the plan only). Blur, Remap and Transform use the desktop formulas; the solver output stays unchanged.";
  }
  if (type === "colour_ramp" || type === "gradient_map" || type === "colour_adjust" || type === "colour" || type === "colour_selector") {
    return "The browser evaluates this colour node with the desktop maths and parameter names (ramp sampling/packing, selector, gradient map, hue/saturation/brightness/contrast adjust, flat colour) and shows the value here and through window.__openember.colourValue. When the node is wired into the Render Colour input, the evaluated colour look drives the viewport (background, smoke shade colour, and the flame colour ramp); without a wired colour node the viewport keeps the plain Render look and the gas-temperature blackbody flame.";
  }
  return `Parameters edit and save in the project. The browser viewport and CPU solver do not run a ${NODE_TYPE_LABELS[type] || type} node; the desktop app does.`;
}

const DEFAULT_SHAPE = {
  id: 0, name: "Shape", canvas: [0, 0], type: "shape", kind: "sphere", size: [0.4, 0.4, 0.4], radius: 0.14,
  shell: 0.0, height: 0.4, capped: true, major_radius: 0.3, minor_radius: 0.1, position: [0.0, -0.75, 0.0],
  rotation: [0.0, 0.0, 0.0], scale: 1.0, density: 1.0, temperature: 1.0, emit_velocity: 1.0,
  falloff: { mode: "radial", distance: 0.07 }, holes: [],
  mesh: { mode: "emit", path: "", samples: 2000, offset: [0.0, 0.0, 0.0], scale: 1.0, rotation: [0.0, 0.0, 0.0], density: 0.6, temperature: 0.0, seed: 1 },
  inflate: 0.0, falloff_power: 1.0, blend: { mode: "union", weight: 1.0, other: null },
  noise: { amplitude: 0.018, frequency: 11.0, seed: 23 }, clip: null,
};
const DEFAULT_EMITTER = {
  id: 0, name: "Emitter", canvas: [0, 0], type: "emitter", fuel: 1.2, rate: 1.0, temperature: 2.2,
  start_time: 0.0, duration: null, velocity: [0.0, 0.8, 0.0], velocity_rate: 1.0,
  shape: { ...DEFAULT_SHAPE, id: undefined, name: undefined, canvas: undefined, type: undefined },
  mask: { kind: "all", size: [1.0, 1.0, 1.0], position: [0.0, 0.0, 0.0] }, weight: 1.0,
};

// Ground presets match openember_graph::GroundMaterial: colour A, colour B,
// roughness (0 mirror to 1 matte) and checker contrast (0 plain to 1 checker).
const GROUND_PRESETS = {
  studio: { label: "Studio", color_a: [0.20, 0.20, 0.22], color_b: [0.07, 0.07, 0.08], roughness: 0.85, checker: 0.85 },
  concrete: { label: "Concrete", color_a: [0.34, 0.33, 0.31], color_b: [0.20, 0.20, 0.19], roughness: 0.68, checker: 0.55 },
  charred: { label: "Charred", color_a: [0.10, 0.085, 0.075], color_b: [0.035, 0.030, 0.028], roughness: 0.94, checker: 0.95 },
};
// Emission curve presets match openember_graph::EmissionPreset point for point.
const EMITTER_CURVE_PRESETS = {
  linear: [{ age: 0, value: 0 }, { age: 1, value: 1 }],
  "ease-in": [0, 0.25, 0.5, 0.75, 1].map((t) => ({ age: t, value: t * t })),
  "ease-out": [0, 0.25, 0.5, 0.75, 1].map((t) => ({ age: t, value: 1 - (1 - t) * (1 - t) })),
  pulse: [0, 0.25, 0.5, 0.75, 1].map((t) => ({ age: t, value: 1 - Math.abs(2 * t - 1) })),
};
const FORCE_KIND_OPTIONS = [
  { value: "wind", label: "Wind" }, { value: "vortex", label: "Vortex" }, { value: "drag", label: "Drag" },
  { value: "turbulence", label: "Turbulence" }, { value: "line", label: "Line" }, { value: "toroidal", label: "Toroidal" },
  { value: "point_push", label: "Point push" }, { value: "vector_field", label: "Vector field" }, { value: "vorticles", label: "Vorticles" },
];
const FORCE_SHAPE_OPTIONS = [{ value: "box", label: "Box" }, { value: "sphere", label: "Sphere" }, { value: "cylinder", label: "Cylinder" }];
const FORCE_FALLOFF_OPTIONS = [{ value: "linear", label: "Linear" }, { value: "smooth", label: "Smooth" }, { value: "inverse_square", label: "Inverse square" }];
const FORCE_MODE_OPTIONS = [{ value: "both", label: "Volume and particles" }, { value: "volume", label: "Volume" }, { value: "particles", label: "Particles" }];
const COLLIDER_KIND_OPTIONS = [
  { value: "box", label: "Box" }, { value: "sphere", label: "Sphere" }, { value: "plane", label: "Plane" },
  { value: "cylinder", label: "Cylinder" }, { value: "mesh", label: "Mesh" },
];
const COLLIDER_SIDE_OPTIONS = [
  { value: "0", label: "+X" }, { value: "1", label: "-X" }, { value: "2", label: "+Y" },
  { value: "3", label: "-Y" }, { value: "4", label: "+Z" }, { value: "5", label: "-Z" },
];
const EMITTER_CURVES = [
  { kind: "density", key: "density_curve", label: "Density curve" },
  { kind: "temperature", key: "temperature_curve", label: "Temperature curve" },
];

const state = {
  engine: null,
  // Solver Web Worker (web/src/solver-worker.js). When enabled, step, seek,
  // reset and field packing run there; state.engine stays the project/timeline
  // engine for synchronous calls.
  solver: { enabled: false, client: null, payload: null, stats: null, error: null, stepPending: false, wrapPending: false, lastSolveMs: 0, lastStepDone: 0, domains: null, second: false },
  // v0.72.0 item 3: second Simulation solver on the page for ?worker=0 and
  // the main-thread fallback; the worker keeps its own second engine.
  secondEngine: null, secondActive: false, secondLoaded: false,
  forceCalls: 0,
  renderer: null,
  rendererFallback: "",
  renderPending: null,
  build: { version: "dev", coreVersion: "", bridgeVersion: "", commit: "", builtAt: "", wasmBytes: 0 },
  checkReport: null,
  bench: null,
  presets: [],
  project: null,
  importLoaded: new Map(),
  // Runtime-only OBJ geometry for the viewport mesh overlay, keyed by mesh path.
  sessionMeshes: {},
  meshOverlaySummary: { lines: 0, triangles: 0, nodes: [], missing: [] },
  web: { version: 1, resolution: 32, quality: "auto", tonemap: "aces", gamma: null, aov: "beauty", domainView: 0, scene: true, bloom: true, temporal: true, volumeLightsOff: {}, vdbUnitScale: 1, vdbUpAxis: "y" },
  camera: { yaw: 0.62, pitch: 0.36, zoom: 0.95 },
  selected: null,
  bindings: [],
  undo: [],
  redo: [],
  lastEdit: null,
  playing: false,
  view: 0,
  busy: false,
  recording: false,
  frame: 0,
  substeps: 0,
  renderMs: 0,
  frameMs: 0,
  stepMs: 0,
  fps: 0,
  fpsAccum: { frames: 0, ms: 0 },
  fieldsDirty: true,
  renderDirty: true,
  lastRenderAt: 0,
  tlScope: "volume",
  tlSelected: null,
  tlOptionSig: "",
  curvesOpen: false,
  curveDrag: null,
  curveLayout: null,
  curveView: null,
  curvePan: null,
  loopDrag: null,
  keyClip: null,
  curveMenu: null,
  emitterCurveClip: { density: null, temperature: null },
  emitterCurveDrag: null,
  colliderDrag: null,
  gizmoLayout: null,
  hdrSlot: { path: "", loading: false, error: "", bands: null },
  hdrCache: {},
  hdrToken: 0,
  lastReadout: 0,
  lastTick: 0,
  graphView: { tx: 0, ty: 0, k: 1 },
  graphDrag: null,
  wire: null,
  theme: "dark",
  sceneTitle: "",
  sceneNote: "",
  presetId: null,
  savedParticleZip: null,
  useSavedParticleZip: false,
  particleZipStorageError: "",
  ready: false,
  loading: false,
  forcedRes: null,
  autoplay: true,
  mobilePanel: "details",
  toastTimer: 0,
};

const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => Array.from(document.querySelectorAll(sel));

// ---------- small utilities ----------
function clamp(v, a, b) { return Math.max(a, Math.min(b, v)); }
function round2(v) { return Math.round(v * 100) / 100; }
function clone(v) { return JSON.parse(JSON.stringify(v)); }
function esc(s) { return String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c])); }
function getPath(obj, path) { return path.split(".").reduce((o, k) => (o == null ? undefined : o[k]), obj); }
function setPath(obj, path, value) {
  const parts = path.split(".");
  let o = obj;
  for (let i = 0; i < parts.length - 1; i++) {
    if (o[parts[i]] == null || typeof o[parts[i]] !== "object") o[parts[i]] = {};
    o = o[parts[i]];
  }
  o[parts[parts.length - 1]] = value;
}
function num(v, fallback) { const n = Number(v); return Number.isFinite(n) ? n : fallback; }
function arr3(v, fallback) { return Array.isArray(v) && v.length >= 3 && v.slice(0, 3).every((x) => Number.isFinite(Number(x))) ? v.slice(0, 3).map(Number) : fallback; }
function rgbToHex(rgb) {
  const c = arr3(rgb, [0.1, 0.13, 0.17]).map((v) => clamp(Math.round(v * 255), 0, 255));
  return "#" + c.map((v) => v.toString(16).padStart(2, "0")).join("");
}
function hexToRgb01(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex));
  if (!m) return [0.1, 0.13, 0.17];
  const n = parseInt(m[1], 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
function docName() {
  const raw = (state.project?.document?.name || state.sceneTitle || "openember").toLowerCase();
  return raw.replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "") || "openember";
}
function shortError(text) { return String(text).replace(/\s+/g, " ").trim().slice(0, 220); }

// ---------- graph helpers ----------
function graph() { return state.project?.document?.graph || null; }
function nodeById(id) { return graph()?.nodes.find((n) => n.id === id) || null; }
function simNode() { return graph()?.nodes.find((n) => n.type === "simulation") || null; }
function renderNode() { return graph()?.nodes.find((n) => n.type === "render") || null; }
function exportParticlesNode() { return graph()?.nodes.find((n) => n.type === "export_particles") || null; }
function cameraNode() { return (graph()?.nodes || []).find((n) => n.type === "camera" && n.enabled !== false) || null; }
function emitterNodes() { return (graph()?.nodes || []).filter((n) => n.type === "emitter" || n.type === "particle_emitter" || n.type === "burst"); }
function nodeMeta(type) { return NODE_META[type] || { label: String(type || "node").replace(/_/g, " "), accepts: [], out: null }; }
function shapeNodeFor(emitter) {
  const g = graph(); if (!g || !emitter) return null;
  const link = g.links.find((l) => l.to?.node === emitter.id && l.to?.pin?.kind === "shape");
  return link ? nodeById(link.from.node) : null;
}
function linksForSim() {
  const sim = simNode(); const g = graph(); if (!sim || !g) return [];
  return g.links.filter((l) => l.to?.node === sim.id && l.to?.pin?.kind === "emitter");
}
function ensureNodePositions(g) {
  let auto = 0;
  for (const node of g.nodes) {
    if (!Array.isArray(node.canvas) || node.canvas.length < 2 || !node.canvas.every((v) => Number.isFinite(Number(v)))) {
      node.canvas = [(auto % 4) * 220, Math.floor(auto / 4) * 92]; auto++;
    }
  }
  g.nodes.forEach((n) => { n.canvas = [Number(n.canvas[0]), Number(n.canvas[1])]; });
}

// ---------- detail control factories ----------
function addBinding(spec) {
  const id = "b" + state.bindings.length;
  state.bindings.push(spec);
  return id;
}
function rangeRow(target, path, label, min, max, step, hint) {
  const decimals = Math.max(0, Math.min(4, (String(step).split(".")[1] || "").length));
  const fmt = (v) => { const n = Number(v); return Number.isFinite(n) ? String(+n.toFixed(decimals)) : String(min); };
  const spec = {
    kind: "range", label, hint, min, max, step, decimals,
    get: () => { const v = Number(getPath(target, path)); return Number.isFinite(v) ? clamp(v, min, max) : min; },
    set: (v) => setPath(target, path, v),
  };
  const id = addBinding(spec);
  const v = fmt(spec.get());
  return `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM">
    <div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label></div>
    <div class="oe-row-inputs">
      <input id="${id}" class="oe-range spectrum-Slider-input" type="range" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)}">
      <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)} value" inputmode="decimal"></span>
    </div>
  </div>`;
}
function selectHtml(id, label, options, value, hint) {
  return `<div class="oe-row spectrum-Picker spectrum-Picker--sizeM">
    <div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label></div>
    <select id="${id}" class="spectrum-Picker-input oe-select" data-bind="${id}">
      ${options.map((o) => `<option value="${esc(o.value)}"${String(o.value) === String(value) ? " selected" : ""}>${esc(o.label)}</option>`).join("")}
    </select>
  </div>`;
}
function selectRow(target, path, label, options, hint, rerender = false) {
  const cur = String(getPath(target, path) ?? options[0].value);
  const id = addBinding({ kind: "select", label, hint, rerender, get: () => String(getPath(target, path) ?? options[0].value), set: (v) => setPath(target, path, v) });
  return selectHtml(id, label, options, cur, hint);
}
function toggleRow(target, path, label, hint) {
  const cur = Boolean(getPath(target, path));
  const id = addBinding({ kind: "toggle", label, hint, get: () => Boolean(getPath(target, path)), set: (v) => setPath(target, path, v) });
  return `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label>
    <span class="spectrum-Switch-control">
      <input id="${id}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${id}"${cur ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
}
function colorRow(target, path, label) {
  let cur = getPath(target, path);
  if (!Array.isArray(cur)) cur = [0.1, 0.13, 0.17];
  const id = addBinding({
    kind: "color", label, get: () => arr3(getPath(target, path), [0.1, 0.13, 0.17]),
    set: (rgb) => setPath(target, path, rgb.map((v) => +v.toFixed(4))),
  });
  return `<div class="oe-color-row"><label class="spectrum-FieldLabel" for="${id}">${esc(label)}</label><input id="${id}" class="oe-color spectrum-ColorSwatch" type="color" data-bind="${id}" value="${rgbToHex(cur)}"></div>`;
}

function paramNumber(node, path, fallback) {
  const v = Number(getPath(node, path));
  return Number.isFinite(v) ? v : fallback;
}
function paramRange(node, path, label, min, max, step, fallback, hint) {
  const decimals = Math.max(0, Math.min(4, (String(step).split(".")[1] || "").length));
  const fmt = (v) => String(+Number(v).toFixed(decimals));
  const get = () => clamp(paramNumber(node, path, fallback), min, max);
  const id = addBinding({ kind: "range", label, hint, min, max, step, decimals, get, set: (v) => setPath(node, path, v) });
  const v = fmt(get());
  return `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM">
    <div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label></div>
    <div class="oe-row-inputs">
      <input id="${id}" class="oe-range spectrum-Slider-input" type="range" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)}">
      <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)} value" inputmode="decimal"></span>
    </div>
  </div>`;
}
function paramSelect(node, path, label, options, fallback, hint, rerender = false, numeric = false) {
  const get = () => String(getPath(node, path) ?? fallback);
  const set = numeric ? (v) => setPath(node, path, Number(v)) : (v) => setPath(node, path, v);
  const id = addBinding({ kind: "select", label, hint, rerender, get, set });
  return selectHtml(id, label, options, get(), hint);
}
function paramToggle(node, path, label, fallback, hint, rerender = false) {
  const get = () => { const v = getPath(node, path); return v === undefined ? fallback : Boolean(v); };
  const id = addBinding({ kind: "toggle", label, hint, rerender, get, set: (v) => setPath(node, path, v) });
  return `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label>
    <span class="spectrum-Switch-control">
      <input id="${id}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${id}"${get() ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
}
function paramText(node, path, label, placeholder, hint) {
  const get = () => String(getPath(node, path) ?? "");
  const id = addBinding({ kind: "text", label, hint, get, set: (v) => setPath(node, path, v) });
  return `<div class="oe-row spectrum-Text">
    <div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${hint ? ` title="${esc(hint)}"` : ""}>${esc(label)}</label></div>
    <input id="${id}" class="spectrum-Text-input oe-text" type="text" data-bind="${id}" value="${esc(get())}" placeholder="${esc(placeholder)}" aria-label="${esc(label)}" spellcheck="false" autocomplete="off">
  </div>`;
}

function shapeKindRows(target, prefix, rerenderKind = true) {
  const kind = String(getPath(target, prefix + "kind") || "sphere");
  let html = selectRow(target, prefix + "kind", "Kind", SHAPE_KINDS.map((k) => ({ value: k, label: k.charAt(0).toUpperCase() + k.slice(1) })), "Primitive the emitter samples.", rerenderKind);
  if (kind === "box") {
    html += rangeRow(target, prefix + "size.0", "Size X", 0.05, 1.6, 0.01);
    html += rangeRow(target, prefix + "size.1", "Size Y", 0.05, 1.6, 0.01);
    html += rangeRow(target, prefix + "size.2", "Size Z", 0.05, 1.6, 0.01);
  } else if (kind === "plane") {
    html += rangeRow(target, prefix + "size.0", "Size X", 0.05, 1.6, 0.01);
    html += rangeRow(target, prefix + "size.2", "Size Z", 0.05, 1.6, 0.01);
  } else if (kind === "ring") {
    html += rangeRow(target, prefix + "ring_inner", "Inner radius", 0, 0.8, 0.005);
    html += rangeRow(target, prefix + "ring_width", "Band width", 0.01, 0.5, 0.005);
    html += rangeRow(target, prefix + "ring_thickness", "Thickness", 0.005, 0.4, 0.005);
    html += rangeRow(target, prefix + "ring_noise", "Ring noise", 0, 1, 0.01);
    html += rangeRow(target, prefix + "ring_noise_scale", "Noise cells", 1, 40, 0.1);
  } else if (kind === "sphere") {
    html += rangeRow(target, prefix + "radius", "Radius", 0.02, 0.8, 0.005);
  } else if (kind === "torus") {
    html += rangeRow(target, prefix + "major_radius", "Major radius", 0.05, 0.8, 0.005);
    html += rangeRow(target, prefix + "minor_radius", "Minor radius", 0.01, 0.4, 0.005);
  } else {
    html += rangeRow(target, prefix + "radius", "Radius", 0.02, 0.8, 0.005);
    html += rangeRow(target, prefix + "height", "Height", 0.05, 1.8, 0.01);
  }
  return html;
}

function shapeTransformRows(target, prefix) {
  let html = "";
  html += rangeRow(target, prefix + "position.0", "Position X", -1.1, 1.1, 0.01, "Centre of the shape in the 2.16 m simulation box.");
  html += rangeRow(target, prefix + "position.1", "Position Y", -1.1, 1.1, 0.01);
  html += rangeRow(target, prefix + "position.2", "Position Z", -1.1, 1.1, 0.01);
  html += selectRow(target, prefix + "falloff.mode", "Falloff", [{ value: "none", label: "None" }, { value: "radial", label: "Radial" }], "Radial fades from the centre towards the edge.");
  html += rangeRow(target, prefix + "falloff.distance", "Falloff distance", 0, 0.5, 0.005);
  html += rangeRow(target, prefix + "noise.amplitude", "Surface noise", 0, 0.15, 0.002, "Moves the shape edge in and out.");
  return html;
}

// ---------- details panel ----------
function detailsForSim(node) {
  let h = "";
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Forces</div>`;
  h += rangeRow(node, "buoyancy", "Buoyancy", 0, 8, 0.05, "Upward force per unit of temperature above ambient.");
  h += rangeRow(node, "gravity.1", "Gravity Y", -12, 6, 0.1, "Downward acceleration in m/s². Negative pulls smoke down.");
  h += rangeRow(node, "wind.0", "Wind X", -3, 3, 0.02, "Constant wind along X, in metres per second.");
  h += rangeRow(node, "wind.1", "Wind Y", -3, 3, 0.02);
  h += rangeRow(node, "wind.2", "Wind Z", -3, 3, 0.02);
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Swirl and turbulence</div>`;
  h += rangeRow(node, "vorticity_confinement", "Vorticity", 0, 8, 0.05, "Vorticity confinement strength: curls the smoke into eddies.");
  h += rangeRow(node, "confinement", "Confinement", 0, 6, 0.05, "Extra small-eddy confinement on top of vorticity.");
  h += rangeRow(node, "turbulence", "Turbulence", 0, 8, 0.05, "Strength of the seeded turbulence force.");
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Smoke and heat</div>`;
  h += rangeRow(node, "temperature_dissipation", "Cooling", 0, 4, 0.01, "How fast heat returns to ambient temperature.");
  h += rangeRow(node, "smoke_dissipation", "Density dissipation", 0, 2, 0.005, "Smoke density removed per second.");
  h += rangeRow(node, "velocity_damping", "Velocity damping", 0, 4, 0.05);
  h += rangeRow(node, "ambient_temperature", "Ambient temperature", 0, 2, 0.05);
  h += rangeRow(node, "ignition_temperature", "Ignition temperature", 0, 4, 0.05, "Fuel burns where the temperature is at or above this value.");
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Solver</div>`;
  h += rangeRow(node, "pressure_iterations", "Pressure iterations", 4, 40, 1, "Jacobi sweeps per pressure solve.");
  h += rangeRow(node, "substeps", "Substeps", 1, 8, 1, "Most solver substeps per output frame. Adaptive substeps stay within this limit.");
  const scheme = node.rk4 ? "rk4" : (node.mac_cormack ? "maccormack" : "semi-lagrangian");
  const advId = addBinding({
    kind: "select", label: "Advection",
    get: () => (node.rk4 ? "rk4" : (node.mac_cormack ? "maccormack" : "semi-lagrangian")),
    set: (v) => { node.rk4 = v === "rk4"; node.mac_cormack = v === "maccormack"; },
  });
  h += selectHtml(advId, "Advection", [
    { value: "semi-lagrangian", label: "Semi-Lagrangian" },
    { value: "maccormack", label: "MacCormack" },
    { value: "rk4", label: "RK4" },
  ], scheme, "Velocity backtrace scheme: Semi-Lagrangian is first order, MacCormack is second order with limiting, RK4 is four-stage Runge-Kutta with the step capped at 0.5 cells.");
  h += toggleRow(node, "adaptive_substeps", "Adaptive substeps", "Pick substeps from the flow speed, never above Substeps.");
  h += toggleRow(node, "fast_projection", "Fast projection", "Warm-started single-level pressure solve with an early exit at the pressure tolerance on the CPU and GPU fast paths. Off keeps the multigrid solve; the GPU solver runs the configured sweep count on the fast path and below 256³, and two fine sweeps with configured coarse sweeps at 256³ and above.");
  h += rangeRow(node, "pressure_tolerance", "Pressure tolerance", 0, 1, 0.005, "Largest pressure residual that stops the fast projection (CPU and GPU) and the CPU multi-cycle solve, in grid divergence units; 0 never stops early. On the GPU fast path the residual is read back after each sweep.");
  h += rangeRow(node, "reaction_sheet", "Reaction sheet", 0, 32, 0.1, "Thin reaction-sheet burn boost around ignition + 0.75; 0 keeps the old flame front.");
  h += rangeRow(node, "sheet_thickness", "Sheet thickness (T)", 0.02, 2, 0.01, "Temperature width of the reaction sheet band, in simulation temperature units.");
  h += rangeRow(node, "flame_curl", "Curl strength (1/s)", 0, 8, 0.1, "Thin-sheet flame curl strength in inverse seconds; adds a bounded burn boost where flow vorticity curls and a baroclinic swirl that stirs the flame. It shapes the fire and does not quench it. The desktop GPU solver and the CPU reference apply the same terms; without a usable GPU adapter the headless CPU solver and the browser CPU reference solver apply them. 0 keeps the old path.");
  h += rangeRow(node, "flame_tear", "Tear threshold (1/s)", 0, 50, 0.5, "Local shear strain in inverse seconds above which the flame sheet tears: a bounded sideways push across shear layers and a bounded sheet burn modulation shape wisps without quenching the fire. 0 turns tearing off.");
  h += `</div>`;
  return h;
}

// ---------- emitter emission curves (render panel, v0.55.4 curve tools) ----------
function ecKeyFor(kind) { return kind === "density" ? "density_curve" : "temperature_curve"; }
function ecCurve(node, kind) {
  const c = node?.[ecKeyFor(kind)];
  return {
    enabled: Boolean(c && c.enabled),
    points: Array.isArray(c?.points) ? c.points.filter((p) => p && Number.isFinite(Number(p.age)) && Number.isFinite(Number(p.value))).map((p) => ({ age: clamp(Number(p.age), 0, 1), value: clamp(Number(p.value), 0, 2) })) : [],
  };
}
function ecObj(node, kind) {
  const key = ecKeyFor(kind);
  if (!node[key] || typeof node[key] !== "object") node[key] = { enabled: false, points: [] };
  if (!Array.isArray(node[key].points)) node[key].points = [];
  return node[key];
}
function ecSort(points) {
  points.sort((a, b) => Number(a.age) - Number(b.age) || Number(b.value) - Number(a.value));
  return points;
}
function ecSample(points, age) {
  if (!Array.isArray(points) || !points.length) return 1;
  const pts = points.map((p) => ({ age: clamp(Number(p.age) || 0, 0, 1), value: Number(p.value) || 0 })).sort((a, b) => a.age - b.age);
  const x = clamp(Number(age) || 0, 0, 1);
  if (x <= pts[0].age) return pts[0].value;
  if (x >= pts[pts.length - 1].age) return pts[pts.length - 1].value;
  for (let i = 0; i < pts.length - 1; i++) {
    const a = pts[i], b = pts[i + 1];
    if (x >= a.age && x <= b.age) {
      if (b.age - a.age < 1e-6) return a.value;
      return a.value + (b.value - a.value) * ((x - a.age) / (b.age - a.age));
    }
  }
  return pts[pts.length - 1].value;
}
function ecReadout(curve) {
  const n = curve.points.length;
  return `${n} point${n === 1 ? "" : "s"} · ${curve.enabled && n > 0 ? "curve active" : "constant 1.0"}`;
}
function emitterCurvesHtml(node) {
  const clip = state.emitterCurveClip || { density: null, temperature: null };
  const anyClip = Boolean(clip.density || clip.temperature);
  const presetDefs = [["linear", "Linear"], ["ease-in", "Ease in"], ["ease-out", "Ease out"], ["pulse", "Pulse"]];
  let h = `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Emission curves</div>`;
  h += `<p class="oe-section-note spectrum-HelpText">Drag a point to change age and multiplier · double-click the graph to add a point · right-click a point to delete it · 0 to 2 multiplier over age 0 to 1. The solver samples the saved curves.</p>`;
  h += `<div class="oe-ecurve-top">`;
  h += `<span class="oe-ecurve-clip-note spectrum-HelpText">${anyClip ? "Curve clipboard has a copied curve." : "Curve clipboard is empty."}</span>`;
  h += `<div class="oe-ecurve-actions">`;
  h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="copy-both" title="Copy both curves of this emitter">Copy both curves</button>`;
  h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="paste-both" title="Paste both copied curves onto this emitter"${anyClip ? "" : " disabled"}>Paste both curves</button>`;
  h += `</div></div>`;
  for (const { kind, label } of EMITTER_CURVES) {
    const curve = ecCurve(node, kind);
    const enabledId = addBinding({
      kind: "toggle", label: `${label} enabled`, rerender: true,
      get: () => ecCurve(node, kind).enabled,
      set: (v) => {
        const c = ecObj(node, kind);
        if (v && !c.points.length) { node[ecKeyFor(kind)] = { enabled: true, points: [{ age: 0, value: 1 }, { age: 1, value: 1 }] }; }
        else c.enabled = Boolean(v);
      },
    });
    const canPaste = Boolean(clip[kind]);
    h += `<div class="oe-ecurve" data-ecurve-row="${kind}">`;
    h += `<div class="oe-ecurve-head"><span class="oe-ecurve-name spectrum-FieldLabel">${esc(label)}</span><span class="oe-ecurve-read spectrum-HelpText" data-ecurve-read="${kind}">${esc(ecReadout(curve))}</span></div>`;
    h += `<div class="oe-row-toggle spectrum-Switch oe-ecurve-switch">
      <label class="spectrum-Switch-label" for="${enabledId}" title="Scale emission with this curve; off keeps a constant factor of 1">Enabled</label>
      <span class="spectrum-Switch-control">
        <input id="${enabledId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${enabledId}"${curve.enabled ? " checked" : ""}>
        <span class="spectrum-Switch-track" aria-hidden="true"></span>
      </span>
    </div>`;
    h += `<div class="oe-ecurve-tools">`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="copy" data-ecurve-kind="${kind}" title="Copy this curve for another emitter or the other row">Copy</button>`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="paste" data-ecurve-kind="${kind}" title="Paste the copied curve here"${canPaste ? "" : " disabled"}>Paste</button>`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="mirror" data-ecurve-kind="${kind}" title="Mirror multipliers around 1.0: value becomes max(0, 2 - value)">Mirror</button>`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="reverse" data-ecurve-kind="${kind}" title="Reverse the curve over age: age becomes 1 - age">Reverse</button>`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="reset" data-ecurve-kind="${kind}" title="Replace this curve with a flat multiplier of 1">Reset to 1</button>`;
    h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="add" data-ecurve-kind="${kind}" title="Add a point at age 0.5">Add point</button>`;
    h += `</div>`;
    h += `<div class="oe-ecurve-presets"><span class="oe-ecurve-preset-label spectrum-HelpText">Presets</span>`;
    for (const [key, text] of presetDefs) {
      h += `<button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-ecurve-action="preset" data-ecurve-kind="${kind}" data-preset="${key}" title="Replace this curve with the ${esc(text)} preset and enable it">${esc(text)}</button>`;
    }
    h += `</div>`;
    h += `<canvas class="oe-ecurve-canvas" data-ecurve-kind="${kind}" width="300" height="112" aria-label="${esc(label)}: 0 to 2 multiplier over age 0 to 1; drag points, double-click to add a point, right-click a point to delete it"></canvas>`;
    h += `</div>`;
  }
  h += `</div>`;
  return h;
}
function ecCanvasGeom(canvas) {
  const w = Math.max(160, canvas.clientWidth || 300);
  const h = Math.max(80, canvas.clientHeight || 112);
  return { w, h, x0: 26, x1: w - 10, y0: 10, y1: h - 16, yMax: 2 };
}
function ecCanvasPoint(canvas, clientX, clientY) {
  const r = canvas.getBoundingClientRect();
  const g = ecCanvasGeom(canvas);
  const x = clientX - r.left, y = clientY - r.top;
  return { g, x, y, age: clamp((x - g.x0) / (g.x1 - g.x0), 0, 1), value: clamp(((g.y1 - y) / (g.y1 - g.y0)) * g.yMax, 0, g.yMax) };
}
function ecNearestPoint(points, g, x, y) {
  let best = -1, bestD = 10;
  for (let i = 0; i < points.length; i++) {
    const px = g.x0 + clamp(Number(points[i].age) || 0, 0, 1) * (g.x1 - g.x0);
    const py = g.y1 - (clamp(Number(points[i].value) || 0, 0, g.yMax) / g.yMax) * (g.y1 - g.y0);
    const d = Math.hypot(px - x, py - y);
    if (d <= bestD) { bestD = d; best = i; }
  }
  return best;
}
function drawEmitterCurveCanvas(canvas, curve, overridePoints) {
  const g = ecCanvasGeom(canvas);
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  const pw = Math.round(g.w * dpr), ph = Math.round(g.h * dpr);
  if (canvas.width !== pw || canvas.height !== ph) { canvas.width = pw; canvas.height = ph; }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const cs = getComputedStyle(canvas);
  const token = (name, fallback) => cs.getPropertyValue(name).trim() || fallback;
  const bg = token("--spectrum-background-layer-2-color", "Canvas");
  const grid = token("--spectrum-gray-400", "GrayText");
  const line = token("--spectrum-accent-content-color-default", "Highlight");
  const text = token("--spectrum-neutral-subdued-content-color-default", "GrayText");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, g.w, g.h);
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, g.w, g.h);
  const fontStack = cs.getPropertyValue("--spectrum-font-stack").trim() || "sans-serif";
  const fontSize = cs.getPropertyValue("--spectrum-font-size-50").trim() || "10px";
  ctx.font = `${fontSize} ${fontStack}`;
  ctx.textBaseline = "middle";
  ctx.lineWidth = 1;
  ctx.strokeStyle = grid;
  ctx.globalAlpha = 0.55;
  for (let v = 0; v <= 2; v++) {
    const y = Math.round(g.y1 - (v / 2) * (g.y1 - g.y0)) + 0.5;
    ctx.beginPath(); ctx.moveTo(g.x0, y); ctx.lineTo(g.x1, y); ctx.stroke();
    ctx.fillStyle = text; ctx.textAlign = "right";
    ctx.fillText(String(v), g.x0 - 5, y);
  }
  for (const a of [0, 0.5, 1]) {
    const x = Math.round(g.x0 + a * (g.x1 - g.x0)) + 0.5;
    ctx.beginPath(); ctx.moveTo(x, g.y0); ctx.lineTo(x, g.y1); ctx.stroke();
  }
  ctx.globalAlpha = 1;
  ctx.fillStyle = text;
  ctx.textAlign = "left"; ctx.fillText("age 0", g.x0, g.h - 7);
  ctx.textAlign = "right"; ctx.fillText("age 1", g.x1, g.h - 7);
  const pts = Array.isArray(overridePoints) ? overridePoints : curve.points;
  const active = curve.enabled && pts.length > 0;
  ctx.strokeStyle = line;
  ctx.lineWidth = active ? 2 : 1.25;
  ctx.globalAlpha = active ? 1 : 0.55;
  ctx.beginPath();
  for (let i = 0; i <= 64; i++) {
    const a = i / 64;
    const v = pts.length ? ecSample(pts, a) : 1;
    const x = g.x0 + a * (g.x1 - g.x0);
    const y = g.y1 - (clamp(v, 0, g.yMax) / g.yMax) * (g.y1 - g.y0);
    if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  }
  ctx.stroke();
  for (const p of pts) {
    const x = g.x0 + clamp(Number(p.age) || 0, 0, 1) * (g.x1 - g.x0);
    const y = g.y1 - (clamp(Number(p.value) || 0, 0, g.yMax) / g.yMax) * (g.y1 - g.y0);
    ctx.beginPath(); ctx.arc(x, y, 4.2, 0, Math.PI * 2);
    ctx.fillStyle = line; ctx.fill();
    ctx.lineWidth = 1; ctx.strokeStyle = bg; ctx.stroke();
  }
  ctx.globalAlpha = 1;
}
function drawEmitterCurves(root = document) {
  const node = selectedEmitterNode();
  if (!node) return;
  const drag = state.emitterCurveDrag && state.emitterCurveDrag.nodeId === node.id ? state.emitterCurveDrag : null;
  root.querySelectorAll?.(".oe-ecurve-canvas").forEach((canvas) => {
    const kind = canvas.dataset.ecurveKind;
    if (!kind) return;
    const curve = ecCurve(node, kind);
    drawEmitterCurveCanvas(canvas, curve, drag && drag.kind === kind ? drag.points : null);
  });
}
function selectedEmitterNode() {
  if (state.selected?.kind !== "node") return null;
  const node = nodeById(state.selected.id);
  return node && (node.type === "emitter" || node.type === "particle_emitter") ? node : null;
}
function emitterCurveAction(action, kind, preset) {
  const node = selectedEmitterNode();
  if (!node) return false;
  const clip = state.emitterCurveClip || (state.emitterCurveClip = { density: null, temperature: null });
  const kinds = ["density", "temperature"];
  if (action === "copy-both") {
    for (const k of kinds) clip[k] = clone(ecCurve(node, k));
    renderDetails();
    showToast("Copied both emission curves.");
    return true;
  }
  if (action === "paste-both") {
    if (!clip.density && !clip.temperature) return false;
    return applyEdit(() => {
      for (const k of kinds) {
        if (!clip[k]) continue;
        const copy = clone(clip[k]);
        copy.enabled = true;
        node[ecKeyFor(k)] = copy;
      }
    }, { rerender: true });
  }
  const k = kind === "density" || kind === "temperature" ? kind : null;
  if (!k) return false;
  if (action === "copy") { clip[k] = clone(ecCurve(node, k)); renderDetails(); showToast(`Copied the ${k} curve.`); return true; }
  if (action === "paste") {
    if (!clip[k]) return false;
    return applyEdit(() => { const copy = clone(clip[k]); copy.enabled = true; node[ecKeyFor(k)] = copy; }, { rerender: true });
  }
  if (action === "preset") {
    const pts = EMITTER_CURVE_PRESETS[preset];
    if (!pts) return false;
    return applyEdit(() => { node[ecKeyFor(k)] = { enabled: true, points: clone(pts) }; }, { rerender: true });
  }
  if (action === "reset") {
    return applyEdit(() => { node[ecKeyFor(k)] = { enabled: true, points: [{ age: 0, value: 1 }, { age: 1, value: 1 }] }; }, { rerender: true });
  }
  const current = ecCurve(node, k);
  if (action === "add") {
    const value = current.points.length ? ecSample(current.points, 0.5) : 1;
    return applyEdit(() => {
      const c = ecObj(node, k);
      c.points.push({ age: 0.5, value: +clamp(value, 0, 2).toFixed(4) });
      ecSort(c.points);
    }, { rerender: true });
  }
  if (action === "mirror") {
    if (!current.points.length) { showToast("Nothing to mirror: the curve has no points.", "error"); return false; }
    return applyEdit(() => {
      const c = ecObj(node, k);
      c.points = c.points.map((p) => ({ age: Number(p.age), value: +Math.max(0, 2 - Number(p.value)).toFixed(4) }));
      ecSort(c.points);
    }, { rerender: true });
  }
  if (action === "reverse") {
    if (!current.points.length) { showToast("Nothing to reverse: the curve has no points.", "error"); return false; }
    return applyEdit(() => {
      const c = ecObj(node, k);
      c.points = ecSort(c.points.map((p) => ({ age: +(1 - clamp(Number(p.age) || 0, 0, 1)).toFixed(4), value: Number(p.value) })));
    }, { rerender: true });
  }
  return false;
}
function onEmitterCurvePointerDown(e) {
  const canvas = e.target?.closest?.(".oe-ecurve-canvas");
  if (!canvas) return;
  if (e.button !== undefined && e.button !== 0) return;
  const node = selectedEmitterNode();
  if (!node) return;
  const kind = canvas.dataset.ecurveKind;
  const curve = ecCurve(node, kind);
  const at = ecCanvasPoint(canvas, e.clientX, e.clientY);
  const index = ecNearestPoint(curve.points, at.g, at.x, at.y);
  if (index < 0) return;
  e.preventDefault();
  state.emitterCurveDrag = {
    kind, nodeId: node.id, index, pointerId: e.pointerId,
    points: curve.points.map((p) => ({ age: p.age, value: p.value })), moved: false,
  };
  try { canvas.setPointerCapture(e.pointerId); } catch (err) { /* older browsers */ }
}
function onEmitterCurvePointerMove(e) {
  const drag = state.emitterCurveDrag;
  if (!drag || e.pointerId !== drag.pointerId) return;
  const canvas = $(".oe-ecurve-canvas[data-ecurve-kind=\"" + drag.kind + "\"]");
  if (!canvas) return;
  const at = ecCanvasPoint(canvas, e.clientX, e.clientY);
  const age = +at.age.toFixed(3);
  const value = +at.value.toFixed(3);
  const prev = drag.points[drag.index];
  if (prev && prev.age === age && prev.value === value) return;
  drag.points[drag.index] = { age, value };
  drag.moved = true;
  const node = nodeById(drag.nodeId);
  if (node) drawEmitterCurveCanvas(canvas, ecCurve(node, drag.kind), drag.points);
}
function onEmitterCurvePointerUp(e) {
  const drag = state.emitterCurveDrag;
  if (!drag || e.pointerId !== drag.pointerId) return;
  state.emitterCurveDrag = null;
  if (!drag.moved) return;
  const node = nodeById(drag.nodeId);
  if (!node) return;
  const points = ecSort(drag.points.map((p) => ({ age: +clamp(Number(p.age) || 0, 0, 1).toFixed(4), value: +clamp(Number(p.value) || 0, 0, 2).toFixed(4) })));
  applyEdit(() => {
    const c = ecObj(node, drag.kind);
    c.points = points;
  }, { rerender: true, coalesce: `ecurve:${drag.nodeId}:${drag.kind}` });
}
function onEmitterCurveDblClick(e) {
  const canvas = e.target?.closest?.(".oe-ecurve-canvas");
  if (!canvas) return;
  const node = selectedEmitterNode();
  if (!node) return;
  const kind = canvas.dataset.ecurveKind;
  const at = ecCanvasPoint(canvas, e.clientX, e.clientY);
  e.preventDefault();
  applyEdit(() => {
    const c = ecObj(node, kind);
    c.points.push({ age: +at.age.toFixed(3), value: +at.value.toFixed(3) });
    ecSort(c.points);
  }, { rerender: true });
}
function onEmitterCurveContextMenu(e) {
  const canvas = e.target?.closest?.(".oe-ecurve-canvas");
  if (!canvas) return;
  const node = selectedEmitterNode();
  if (!node) return;
  const kind = canvas.dataset.ecurveKind;
  const curve = ecCurve(node, kind);
  const at = ecCanvasPoint(canvas, e.clientX, e.clientY);
  const index = ecNearestPoint(curve.points, at.g, at.x, at.y);
  if (index < 0) return;
  e.preventDefault();
  applyEdit(() => {
    const c = ecObj(node, kind);
    c.points.splice(index, 1);
  }, { rerender: true });
}

function detailsForEmitter(node) {
  const linked = shapeNodeFor(node);
  let h = "";
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Emission</div>`;
  h += rangeRow(node, "rate", "Rate", 0, 3, 0.01, "Multiplier on emitted fuel and density. Zero turns the emitter off.");
  h += rangeRow(node, "fuel", "Fuel", 0, 6, 0.01, "Fuel injected into the volume. Burning fuel adds heat and smoke.");
  h += rangeRow(node, "temperature", "Temperature", 0, 8, 0.05, "Heat carried into the volume; raises buoyancy and starts combustion.");
  h += rangeRow(node, "weight", "Blend weight", 0, 1, 0.01, "Share of the mix when several emitters fill one cell.");
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Emit velocity</div>`;
  h += rangeRow(node, "velocity.0", "Velocity X", -5, 5, 0.05);
  h += rangeRow(node, "velocity.1", "Velocity Y", -5, 5, 0.05, "Upward launch speed near the source, in m/s.");
  h += rangeRow(node, "velocity.2", "Velocity Z", -5, 5, 0.05);
  h += rangeRow(node, "velocity_rate", "Velocity rate", 0, 5, 0.05);
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Timing</div>`;
  h += rangeRow(node, "start_time", "Start time", 0, 10, 0.05, "Seconds after frame 0 before the emitter starts.");
  const dur = node.duration;
  h += `<p class="oe-section-note spectrum-HelpText">${dur == null ? "Duration: unlimited (runs for the whole session)." : `Duration: ${esc(dur)} s (read from the project; edit in the desktop app).`}</p>`;
  h += `</div>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Shape ${linked ? `(linked: ${esc(linked.name || "Shape")})` : "(fallback)"}</div>`;
  if (linked) {
    h += `<p class="oe-section-note spectrum-HelpText">This emitter reads the Shape node wired into its Shape pin. These rows edit that node.</p>`;
    h += shapeKindRows(linked, "", true);
    h += shapeTransformRows(linked, "");
    h += `<div class="oe-btn-row"><button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS" type="button" data-action="select-node" data-node-id="${linked.id}">Open Shape node</button></div>`;
  } else {
    h += `<p class="oe-section-note spectrum-HelpText">No Shape node is wired in. These rows edit the emitter's own fallback shape.</p>`;
    h += shapeKindRows(node, "shape.", true);
    h += shapeTransformRows(node, "shape.");
  }
  h += `</div>`;
  if (node.type === "emitter") {
    h += emitterCurvesHtml(node);
    h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Flame sheet and soot</div>`;
  h += paramRange(node, "flame_sheet", "Flame sheet", 0, 1, 0.01, 0, "Thin reaction sheet above the emitter: 0 off, 1 full strength.");
  h += paramRange(node, "sheet_speed", "Sheet speed", 0, 6, 0.01, 1, "Rise speed of the flame sheet along Y, in metres per second.");
  h += paramRange(node, "sheet_height", "Sheet height", 0, 1.5, 0.01, 0.25, "Height of the flame sheet above the emitter base, in metres.");
  h += paramRange(node, "lean_angle", "Lean angle", -45, 45, 0.5, 0, "Lean of the emitter path in degrees from vertical; the base stays on the emitter shape.");
    h += paramRange(node, "soot", "Soot", 0, 2, 0.01, 0, "Soot made by the flame sheet: darkens the smoke and adds ember glow.");
    h += `</div>`;
  }
  return h;
}

function detailsForShape(node) {
  let h = "";
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Shape</div>`;
  h += shapeKindRows(node, "", true);
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Transform and falloff</div>`;
  h += shapeTransformRows(node, "");
  h += `</div>`;
  return h;
}

// ---------- Radiance sky HDR (see sky-hdr.js) ----------
function hdrStatusText() {
  const r = renderNode();
  const path = String(r?.sky_hdr ?? "").trim();
  if (!path) return "Sky HDR: empty. The gradient sky is used.";
  const slot = state.hdrSlot;
  if (slot.path !== path) return `Sky HDR: waiting to load ${path}`;
  if (slot.loading) return `Sky HDR: loading ${path}...`;
  if (slot.error) return `Sky HDR error: ${slot.error}`;
  if (slot.bands) {
    const b = slot.bands;
    const f = (c) => `(${c.map((v) => v.toFixed(3)).join(", ")})`;
    return `Sky HDR: loaded ${path} (${b.width}x${b.height}); top ${f(b.top)}, horizon ${f(b.horizon)}, bottom ${f(b.bottom)}.`;
  }
  return `Sky HDR: waiting to load ${path}`;
}
function refreshHdrStatus() {
  const el = typeof document !== "undefined" ? document.getElementById("render-hdr-status") : null;
  if (!el) return;
  el.textContent = hdrStatusText();
  const slot = state.hdrSlot;
  el.classList.toggle("is-error", Boolean(slot.error));
  el.classList.toggle("is-ok", Boolean(slot.bands) && !slot.loading && !slot.error);
}
function syncSkyHdr() {
  const r = renderNode();
  const path = String(r?.sky_hdr ?? "").trim();
  if (state.hdrSlot.path === path) return;
  const token = ++state.hdrToken;
  if (!path) {
    state.hdrSlot = { path: "", loading: false, error: "", bands: null };
    state.renderDirty = true; state.lastRenderAt = 0;
    refreshHdrStatus();
    return;
  }
  const cached = state.hdrCache[path];
  if (cached && !cached.loading) {
    state.hdrSlot = { path, loading: false, error: cached.error || "", bands: cached.bands || null };
    state.renderDirty = true; state.lastRenderAt = 0;
    state.renderer?.resetHistory?.();
    refreshHdrStatus();
    return;
  }
  state.hdrSlot = { path, loading: true, error: "", bands: null };
  refreshHdrStatus();
  (async () => {
    try {
      const res = await fetch(hdrUrlFor(path), { cache: "no-cache" });
      if (!res.ok) throw new Error(`sky HDR file is missing: ${path} (HTTP ${res.status})`);
      // Stream the scanlines from the response body; only fall back to one
      // buffer when the browser has no readable body stream.
      let bands;
      if (res.body && typeof res.body.getReader === "function") {
        bands = (await parseSkyHdrStream(res.body, path)).bands;
      } else {
        bands = await parseSkyHdr(new Uint8Array(await res.arrayBuffer()), path);
      }
      state.hdrCache[path] = { bands, error: "" };
      if (token !== state.hdrToken) return;
      state.hdrSlot = { path, loading: false, error: "", bands };
    } catch (err) {
      const error = String((err && err.message) || err);
      state.hdrCache[path] = { bands: null, error };
      if (token !== state.hdrToken) return;
      state.hdrSlot = { path, loading: false, error, bands: null };
    }
    state.renderDirty = true; state.lastRenderAt = 0;
    state.renderer?.resetHistory?.();
    refreshHdrStatus();
  })();
}

function detailsForRender(node) {
  let h = "";
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Look</div><p class="oe-section-note spectrum-HelpText">These rows are the Render node's own parameters from the .ember project.</p>`;
  h += rangeRow(node, "exposure", "Exposure", 0.2, 4, 0.01, "Brightness of the rendered frame before the tone map.");
  h += rangeRow(node, "emission_strength", "Emission strength", 0, 2, 0.005, "How bright hot gas and flame glow.");
  h += rangeRow(node, "smoke_absorption", "Smoke absorption", 0, 6, 0.05, "How thick the smoke hides the background and the flame.");
  h += rangeRow(node, "smoke_fire_split", "Smoke/fire split", 0, 1, 0.02, "Emissive/absorption split, 0 to 1: keeps the hot flame core bright and lets cooler smoke above carry the absorption.");
  h += rangeRow(node, "scatter_amount", "Scatter amount", 0, 2, 0.02, "Key light scattered by the smoke.");
  h += rangeRow(node, "ambient_light", "Ambient light", 0, 0.3, 0.002);
  h += rangeRow(node, "vignette_intensity", "Vignette", 0, 1, 0.01);
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Key light</div>`;
  h += rangeRow(node, "light_azimuth", "Light azimuth", -180, 180, 1, "Degrees around the vertical axis.");
  h += rangeRow(node, "light_elevation", "Light elevation", 5, 85, 1, "Degrees above the horizon.");
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Background</div>`;
  h += colorRow(node, "background_top", "Top colour");
  h += colorRow(node, "background_bottom", "Bottom colour");
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Ground and sky</div>`;
  h += paramSelect(node, "ground_material", "Ground material", Object.entries(GROUND_PRESETS).map(([value, p]) => ({ value, label: p.label })), "studio", "Studio is neutral grey, Concrete is cool cast concrete, Charred is dark ash. Colours, roughness and checker contrast match the desktop GroundMaterial presets.");
  h += paramToggle(node, "shadow_catcher", "Shadow catcher", false, "Draw the floor only as a shadow catcher: the volume shadow darkens the sky and the floor itself is invisible.", false);
  h += paramText(node, "sky_hdr", "Sky HDR", "assets/samples/sky_dusk.hdr", "Radiance .hdr file for the sky bands. A bare file name loads from the web build's hdr/ folder (sky_dusk.hdr is bundled); the project keeps the path you type.");
  h += `<p id="render-hdr-status" class="oe-section-note spectrum-HelpText oe-hdr-status">${esc(hdrStatusText())}</p>`;
  h += `</div>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Browser solver and render</div>`;
  h += `<p class="oe-section-note spectrum-HelpText">Web-only settings. This page runs the CPU reference solver in WebAssembly, not the desktop GPU solver. On software GL (no GPU) HDR bloom and temporal accumulation start off to keep the interactive frame budget; turn them on with the switches below.</p>`;
  const rid = addBinding({
    kind: "select", label: "Grid resolution", rerender: false,
    get: () => String(state.web.resolution),
    set: (v) => { state.web.resolution = normalizeResolution(v); syncWeb(); },
  });
  h += selectHtml(rid, "Grid resolution", RESOLUTIONS.map((r) => ({ value: r, label: `${r}³ (${r === 24 ? "fastest" : r === 48 ? "default showcase" : r === 32 ? "fast" : `${(r * r * r).toLocaleString("en-US")} cells${r >= 56 ? " · slow" : ""}${r > 72 ? " · above 72³, memory-checked" : ""}`})` })), state.web.resolution, "Cells per axis of the 3D grid. Grids above 64³ are allowed up to the device ceiling: 192 bytes/cell, capped at 12.5% of the memory the browser reports, and the grid must fit the WebGL max 3D texture size. A grid over the ceiling is refused before allocation and the message shows the bytes it needs. Changing it restarts the run.");
  const qid = addBinding({
    kind: "select", label: "Render quality", rerender: false,
    get: () => state.web.quality,
    set: (v) => { state.web.quality = QUALITY_NAMES.includes(v) ? v : "auto"; syncWeb(); resizeCanvas(); },
  });
  h += selectHtml(qid, "Render quality", [{ value: "auto", label: "Auto" }, { value: "low", label: "Low" }, { value: "medium", label: "Medium" }, { value: "high", label: "High" }], state.web.quality, "Raymarch steps and render scale. Auto picks for the screen and the graphics device.");
  const sceneId = addBinding({
    kind: "toggle", label: "Scene", rerender: false,
    get: () => state.web.scene !== false,
    set: (v) => { state.web.scene = Boolean(v); syncWeb(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${sceneId}" title="Checker ground, horizon sky, fog and shadows in the viewport">Scene (ground and sky)</label>
    <span class="spectrum-Switch-control">
      <input id="${sceneId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${sceneId}"${state.web.scene !== false ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
  const bloomId = addBinding({
    kind: "toggle", label: "HDR bloom", rerender: false,
    get: () => state.web.bloom !== false,
    set: (v) => { state.web.bloom = Boolean(v); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${bloomId}" title="HDR bloom: bright-pass blur from the WebGL 2 HDR scene buffer added back over highlights">HDR bloom</label>
    <span class="spectrum-Switch-control">
      <input id="${bloomId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${bloomId}"${state.web.bloom !== false ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
  const temporalId = addBinding({
    kind: "toggle", label: "Temporal accumulation", rerender: false,
    get: () => state.web.temporal !== false,
    set: (v) => { state.web.temporal = Boolean(v); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${temporalId}" title="Temporal accumulation: blend the current WebGL 2 frame with the previous frame (0.8 history weight) to steady raymarch noise">Temporal accumulation</label>
    <span class="spectrum-Switch-control">
      <input id="${temporalId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${temporalId}"${state.web.temporal !== false ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
  const selfShadowId = addBinding({
    kind: "toggle", label: "Density self-shadow", rerender: false,
    get: () => state.web.selfShadow !== false,
    set: (v) => { state.web.selfShadow = Boolean(v); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${selfShadowId}" title="Density-weighted self-shadow toward the key light in the WebGL 2 beauty and Scattering passes: smoke between each sample and the light blocks the light. Off gives the same image as before v0.61.0; WebGL 1 is unchanged.">Density self-shadow</label>
    <span class="spectrum-Switch-control">
      <input id="${selfShadowId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${selfShadowId}"${state.web.selfShadow !== false ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
  const selfShadowHalfId = addBinding({
    kind: "toggle", label: "Half-res density shadow", rerender: false,
    get: () => state.web.selfShadowHalf === true,
    set: (v) => { state.web.selfShadowHalf = Boolean(v); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += `<div class="oe-row-toggle spectrum-Switch">
    <label class="spectrum-Switch-label" for="${selfShadowHalfId}" title="March density self-shadow toward the key light from a baked half-resolution transmittance volume sampled from the solver density: fewer texture reads in the beauty shader, approximate penumbra from the half grid. Off keeps the full-resolution density march and is the default for quality. WebGL 1 is unchanged.">Half-res density shadow</label>
    <span class="spectrum-Switch-control">
      <input id="${selfShadowHalfId}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${selfShadowHalfId}"${state.web.selfShadowHalf === true ? " checked" : ""}>
      <span class="spectrum-Switch-track" aria-hidden="true"></span>
    </span>
  </div>`;
  const selfShadowStepsSpec = {
    kind: "range", label: "Self-shadow steps", min: 0, max: 16, step: 1, decimals: 0,
    get: () => clamp(Number.isFinite(Number(state.web.selfShadowSteps)) ? Math.round(Number(state.web.selfShadowSteps)) : 4, 0, 16),
    set: (v) => { state.web.selfShadowSteps = clamp(Math.round(Number(v) || 0), 0, 16); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  };
  const ssid = addBinding(selfShadowStepsSpec);
  const ssv = String(selfShadowStepsSpec.get());
  h += `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${ssid}" title="Extra density taps per shaded sample and per volume-light shadow march toward the key light; 0 or the switch above turns density self-shadow off, and 0 turns volume-light shadow off">Self-shadow steps</label></div>
    <div class="oe-row-inputs"><input id="${ssid}" class="oe-range spectrum-Slider-input" type="range" data-bind="${ssid}" min="0" max="16" step="1" value="${ssv}" aria-label="Self-shadow steps">
    <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${ssid}" min="0" max="16" step="1" value="${ssv}" aria-label="Self-shadow steps value" inputmode="numeric"></span></div></div>`;
  const motionSpec = {
    kind: "range", label: "Motion blur shutter (frames)", min: 0, max: 2, step: 0.01, decimals: 2,
    get: () => clamp(Number.isFinite(Number(state.web.motionShutter)) ? Number(state.web.motionShutter) : 0, 0, 4),
    set: (v) => { state.web.motionShutter = clamp(Number(v) || 0, 0, 4); syncWeb(); state.renderer?.resetHistory?.(); state.renderDirty = true; state.lastRenderAt = 0; },
  };
  const mid = addBinding(motionSpec);
  const mv = motionSpec.get().toFixed(2);
  h += `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${mid}" title="Motion blur shutter length in frames for the WebGL 2 beauty pass: 0 is off and keeps the old image exactly; 0.5 blurs across half a frame using the velocity/depth pass. WebGL 1 is unchanged.">Motion blur shutter (frames)</label></div>
    <div class="oe-row-inputs"><input id="${mid}" class="oe-range spectrum-Slider-input" type="range" data-bind="${mid}" min="0" max="2" step="0.01" value="${mv}" aria-label="Motion blur shutter (frames)">
    <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${mid}" min="0" max="2" step="0.01" value="${mv}" aria-label="Motion blur shutter (frames) value" inputmode="decimal"></span></div></div>`;
  const tid = addBinding({
    kind: "select", label: "Tone map", rerender: false,
    get: () => state.web.tonemap,
    set: (v) => { state.web.tonemap = TONEMAPS.includes(v) ? v : "aces"; syncWeb(); state.renderDirty = true; state.lastRenderAt = 0; },
  });
  h += selectHtml(tid, "Tone map", TONEMAPS.map((t) => ({ value: t, label: TONEMAP_LABELS[t] })), state.web.tonemap, "Tone map for the Render view and the PNG and flipbook exports.");
  const gammaSpec = {
    kind: "range", label: "Gamma", min: 1, max: 3, step: 0.01, decimals: 2,
    get: () => clamp(Number.isFinite(Number(state.web.gamma)) && state.web.gamma !== null ? Number(state.web.gamma) : num(renderNode()?.gamma, 2.2), 1, 3),
    set: (v) => { state.web.gamma = clamp(Number(v) || 2.2, 1, 3); syncWeb(); state.renderDirty = true; state.lastRenderAt = 0; },
  };
  const gid = addBinding(gammaSpec);
  const gv = gammaSpec.get().toFixed(2);
  h += `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${gid}" title="Display gamma after the tone map">Gamma</label></div>
    <div class="oe-row-inputs"><input id="${gid}" class="oe-range spectrum-Slider-input" type="range" data-bind="${gid}" min="1" max="3" step="0.01" value="${gv}" aria-label="Gamma">
    <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${gid}" min="1" max="3" step="0.01" value="${gv}" aria-label="Gamma value" inputmode="decimal"></span></div></div>`;
  const aid = addBinding({
    kind: "select", label: "AOV", rerender: false,
    get: () => state.web.aov,
    set: (v) => setAov(v),
  });
  h += selectHtml(aid, "AOV", AOVS.map((a) => ({ value: a, label: AOV_LABELS[a] })), state.web.aov, "Render pass shown in the viewport and written by the PNG, flipbook and EXR exports. All thirteen desktop passes, including Pressure and Six Point, are drawn by the WebGL 2 renderer; WebGL 1 draws the four base views plus Pressure and Six Point from 8-bit field atlases and falls back to Render for Emission, Motion Vector, Depth, Normal, Shadow, Scattering and Fuel.");
  h += `<div class="oe-aov-panel" role="group" aria-label="AOV pass quick pick">
    <div class="oe-aov-head"><span class="spectrum-FieldLabel">AOV pass</span><span class="oe-aov-note">${aovNoteText(state.renderer && state.renderer.api, state.web.aov)}</span></div>
    <div class="oe-aov-grid">${AOVS.map((a) => `<button class="spectrum-ActionButton spectrum-ActionButton--sizeS oe-aov-btn${state.web.aov === a ? " is-active" : ""}" type="button" data-action="set-aov" data-aov="${a}" aria-pressed="${state.web.aov === a ? "true" : "false"}" title="${esc(AOV_HINTS[a] || AOV_LABELS[a])}">${esc(AOV_LABELS[a])}</button>`).join("")}</div>
    <p class="oe-aov-hint">${esc(AOV_HINTS[state.web.aov] || "")}</p>
  </div>`;
  const dnodes = domainNodes();
  if (dnodes.length > 1) {
    const did = addBinding({
      kind: "select", label: "Domain view", rerender: false,
      get: () => String(state.web.domainView),
      set: (v) => applyDomainView(Number(v) || 0),
    });
    const dopts = [{ value: "0", label: "Composite" }, ...dnodes.map((d, i) => ({ value: String(i + 1), label: `${d.name || `Domain ${i + 1}`} (${d.resolution ?? "?"}³, ${d.blend ?? "replace"})` })), { value: "255", label: "Boxes" }];
    h += selectHtml(did, "Domain view", dopts, String(state.web.domainView), "Dynamic simulation domains: the blended composite, one domain alone, or the boxes.");
  }
  h += `</div>`;
  const lightNodes = webLightNodes(graph());
  const lightPlan = webLightPlan(graph(), state.web.volumeLightsOff || {});
  const gl1 = state.renderer?.api === "webgl1";
  h += `<div class="oe-section spectrum-Disclosure" id="oe-volume-lights"><div class="oe-section-title spectrum-Disclosure-title">Volume lights</div>`;
  h += `<p class="oe-section-note spectrum-HelpText">Render Settings volume-light list for the browser viewport. Volume Light, Point Light, Spot Light and Directional Light graph nodes feed the web light list; Ambient nodes are shown and skipped because they are uniform fill. Up to four enabled lights are packed (limit ${WEB_VOLUME_LIGHT_LIMIT}) with four density shadow taps each${gl1 ? "; WebGL 1 has no volumetric light pass, so this list is saved but not drawn" : ""}.</p>`;
  if (!lightNodes.length) {
    h += `<p class="oe-section-note spectrum-HelpText oe-volume-lights-empty">No light nodes in this project. Add a Volume Light, Point Light, Spot Light, Directional Light or Ambient node to light the smoke.</p>`;
  } else {
    for (const n of lightNodes) {
      const off = state.web.volumeLightsOff?.[n.id] === true;
      const on = lightIsOn(n) && !off;
      const lid = addBinding({
        kind: "toggle", label: `${LIGHT_TYPE_LABELS[n.type] || "Light"} ${n.name || n.id}`, rerender: false,
        get: () => on,
        set: (v) => {
          state.web.volumeLightsOff = { ...(state.web.volumeLightsOff || {}), [n.id]: !v };
          syncWeb();
          state.source = null;
          state.renderDirty = true; state.lastRenderAt = 0;
          state.renderer?.resetHistory?.();
          renderDetails();
        },
      });
      const kindLabel = n.type === "volume_light" ? String(n.kind || "point") : (LIGHT_TYPE_LABELS[n.type] || n.type);
      const label = `${esc(n.name || `${LIGHT_TYPE_LABELS[n.type] || "Light"} ${n.id}`)} · ${esc(kindLabel)}`;
      h += `<div class="oe-row-toggle spectrum-Switch"><label class="spectrum-Switch-label" for="${lid}">${label}</label><span class="spectrum-Switch-control"><input id="${lid}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${lid}"${on ? " checked" : ""}><span class="spectrum-Switch-track" aria-hidden="true"></span></span></div>`;
    }
    if (lightPlan.skipped > 0) {
      h += `<p class="oe-section-note spectrum-HelpText oe-volume-lights-limit">${lightPlan.packed.length} of ${lightPlan.totalOn} lights packed; ${lightPlan.skipped} skipped because the web shader packs at most four volume lights.</p>`;
    } else {
      h += `<p class="oe-section-note spectrum-HelpText oe-volume-lights-limit">${lightPlan.packed.length} volume light${lightPlan.packed.length === 1 ? "" : "s"} packed of four slots.</p>`;
    }
    if (lightPlan.skippedReasons.length) {
      const reasons = lightPlan.skippedReasons.map((r) => `${r.name || LIGHT_TYPE_LABELS[r.type] || r.type} (${r.message})`).join("; ");
      h += `<p class="oe-section-note spectrum-HelpText oe-volume-lights-skipped">Not packed: ${esc(reasons)}.</p>`;
    }
  }
  h += `</div>`;
  h += `<div class="oe-btn-row"><button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-action="reset-camera"><span data-icon="screen-full"></span> Reset camera</button></div>`;
  h += `</div>`;
  return h;
}

function detailsForForce(node) {
  const kind = String(node.kind || "turbulence");
  const mask = node.mask && typeof node.mask === "object" ? node.mask : {};
  let h = "";
  h += `<p class="oe-section-note spectrum-HelpText">Force nodes linked to the Simulation node run on the smoke volume: a volume force is applied on the CPU fields in every substep after advection when wired into the Simulation node (the GPU force pass runs in the same place). Falloff shape picks box, sphere or cylinder bounds. Particle mode shapes only CPU particle sprites.</p>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Force</div>`;
  h += paramSelect(node, "kind", "Kind", FORCE_KIND_OPTIONS, "turbulence", "Force kind. The rows below change with the kind.", true);
  h += paramSelect(node, "mode", "Mode", FORCE_MODE_OPTIONS, "both", "Volume runs in the solver, Particles on the CPU puffs, Volume and particles runs in both.");
  h += paramRange(node, "strength", "Strength", -8, 8, 0.01, 1, "Force strength. Negative values push the other way.");
  h += paramRange(node, "position.0", "Position X", -1.1, 1.1, 0.01, 0, "Centre of the force region in the 2.16 m box.");
  h += paramRange(node, "position.1", "Position Y", -1.1, 1.1, 0.01, 0);
  h += paramRange(node, "position.2", "Position Z", -1.1, 1.1, 0.01, 0);
  h += paramRange(node, "size.0", "Size X", 0.02, 2.4, 0.01, 1, "Region size. A sphere uses Size X / 2 as its radius; a cylinder along Y uses Size X / 2 as radius and Size Y as height.");
  h += paramRange(node, "size.1", "Size Y", 0.02, 2.4, 0.01, 1);
  h += paramRange(node, "size.2", "Size Z", 0.02, 2.4, 0.01, 1);
  h += paramRange(node, "falloff", "Falloff", 0, 1, 0.01, 0.5, "Soft edge of the force region.");
  h += paramSelect(node, "falloff_shape", "Falloff shape", FORCE_SHAPE_OPTIONS, "box", "Box uses Size X/Y/Z; Sphere is a ball of radius Size X / 2; Cylinder is a cylinder along Y of radius Size X / 2 and height Size Y.");
  h += paramSelect(node, "falloff_mode", "Inverse falloff", FORCE_FALLOFF_OPTIONS, "smooth", "How a swirl or pull fades with distance from its centre.");
  h += `</div>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Kind settings</div>`;
  if (kind === "wind") {
    h += paramRange(node, "direction.0", "Direction X", -1, 1, 0.01, 1);
    h += paramRange(node, "direction.1", "Direction Y", -1, 1, 0.01, 0);
    h += paramRange(node, "direction.2", "Direction Z", -1, 1, 0.01, 0);
  } else if (kind === "vortex") {
    h += paramRange(node, "axis.0", "Axis X", -1, 1, 0.01, 0);
    h += paramRange(node, "axis.1", "Axis Y", -1, 1, 0.01, 1);
    h += paramRange(node, "axis.2", "Axis Z", -1, 1, 0.01, 0);
    h += paramRange(node, "radius", "Radius", 0.02, 1.5, 0.01, 1, "Radius of the swirl, in metres.");
    h += paramRange(node, "pull", "Pull", -3, 3, 0.01, 0, "Radial pull towards or away from the vortex axis.");
  } else if (kind === "drag") {
    h += `<p class="oe-section-note spectrum-HelpText">Drag damps the velocity inside the region; Strength sets how strongly it slows the smoke.</p>`;
  } else if (kind === "turbulence") {
    const freqGet = () => { const f = Number(node.frequency); return clamp(Number.isFinite(f) && f > 0 ? f : (Number.isFinite(Number(node.scale)) && Number(node.scale) > 0 ? Number(node.scale) : 0.3), 0.01, 4); };
    const fid = addBinding({ kind: "range", label: "Frequency (1/m)", hint: "Curl-noise frequency in cycles per metre.", min: 0.01, max: 4, step: 0.01, decimals: 2, get: freqGet, set: (v) => { node.frequency = v; } });
    const fv = freqGet().toFixed(2);
    h += `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${fid}" title="Curl-noise frequency in cycles per metre.">Frequency (1/m)</label></div>
      <div class="oe-row-inputs"><input id="${fid}" class="oe-range spectrum-Slider-input" type="range" data-bind="${fid}" min="0.01" max="4" step="0.01" value="${fv}" aria-label="Frequency (1/m)">
      <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${fid}" min="0.01" max="4" step="0.01" value="${fv}" aria-label="Frequency (1/m) value" inputmode="decimal"></span></div></div>`;
    h += paramRange(node, "time_scale", "Time scale", 0, 4, 0.01, 1, "Multiplier on the noise time; the browser advances it by Speed each step.");
    h += paramToggle(node, "animated", "Animated", true, "Evolve the turbulence field over time; off keeps a steady field.", false);
    h += paramRange(node, "speed", "Speed", 0, 4, 0.01, 1, "How fast the noise pattern moves through the region.");
    h += paramRange(node, "octaves", "Octaves", 1, 4, 1, 2, "Number of noise octaves the browser CPU force pass sums.");
    h += paramRange(node, "seed", "Seed", 0, 999, 1, 0, "Seed of the turbulence field.");
  } else if (kind === "line") {
    h += paramRange(node, "direction.0", "Direction X", -1, 1, 0.01, 1);
    h += paramRange(node, "direction.1", "Direction Y", -1, 1, 0.01, 0);
    h += paramRange(node, "direction.2", "Direction Z", -1, 1, 0.01, 0);
    h += paramRange(node, "length", "Segment length", 0.02, 2, 0.01, 0.6, "Half-length of the push line, in metres.");
    h += paramRange(node, "radius", "Radius", 0.02, 1.5, 0.01, 1, "Radius around the line where the push applies.");
  } else if (kind === "toroidal") {
    h += paramRange(node, "axis.0", "Axis X", -1, 1, 0.01, 0);
    h += paramRange(node, "axis.1", "Axis Y", -1, 1, 0.01, 1);
    h += paramRange(node, "axis.2", "Axis Z", -1, 1, 0.01, 0);
    h += paramRange(node, "radius", "Radius", 0.02, 1.5, 0.01, 1, "Radius of the swirl ring.");
    h += paramRange(node, "swirl", "Swirl", -3, 3, 0.01, 0.6, "Tangential push around the ring.");
    h += paramRange(node, "pull", "Pull", -3, 3, 0.01, 0, "Push towards or away from the ring.");
  } else if (kind === "point_push") {
    h += paramRange(node, "radius", "Radius", 0.02, 2, 0.01, 1, "Reach of the point push.");
    h += paramRange(node, "pull", "Pull", -3, 3, 0.01, 1, "Positive pushes away from the point; negative pulls in.");
  } else if (kind === "vector_field") {
    h += paramRange(node, "scale", "Size", 0.01, 4, 0.01, 0.3, "Cell size of the fixed noise direction field, in metres.");
    h += paramRange(node, "octaves", "Octaves", 1, 4, 1, 2);
    h += paramRange(node, "seed", "Seed", 0, 999, 1, 0);
  } else if (kind === "vorticles") {
    h += paramRange(node, "vorticles", "Vorticles", 1, 32, 1, 12, "Number of small vortices; the browser CPU force pass caps it at 32.");
    h += paramRange(node, "vorticle_size", "Size", 0.02, 0.8, 0.01, 0.18, "Radius of one vorticle, in metres.");
    h += paramRange(node, "spin", "Spin", -1, 1, 0.01, 0.7);
  }
  h += `</div>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Mask</div>`;
  h += paramToggle(mask, "velocity.0", "Velocity X", true, "Let the force change the X velocity.");
  h += paramToggle(mask, "velocity.1", "Velocity Y", true, "Let the force change the Y velocity.");
  h += paramToggle(mask, "velocity.2", "Velocity Z", true, "Let the force change the Z velocity.");
  h += paramToggle(mask, "temperature", "Temperature", true, "Let the force change temperature.");
  h += paramToggle(mask, "density", "Density", true, "Let the force change smoke density.");
  h += `</div>`;
  return h;
}

function colliderKindOf(node) {
  const kind = String(node.kind || (node.type === "cylinder_collider" ? "cylinder" : "box"));
  return COLLIDER_KIND_OPTIONS.some((o) => o.value === kind) ? kind : "box";
}
function detailsForCollider(node) {
  const kind = colliderKindOf(node);
  let h = "";
  h += `<p class="oe-section-note spectrum-HelpText">Colliders clear their cells before every solver step. Drag the outline in the viewport to move the collider; drag the round handles to resize it.</p>`;
  h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Collider</div>`;
  h += paramSelect(node, "kind", "Kind", COLLIDER_KIND_OPTIONS, kind, "Solid shape. Box, Sphere and Cylinder have resize handles; Plane and Mesh only move.", true);
  if (kind === "box") {
    h += paramRange(node, "size.0", "Size X", 0.02, 4, 0.01, 0.4);
    h += paramRange(node, "size.1", "Size Y", 0.02, 4, 0.01, 0.4);
    h += paramRange(node, "size.2", "Size Z", 0.02, 4, 0.01, 0.4);
  } else if (kind === "sphere") {
    h += paramRange(node, "radius", "Radius", 0.01, 2, 0.01, 0.2);
  } else if (kind === "plane") {
    h += paramRange(node, "size.0", "Size X", 0.05, 4, 0.01, 0.4);
    h += paramRange(node, "size.2", "Size Z", 0.05, 4, 0.01, 0.4);
    h += paramRange(node, "radius", "Half thickness", 0.01, 0.5, 0.005, 0.2);
    h += paramRange(node, "normal.0", "Normal X", -1, 1, 0.01, 0);
    h += paramRange(node, "normal.1", "Normal Y", -1, 1, 0.01, 1);
    h += paramRange(node, "normal.2", "Normal Z", -1, 1, 0.01, 0);
  } else if (kind === "cylinder") {
    h += paramRange(node, "radius", "Radius", 0.01, 2, 0.01, 0.2);
    h += paramRange(node, "size.1", "Height", 0.02, 4, 0.01, 0.4);
    h += paramRange(node, "axis.0", "Axis X", -1, 1, 0.01, 0);
    h += paramRange(node, "axis.1", "Axis Y", -1, 1, 0.01, 1);
    h += paramRange(node, "axis.2", "Axis Z", -1, 1, 0.01, 0);
  } else {
    h += `<p class="oe-section-note spectrum-HelpText">Mesh colliders take their shape from an OBJ file or primitive shape in the project. The browser clears their cells with the project compiler; the outline is a placeholder box of the saved size.</p>`;
    h += paramRange(node, "size.0", "Size X", 0.02, 4, 0.01, 0.4);
    h += paramRange(node, "size.1", "Size Y", 0.02, 4, 0.01, 0.4);
    h += paramRange(node, "size.2", "Size Z", 0.02, 4, 0.01, 0.4);
  }
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Transform</div>`;
  h += paramRange(node, "position.0", "Position X", -1.1, 1.1, 0.01, 0);
  h += paramRange(node, "position.1", "Position Y", -1.1, 1.1, 0.01, 0);
  h += paramRange(node, "position.2", "Position Z", -1.1, 1.1, 0.01, 0);
  h += paramRange(node, "rotation.0", "Rotation X", -180, 180, 1, 0, "Degrees about X, applied before Y and Z.");
  h += paramRange(node, "rotation.1", "Rotation Y", -180, 180, 1, 0);
  h += paramRange(node, "rotation.2", "Rotation Z", -180, 180, 1, 0);
  h += `</div><div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">General</div>`;
  if (kind === "box") {
    h += paramToggle(node, "open", "Open face", false, "Remove one side of the box so smoke can pass through.");
    if (node.open) h += paramSelect(node, "side", "Open side", COLLIDER_SIDE_OPTIONS, "0", "Which box face is removed.", false, true);
  }
  h += paramRange(node, "thickness", "Thickness", 0, 0.3, 0.005, 0, "Wall thickness in metres; 0 is a solid body.");
  h += paramRange(node, "gravity", "Gravity pull", -4, 4, 0.05, 0, "Extra downward pull near the collider surface for particle puffs.");
  h += paramRange(node, "bounce", "Bounce", 0, 1, 0.01, 0);
  h += paramRange(node, "friction", "Friction", 0, 1, 0.01, 0.2);
  h += paramToggle(node, "kill_on_contact", "Kill on contact", false, "Remove particle puffs that touch the collider.");
  h += paramToggle(node, "one_way", "One way", false, "Block particles only while they move against the collider normal.");
  h += paramToggle(node, "preview", "Show outline", true, "Draw the outline and handles over the viewport.", false);
  const colId = addBinding({
    kind: "color", label: "Outline colour",
    get: () => arr3(node.colour, [0.95, 0.47, 0.16]),
    set: (rgb) => { node.colour = rgb.map((v) => +v.toFixed(4)); },
  });
  h += `<div class="oe-color-row"><label class="spectrum-FieldLabel" for="${colId}">Outline colour</label><input id="${colId}" class="oe-color spectrum-ColorSwatch" type="color" data-bind="${colId}" value="${rgbToHex(arr3(node.colour, [0.95, 0.47, 0.16]))}"></div>`;
  h += `</div>`;
  return h;
}

function importLoadHtml(node) {
  const id = Number(node.id);
  const isCamera = node.type === "camera_import";
  const loaded = state.importLoaded.get(id);
  const accept = isCamera ? ".json,application/json" : ".mid,.midi,.json,audio/midi,application/json";
  let h = `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Load local file</div>`;
  h += `<p class="oe-section-note spectrum-HelpText">${isCamera ? "Reads a local camera JSON file in this page: position [x,y,z], target [x,y,z] and fov (or field_of_view / fov_degrees), 1 to 170 degrees. The desktop reads the saved path from the project folder; the browser cannot, so choose the file here. Loaded data is not saved; choose the file again after reopening the project." : "Reads a local .mid Standard MIDI File (header, first tempo event, track names and notes) or a JSON note list [{\u0022time\u0022:s,\u0022channel\u0022:0..15,\u0022note\u0022:0..127,\u0022velocity\u0022:0..1}] in this page. The desktop reads the saved path from the project folder; the browser cannot, so choose the file here. Loaded data is not saved; choose the file again after reopening the project."}</p>`;
  h += `<label class="spectrum-FieldLabel" for="import-node-file">${isCamera ? "Camera JSON file" : "MIDI or note JSON file"}</label>`;
  h += `<input id="import-node-file" class="spectrum-Text-input oe-text" type="file" data-node-file="${id}" accept="${accept}" aria-label="${isCamera ? "Choose camera JSON file" : "Choose MIDI or note JSON file"}">`;
  if (loaded && loaded.error) {
    h += `<div class="spectrum-InLineAlert spectrum-InLineAlert--negative oe-info-box" role="alert" id="oe-import-error"><p class="oe-section-note spectrum-HelpText">${esc(loaded.error)}</p></div>`;
  } else if (loaded && loaded.kind === "camera" && loaded.value) {
    const v = loaded.value;
    h += `<p class="oe-section-note spectrum-HelpText oe-node-value" id="oe-import-value">Loaded ${esc(loaded.fileName)}: position (${v.position.map((x) => x.toFixed(2)).join(", ")}) · target (${v.target.map((x) => x.toFixed(2)).join(", ")}) · ${v.field_of_view.toFixed(1)}°</p>`;
    const pose = cameraShotPose(v);
    if (pose && node.enabled !== false) {
      h += `<p class="oe-section-note spectrum-HelpText" id="oe-import-applied">Viewport camera applied: yaw ${pose.yaw.toFixed(3)}, pitch ${pose.pitch.toFixed(3)}, zoom ${pose.zoom.toFixed(3)}, field of view ${pose.field_of_view.toFixed(1)}°. The browser orbit keeps its target at the volume centre; the imported target is shown above.</p>`;
    } else if (node.enabled === false) {
      h += `<p class="oe-section-note spectrum-HelpText">Enabled is off, so the loaded shot is shown but not applied to the viewport camera.</p>`;
    }
  } else if (loaded && loaded.kind === "midi" && loaded.value) {
    const v = loaded.value;
    h += `<p class="oe-section-note spectrum-HelpText oe-node-value" id="oe-import-value">Loaded ${esc(loaded.fileName)}: ${v.tempo.toFixed(1)} bpm · ${v.notes.length} note(s) · ${v.tracks.length} track(s)${v.tracks.length ? ` · ${esc(v.tracks.join(", "))}` : ""} · parsed ${v.sourceBytes ?? 0} byte(s) · ${v.runtimeBytes ?? midiRuntimeBytes(v)} runtime byte(s)</p>`;
    const shown = v.notes.slice(0, 3).map((n) => `time ${n.time.toFixed(3)} s, channel ${n.channel}, note ${n.note}, velocity ${n.velocity.toFixed(2)}, length ${n.length.toFixed(3)} s`).join("; ");
    if (shown) h += `<p class="oe-section-note spectrum-HelpText">First notes: ${esc(shown)}</p>`;
  } else {
    h += `<p class="oe-section-note spectrum-HelpText" id="oe-import-value">No local file loaded in this page yet.</p>`;
  }
  h += `</div>`;
  return h;
}

function applyCameraImport(shot) {
  const pose = cameraShotPose(shot);
  if (!pose) return;
  state.camera = { ...state.camera, yaw: pose.yaw, pitch: pose.pitch, zoom: pose.zoom, fov: pose.field_of_view };
  state.renderDirty = true;
  state.lastRenderAt = 0;
}

function meshImportLoadHtml(node) {
  const id = Number(node.id);
  const loaded = state.importLoaded.get(id);
  const path = String(node.mesh?.path || "").trim();
  const geometry = path ? state.sessionMeshes[path] : null;
  let h = `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">Viewport mesh file</div>`;
  h += `<p class="oe-section-note spectrum-HelpText">Reads a local OBJ file in this page and draws its triangles in the viewport through the render worker, using the Rendering rows and the mesh Offset/Scale placement. The desktop reads the saved path from the project folder; the browser cannot. Mesh bytes are not saved: choose the file again after reopening the project or reloading the page.</p>`;
  h += `<label class="spectrum-FieldLabel" for="import-mesh-node-file">OBJ file</label>`;
  h += `<input id="import-mesh-node-file" class="spectrum-Text-input oe-text" type="file" data-node-file="${id}" accept=".obj,text/plain" aria-label="Choose OBJ file">`;
  if (loaded && loaded.error) {
    h += `<div class="spectrum-InLineAlert spectrum-InLineAlert--negative oe-info-box" role="alert" id="oe-mesh-import-error"><p class="oe-section-note spectrum-HelpText">${esc(loaded.error)}</p></div>`;
  } else if (geometry) {
    const bounds = geometry.boundsMin.map((v, i) => `${v.toFixed(2)}..${geometry.boundsMax[i].toFixed(2)}`).join(", ");
    const parsed = geometry.sourceBytes ?? geometry.parsedBytes ?? 0;
    h += `<p class="oe-section-note spectrum-HelpText oe-node-value" id="oe-mesh-view-status">Loaded ${esc(path)}: ${geometry.triangleCount} triangle(s), parsed ${parsed} byte(s), ${geometry.bytes} runtime byte(s), bounds ${esc(bounds)}. Runtime-only bytes; the viewport draws it while Show in viewport is on${node.show_in_viewport === false ? " (currently off)" : ""}.</p>`;
  } else if (path) {
    h += `<p class="oe-section-note spectrum-HelpText" id="oe-mesh-view-status">Saved path ${esc(path)}: mesh bytes are not loaded in this page, so the viewport draws no mesh. Choose the OBJ file to draw it.</p>`;
  } else {
    h += `<p class="oe-section-note spectrum-HelpText" id="oe-mesh-view-status">No OBJ file loaded in this page yet.</p>`;
  }
  h += `</div>`;
  return h;
}

function parseImportEntry(node, data, name) {
  const kind = node.type === "camera_import" ? "camera" : "midi";
  try {
    const value = kind === "camera"
      ? parseCameraFile(new TextDecoder("utf-8", { fatal: true }).decode(data), name)
      : parseMidiFile(data, name);
    if (kind === "midi") {
      value.sourceBytes = data.length;
      value.runtimeBytes = midiRuntimeBytes(value);
    }
    return { kind, fileName: name, error: null, value };
  } catch (err) {
    return { kind, fileName: name, error: String(err && err.message ? err.message : err), value: null };
  }
}

function nodeImportSummary(id) {
  const entry = state.importLoaded.get(Number(id));
  if (!entry) return null;
  return { kind: entry.kind, fileName: entry.fileName || "", error: entry.error || null, value: entry.value ? clone(entry.value) : null };
}

function loadNodeImportEntry(node, entry) {
  state.importLoaded.set(Number(node.id), entry);
  if (entry.kind === "camera" && !entry.error && node.enabled !== false) applyCameraImport(entry.value);
  renderDetails();
  showToast(entry.error ? `Import failed: ${entry.error}` : `Loaded ${entry.fileName}.`, entry.error ? "error" : "ok");
  return nodeImportSummary(node.id);
}

async function loadMeshNodeEntry(node, data, name) {
  const fileName = name || "imported.obj";
  try {
    const out = await importMeshBytes(data, { nodeId: Number(node.id), meshPath: fileName });
    const entry = { kind: "mesh", fileName, error: null, value: { triangles: out.mesh.triangles, boundsMin: out.mesh.boundsMin, boundsMax: out.mesh.boundsMax, info: out.info } };
    state.importLoaded.set(Number(node.id), entry);
    renderDetails();
    showToast(`Loaded ${fileName}: ${out.mesh.triangles} triangle(s).`, "ok");
    return nodeImportSummary(node.id);
  } catch (err) {
    const entry = { kind: "mesh", fileName, error: String(err && err.message ? err.message : err), value: null };
    state.importLoaded.set(Number(node.id), entry);
    renderDetails();
    showToast(`Import failed: ${entry.error}`, "error");
    return nodeImportSummary(node.id);
  }
}

async function loadNodeImportFile(node, file) {
  const data = new Uint8Array(await file.arrayBuffer());
  if (node.type === "mesh_import" || node.type === "import") return loadMeshNodeEntry(node, data, file.name || "imported.obj");
  return loadNodeImportEntry(node, parseImportEntry(node, data, file.name || "file"));
}

function loadNodeImportBytes(id, bytes, name) {
  const node = nodeById(Number(id));
  if (!node) throw new Error("import node not found");
  const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  if (node.type === "mesh_import" || node.type === "import") return loadMeshNodeEntry(node, data, name || "imported.obj");
  return loadNodeImportEntry(node, parseImportEntry(node, data, name || "file"));
}

function detailsForGeneric(node) {
  const schema = NODE_SCHEMAS[node.type];
  if (!schema) return detailsForOther(node);
  const defaults = schema.defaults || {};
  const fallbackAt = (path, fallback) => { const v = getPath(defaults, path); return v === undefined ? fallback : v; };
  let h = `<p class="oe-section-note spectrum-HelpText">${esc(schema.description || "")}</p>`;
  h += `<p class="oe-info">${esc(genericNodeNote(node.type))}</p>`;
  if (node.type === "camera_import" || node.type === "midi_import") h += importLoadHtml(node);
  if (node.type === "mesh_import" || node.type === "import") h += meshImportLoadHtml(node);
  h += targetWiringHtml(node);
  if (isColourNode(node)) {
    const value = colourNodeValue(graph(), node);
    h += `<p class="oe-section-note spectrum-HelpText oe-node-value" id="oe-colour-value">Evaluated colour graph value: ${esc(JSON.stringify(value))}</p>`;
  }
  if (isEvaluatedNode(node)) {
    const value = nodeMathValue(node);
    const frame = Math.round(state.frame || 0);
    h += `<p class="oe-section-note spectrum-HelpText oe-node-value" id="oe-node-value">Evaluated value at frame ${frame} (${nodeValueFps()} fps): ${esc(formatNodeValue(value))}</p>`;
    const sec = schema.sections.find((x) => x.title === "Source remap");
    if (sec) {
      // Source remap is applied by modulatorValue() with the desktop maths;
      // a missing source node reads 0 before the remap.
      h += `<p class="oe-section-note spectrum-HelpText">Source remap is applied in the browser: the chosen source parameter is read and mapped through Input range, Response curve, Output range and Clamp min/max, as on desktop. A missing source node reads 0 before the remap.</p>`;
    }
  }
  for (const sec of schema.sections || []) {
    if (!sec.fields || !sec.fields.length) continue;
    h += `<div class="oe-section spectrum-Disclosure"><div class="oe-section-title spectrum-Disclosure-title">${esc(sec.title || "Parameters")}</div>`;
    for (const f of sec.fields) {
      const label = String(f.label || f.path);
      const hint = String(f.hint || "");
      const title = hint ? ` title="${esc(hint)}"` : "";
      if (f.kind === "range" || f.kind === "number") {
        const isRange = f.kind === "range";
        const step = Number(f.step) > 0 ? Number(f.step) : 1;
        const min = Number.isFinite(Number(f.min)) ? Number(f.min) : (isRange ? 0 : -1e9);
        const max = Number.isFinite(Number(f.max)) ? Number(f.max) : (isRange ? 1 : 1e9);
        const decimals = Number.isFinite(Number(f.decimals)) ? Math.max(0, Math.min(6, Number(f.decimals))) : Math.max(0, Math.min(4, (String(step).split(".")[1] || "").length));
        const def = fallbackAt(f.path, isRange ? min : 0);
        const get = () => { const v = Number(getPath(node, f.path)); return clamp(Number.isFinite(v) ? v : Number(def) || 0, min, max); };
        const id = addBinding({ kind: "range", label, hint, min, max, step, decimals, get, set: (v) => setPath(node, f.path, v) });
        const v = String(+get().toFixed(decimals));
        if (isRange) {
          h += `<div class="oe-row spectrum-Slider spectrum-Slider--sizeM"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${title}>${esc(label)}</label></div>
            <div class="oe-row-inputs"><input id="${id}" class="oe-range spectrum-Slider-input" type="range" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)}">
            <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-num" type="number" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)} value" inputmode="decimal"></span></div></div>`;
        } else {
          h += `<div class="oe-row spectrum-Text"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${title}>${esc(label)}</label></div>
            <span class="spectrum-NumberField spectrum-NumberField--sizeS"><input id="${id}" class="spectrum-NumberField-input oe-num" type="number" data-bind="${id}" min="${min}" max="${max}" step="${step}" value="${v}" aria-label="${esc(label)}" inputmode="decimal"></span></div>`;
        }
      } else if (f.kind === "toggle") {
        const def = Boolean(fallbackAt(f.path, false));
        const get = () => { const v = getPath(node, f.path); return v === undefined ? def : Boolean(v); };
        const id = addBinding({ kind: "toggle", label, hint, get, set: (v) => setPath(node, f.path, v) });
        h += `<div class="oe-row-toggle spectrum-Switch"><label class="spectrum-Switch-label" for="${id}"${title}>${esc(label)}</label>
          <span class="spectrum-Switch-control"><input id="${id}" class="spectrum-Switch-input" type="checkbox" role="switch" data-bind="${id}"${get() ? " checked" : ""}><span class="spectrum-Switch-track" aria-hidden="true"></span></span></div>`;
      } else if (f.kind === "select") {
        const opts = (f.options || []).map((o) => ({ value: String(o.value), label: String(o.label ?? o.value) }));
        if (!opts.length) continue;
        const def = fallbackAt(f.path, f.options[0].value);
        const numeric = Boolean(f.numeric);
        const get = () => String(getPath(node, f.path) ?? def);
        const id = addBinding({ kind: "select", label, hint, get, set: (v) => setPath(node, f.path, numeric ? Number(v) : v) });
        h += selectHtml(id, label, opts, get(), hint);
      } else if (f.kind === "text") {
        const def = String(fallbackAt(f.path, ""));
        const get = () => String(getPath(node, f.path) ?? def);
        const id = addBinding({ kind: "text", label, hint, get, set: (v) => setPath(node, f.path, v) });
        h += `<div class="oe-row spectrum-Text"><div class="oe-row-head"><label class="spectrum-FieldLabel" for="${id}"${title}>${esc(label)}</label></div>
          <input id="${id}" class="spectrum-Text-input oe-text" type="text" data-bind="${id}" value="${esc(get())}" placeholder="${esc(def)}" aria-label="${esc(label)}" spellcheck="false" autocomplete="off"></div>`;
      } else if (f.kind === "color") {
        const def = arr3(fallbackAt(f.path, [0.5, 0.5, 0.5]), [0.5, 0.5, 0.5]);
        const get = () => arr3(getPath(node, f.path), def);
        const id = addBinding({ kind: "color", label, hint, get, set: (rgb) => setPath(node, f.path, rgb.map((v) => +v.toFixed(4))) });
        h += `<div class="oe-color-row"><label class="spectrum-FieldLabel" for="${id}"${title}>${esc(label)}</label><input id="${id}" class="oe-color spectrum-ColorSwatch" type="color" data-bind="${id}" value="${rgbToHex(get())}"></div>`;
      }
    }
    h += `</div>`;
  }
  h += `<div class="oe-btn-row"><button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-action="reset-node-defaults"><span data-icon="sync"></span> Reset to defaults</button></div>`;
  return h;
}
function detailsForOther(node) {
  const meta = nodeMeta(node.type);
  const supported = {
    collider: "Collider nodes are voxelised and clear their cells before every solver step.",
    cylinder_collider: "Collider nodes are voxelised and clear their cells before every solver step.",
    volume_mask: "Mask nodes scale emitted density and heat where the mask covers the emitter.",
    force: "Force nodes linked to the Simulation node run on the smoke volume in the browser (all nine kinds, channel mask, box falloff, region cut and mask-chain strength scale) in every substep after advection, the same place as the GPU force pass. A force set to particle mode shapes only the CPU particle sprites.",
  }[node.type];
  const note = supported || `This node is kept in the project for the desktop app. The browser build does not draw or run a ${esc(meta.label)} node.`;
  return `<p class="oe-info">${note}</p>
    <div class="oe-info-box"><strong>Read-only here.</strong> The desktop app edits every parameter of this node. In the browser build, select the Simulation, an Emitter, a Shape or the Render node to edit the scene.</div>`;
}

// Replace the details panel and tag its inputs with a generation token. Chromium
// fires a `change` event when a focused, edited number field is removed by the
// re-render; that stale event must not resolve against the new panel's bindings.
// Spectrum 2 slider fill: the accent part of the track follows the value.
function syncSliderFill(el) {
  if (!el || el.type !== "range") return;
  const min = Number(el.min || 0), max = Number(el.max || 100), v = Number(el.value);
  const pct = max > min && Number.isFinite(v) ? clamp((v - min) / (max - min), 0, 1) * 100 : 0;
  el.style.setProperty("--oe-fill", `${pct.toFixed(2)}%`);
}
// Wire the generated property groups: slider fills and the S2 Disclosure
// headings (click a heading to fold its group, Enter or Space on the keyboard).
function initDetailsControls(root) {
  root.querySelectorAll('input[type="range"]').forEach(syncSliderFill);
  root.querySelectorAll(".spectrum-Disclosure-title").forEach((title) => {
    if (title.dataset.bound) return;
    title.dataset.bound = "1";
    title.setAttribute("role", "button");
    title.setAttribute("tabindex", "0");
    title.setAttribute("aria-expanded", "true");
    const toggle = () => {
      const sec = title.closest(".oe-section");
      if (!sec) return;
      const collapsed = sec.classList.toggle("is-collapsed");
      title.setAttribute("aria-expanded", collapsed ? "false" : "true");
    };
    title.addEventListener("click", toggle);
    title.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } });
  });
  drawEmitterCurves(root);
}
function applyDetailsHtml(details, html) {
  state.detailsGen = (state.detailsGen || 0) + 1;
  const gen = String(state.detailsGen);
  details.innerHTML = html;
  details.querySelectorAll("[data-bind]").forEach((el) => { el.dataset.gen = gen; });
  initDetailsControls(details);
}

function renderDetails() {
  state.bindings = [];
  const details = $("#details");
  const g = graph();
  if (!g || !state.selected) { applyDetailsHtml(details, ""); return; }
  if (state.selected.kind === "link") {
    const link = g.links[state.selected.index];
    const src = link ? nodeById(link.from?.node) : null;
    const dst = link ? nodeById(link.to?.node) : null;
    $("#details-title").textContent = "Wire";
    $("#details-type").textContent = link?.from?.pin?.kind ? `${link.from.pin.kind} wire` : "wire";
    applyDetailsHtml(details, link
      ? `<p class="oe-info">${esc(src?.name || "node")} → ${esc(dst?.name || "node")} (${esc(link.from?.pin?.kind || "link")}).</p>
         <div class="oe-info-box">Wires feed links into a node's input pins. Remove the selected wire with Delete. A Simulation node accepts emitter, force, collider and mask wires; an Emitter accepts a shape wire; the Render node accepts simulation and scene wires.</div>
         <div class="oe-btn-row"><button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-action="delete-selection"><span data-icon="trash"></span> Delete wire</button></div>`
      : `<p class="oe-info">This wire is no longer in the graph.</p>`);
    return;
  }
  let node = nodeById(state.selected.id);
  if (!node) { state.selected = { kind: "node", id: simNode()?.id }; node = nodeById(state.selected.id); }
  if (!node) { applyDetailsHtml(details, ""); return; }
  const meta = nodeMeta(node.type);
  $("#details-title").textContent = node.name || meta.label;
  $("#details-type").textContent = meta.label;
  let html;
  if (node.type === "simulation") html = detailsForSim(node);
  else if (node.type === "emitter" || node.type === "particle_emitter") html = detailsForEmitter(node);
  else if (node.type === "shape") html = detailsForShape(node);
  else if (node.type === "render") html = detailsForRender(node);
  else if (node.type === "force") html = detailsForForce(node);
  else if (node.type === "collider" || node.type === "cylinder_collider") html = detailsForCollider(node);
  else if (NODE_SCHEMAS[node.type]) html = detailsForGeneric(node);
  else html = detailsForOther(node);
  applyDetailsHtml(details, html);
}

// ---------- state sync with the engine ----------
function syncWeb() {
  const web = { version: 1, resolution: state.web.resolution, quality: state.web.quality, tonemap: state.web.tonemap, aov: state.web.aov, domainView: state.web.domainView, scene: state.web.scene !== false, bloom: state.web.bloom !== false, temporal: state.web.temporal !== false, selfShadow: state.web.selfShadow !== false, selfShadowSteps: clamp(Number.isFinite(Number(state.web.selfShadowSteps)) ? Math.round(Number(state.web.selfShadowSteps)) : 4, 0, 16), selfShadowHalf: state.web.selfShadowHalf === true, motionShutter: clamp(Number.isFinite(Number(state.web.motionShutter)) ? Number(state.web.motionShutter) : 0, 0, 4), volumeLightsOff: { ...(state.web.volumeLightsOff || {}) }, vdbUnitScale: Number.isFinite(Number(state.web.vdbUnitScale)) && Number(state.web.vdbUnitScale) > 0 ? Number(state.web.vdbUnitScale) : 1, vdbUpAxis: String(state.web.vdbUpAxis || "y").toLowerCase() === "z" ? "z" : "y" };
  if (Number.isFinite(Number(state.web.gamma)) && state.web.gamma !== null) web.gamma = Number(state.web.gamma);
  state.project.web = web;
}
function aovView() {
  const mode = AOV_MODES[state.web.aov];
  return mode == null ? state.view : mode;
}
function toneMapIndex() {
  const index = TONEMAPS.indexOf(state.web.tonemap);
  return index < 0 ? 0 : index;
}
function domainNodes() {
  const sim = simNode();
  return Array.isArray(sim?.domains) ? sim.domains : [];
}
function applyDomainView(view) {
  const next = view === 255 ? 255 : clamp(Math.round(Number(view) || 0), 0, Math.max(0, domainNodes().length));
  state.web.domainView = next;
  syncWeb();
  try { state.engine.setDomainView(next); } catch (err) { state.web.domainView = 0; }
  if (state.secondEngine) {
    // The picker lists the primary domains; keep the second engine on its
    // composite view when the selected index does not exist there.
    const count = typeof state.secondEngine.domainCount === "function" ? state.secondEngine.domainCount() : 0;
    const valid = next === 0 || next === 255 || (next >= 1 && next <= count);
    try { state.secondEngine.setDomainView(valid ? next : 0); } catch (err) {}
  }
  state.fieldsDirty = true;
  state.renderDirty = true;
  state.lastRenderAt = 0;
  if (state.solver.enabled) {
    solverPost("view", { view: state.web.domainView }).then(() => updateReadout()).catch((err) => workerFailed(err));
  }
}
function projectForEngine() {
  return JSON.stringify({ ...state.project, document: clone(state.project.document), history: { undo: [], redo: [] }, web: undefined });
}
import { applyGenericWrites } from "./node-math.js";
// Probe helper: the graph the Rust web engine compiles for the current frame
// (runtime copy with generic modulator writes applied). The engine itself
// applies these per step in Engine::step_once, so projectForEngine sends the
// stored graph unchanged.
function syncSecondEngine(json, res, mode = "update") {
  let secondJson = null;
  try { secondJson = secondSimulationProject(JSON.parse(json)); } catch (err) { secondJson = null; }
  const wasActive = state.secondActive;
  state.secondActive = Boolean(secondJson);
  if (!secondJson || !state.secondEngine) return;
  const needLoad = mode === "load" || !wasActive || !state.secondLoaded || state.secondEngine.res() !== res;
  if (needLoad) {
    state.secondEngine.loadProject(secondJson, res);
    // A newly activated second solver starts at frame 0; advance it to the
    // primary solver's current frame so Blend mixes the same timeline frame.
    const target = state.engine ? state.engine.frame() : 0;
    if (target > 0) state.secondEngine.step(target);
  } else state.secondEngine.updateProject(secondJson);
  // Keep a newly activated second engine on the primary's selected domain
  // view (Boxes 255 clears it too); fall back to composite when the picker
  // index does not exist on the second engine.
  const view = Number(state.web.domainView) || 0;
  const count = typeof state.secondEngine.domainCount === "function" ? state.secondEngine.domainCount() : 0;
  const valid = view === 0 || view === 255 || (view >= 1 && view <= count);
  try { state.secondEngine.setDomainView(valid ? view : 0); } catch (err) {}
  state.secondLoaded = true;
}
function projectWithModulation() {
  const document = clone(state.project.document);
  if (document && document.graph) applyGenericWrites(document.graph, state.frame || 0, nodeValueFps());
  return JSON.stringify({ ...state.project, document, history: { undo: [], redo: [] }, web: undefined });
}
function snapshot() {
  return { document: clone(state.project.document), render: clone(state.project.render || {}), web: clone(state.web) };
}
function restoreSnapshot(snap) {
  state.project.document = clone(snap.document);
  state.project.render = clone(snap.render);
  state.web = clone(snap.web);
  syncWeb();
}
function applyProject() {
  const json = projectForEngine();
  try {
    const resChanged = state.engine.res() !== state.web.resolution;
    if (resChanged) {
      state.engine.loadProject(json, state.web.resolution);
      state.frame = 0;
      state.substeps = 0;
      state.renderer?.clearVolume();
    } else {
      state.engine.updateProject(json);
    }
    syncSecondEngine(json, state.web.resolution, resChanged ? "load" : "update");
    state.fieldsDirty = true;
    state.renderDirty = true;
    state.lastRenderAt = 0;
    state.sceneNote = "";
    syncSkyHdr();
    if (state.solver.enabled) {
      if (resChanged) {
        state.solver.stats = zeroStats();
        state.solver.payload = null;
        solverPost("load", { json, res: state.web.resolution }).then(() => updateReadout()).catch((err) => workerFailed(err));
      } else {
        solverPost("update", { json }).catch((err) => workerFailed(err));
      }
    }
    return null;
  } catch (err) {
    return err.message || String(err);
  }
}
function applyEdit(mutator, opts = {}) {
  const before = snapshot();
  mutator();
  const error = applyProject();
  if (error) {
    restoreSnapshot(before);
    applyProject();
    state.sceneNote = "Grid refused: " + shortError(error);
    showToast("Edit rejected: " + shortError(error), "error");
    if (opts.structural) renderGraph();
    renderDetails();
    updateChrome();
    return false;
  }
  const now = performance.now();
  const key = opts.coalesce || null;
  const last = state.lastEdit;
  if (!(key && last && last.key === key && now - last.time < 900)) {
    state.undo.push(before);
    if (state.undo.length > 60) state.undo.shift();
    state.redo.length = 0;
  }
  state.lastEdit = { key, time: now };
  if (opts.structural) { renderGraph(); renderDetails(); }
  else if (opts.rerender) renderDetails();
  updateChrome();
  refreshColourSummary();
  refreshNodeSummary();
  return true;
}
function refreshColourSummary() {
  const el = document.getElementById("oe-colour-value");
  if (!el) return;
  const node = state.selected?.kind === "node" ? nodeById(state.selected.id) : null;
  if (!node || !isColourNode(node)) return;
  el.textContent = `Evaluated colour graph value: ${JSON.stringify(colourNodeValue(graph(), node))}`;
}
function refreshNodeSummary() {
  const node = state.selected?.kind === "node" ? nodeById(state.selected.id) : null;
  if (!node || !isVolumeNode(node.type)) return;
  const value = nodeMathValue(node);
  if (value === null) return;
  const el = document.getElementById("oe-node-value");
  if (el) el.textContent = `Evaluated value at frame ${state.frame || 0} (${nodeValueFps()} fps): ${formatNodeValue(value)}`;
  const card = document.querySelector(`#graph .g-node[data-node="${node.id}"] .g-type`);
  if (card) card.textContent = nodeSubtitle(node, nodeMeta(node.type)).slice(0, 23);
}
function undo() {
  if (!state.undo.length) return;
  pause();
  state.redo.push(snapshot());
  restoreSnapshot(state.undo.pop());
  state.lastEdit = null;
  applyProject();
  afterHistoryJump();
}
function redo() {
  if (!state.redo.length) return;
  pause();
  state.undo.push(snapshot());
  restoreSnapshot(state.redo.pop());
  state.lastEdit = null;
  applyProject();
  afterHistoryJump();
}
function afterHistoryJump() {
  if (state.selected?.kind === "node" && !nodeById(state.selected.id)) state.selected = { kind: "node", id: simNode()?.id };
  if (state.selected?.kind === "link" && state.selected.index >= (graph()?.links.length || 0)) state.selected = { kind: "node", id: simNode()?.id };
  if (state.engine.res() !== state.web.resolution) resizeCanvas();
  renderGraph(); renderDetails(); updateChrome();
}

// ---------- look and render ----------
function keyedValue(path, fallback, frame = state.frame || 0) {
  const v = state.engine?.timelineValue ? state.engine.timelineValue(path, frame) : NaN;
  return Number.isFinite(v) ? v : fallback;
}
function timelineOf() {
  const doc = state.project?.document;
  if (!doc) return null;
  if (!doc.timeline || typeof doc.timeline !== "object") doc.timeline = { start: 0, end: 119, fps: 60, looping: false, keys: [] };
  const tl = doc.timeline;
  if (!Array.isArray(tl.keys)) tl.keys = [];
  tl.start = Math.max(0, Math.round(num(tl.start, 0)));
  tl.end = Math.max(tl.start, Math.round(num(tl.end, 119)));
  tl.fps = Math.max(1, Math.round(num(tl.fps, 60)));
  tl.looping = Boolean(tl.looping);
  tl.snap = tl.snap !== false;
  tl.snap_step = Math.max(1, Math.round(num(tl.snap_step, 1)));
  tl.loop_in = tl.loop_in === null || tl.loop_in === undefined || tl.loop_in === "" ? null : clamp(Math.round(Number(tl.loop_in) || 0), tl.start, tl.end);
  tl.loop_out = tl.loop_out === null || tl.loop_out === undefined || tl.loop_out === "" ? null : clamp(Math.round(Number(tl.loop_out) || 0), tl.start, tl.end);
  return tl;
}
function timelineParam(path) { return TIMELINE_PARAMS.find((p) => p.path === path) || TIMELINE_PARAMS[0]; }
// Any path with keys can be drawn, including paths loaded from a desktop file
// that the browser menu does not list. Known menu parameters keep their slider
// range; other paths get a range from their own keys.
function curveParamInfo(path) {
  const known = TIMELINE_PARAMS.find((p) => p.path === path);
  if (known) return known;
  const tl = timelineOf();
  const values = (tl?.keys || []).filter((k) => k.path === path).map((k) => Number(k.value) || 0);
  const min = values.length ? Math.min(...values) : 0;
  const max = values.length ? Math.max(...values) : 1;
  const pad = Math.max(0.1, (max - min) * 0.25, Math.abs(max) * 0.25);
  return { path, label: path, min: min - pad, max: max + pad, step: 0.01, fallback: true };
}
// The #tl-path select stores "<scope>|<path>". The scope names the node group
// shown in the menu; the key path written to the .ember timeline is the path.
function timelinePathOf(value) { return String(value || "").split("|")[1] || TIMELINE_VOLUME_PARAMS[0].path; }
function timelineScopeOf(value) { return String(value || "").split("|")[0] || "volume"; }
// The project timeline is plain .ember JSON here; the Rust side evaluates it.
const TIMELINE_INTERPS = ["linear", "smooth", "step", "bezier"];
function sortTimelineKeys(tl) {
  tl.keys.sort((a, b) => (a.path === b.path ? Number(a.frame) - Number(b.frame) : (a.path < b.path ? -1 : 1)));
}
function timelineSetKey(path, frame, value, interpolation = "linear") {
  const tl = timelineOf();
  if (!tl) return null;
  const f = Math.round(Number(frame) || 0);
  const existing = tl.keys.find((k) => k.path === path && Number(k.frame) === f);
  if (existing) { existing.value = Number(value); return existing; }
  const interp = TIMELINE_INTERPS.includes(interpolation) ? interpolation : "linear";
  const key = { path, frame: f, value: Number(value), interpolation: interp, handle_in: [0, 0], handle_out: [0, 0] };
  tl.keys.push(key);
  sortTimelineKeys(tl);
  return key;
}
function timelineRemoveKey(path, frame) {
  const tl = timelineOf();
  if (!tl) return false;
  const f = Math.round(Number(frame) || 0);
  const before = tl.keys.length;
  tl.keys = tl.keys.filter((k) => !(k.path === path && Number(k.frame) === f));
  return tl.keys.length !== before;
}
// Same rule as openember_graph::timeline::Timeline::move_key: the key keeps
// its interpolation. The browser also refuses to land on a frame that already
// holds a key of the same path instead of losing one silently. `toValue` is
// the key's new value (the desktop move_key call carries it too).
function timelineMoveKeyValue(path, from, to, toValue) {
  const tl = timelineOf();
  if (!tl) return false;
  const a = Math.round(Number(from) || 0);
  const b = clamp(Math.round(Number(to) || 0), tl.start, tl.end);
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === a);
  if (!key) return false;
  if (b !== a && tl.keys.some((k) => k !== key && k.path === path && Number(k.frame) === b)) return false;
  key.frame = b;
  if (Number.isFinite(Number(toValue))) key.value = Number(toValue);
  sortTimelineKeys(tl);
  return true;
}
function timelineMoveKey(path, from, to) {
  const tl = timelineOf();
  if (!tl) return false;
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === Math.round(Number(from) || 0));
  if (!key) return false;
  return timelineMoveKeyValue(path, from, to, key.value);
}
// Same rule as openember_graph::timeline::Timeline::set_interpolation.
function timelineSetInterpolation(path, frame, kind) {
  const tl = timelineOf();
  if (!tl) return false;
  if (!TIMELINE_INTERPS.includes(kind)) return false;
  const f = Math.round(Number(frame) || 0);
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === f);
  if (!key) return false;
  key.interpolation = kind;
  return true;
}
function timelineInterpolationAt(path, frame) {
  const tl = timelineOf();
  if (!tl) return "linear";
  const f = Math.round(Number(frame) || 0);
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === f);
  return TIMELINE_INTERPS.includes(key?.interpolation) ? key.interpolation : "linear";
}
// Same rule as openember_graph::timeline::Timeline::snap_frame: round to the
// snap step measured from the timeline start, then clamp to the range.
function timelineSnapFrame(frame) {
  const tl = timelineOf();
  const raw = Number(frame) || 0;
  if (!tl) return Math.round(raw);
  if (!tl.snap) return clamp(Math.round(raw), tl.start, tl.end);
  const step = Math.max(1, tl.snap_step || 1);
  const snapped = tl.start + Math.round((raw - tl.start) / step) * step;
  return clamp(snapped, tl.start, tl.end);
}
// Automatic Bezier handles, the same rule as Timeline::auto_handles in
// crates/openember-graph/src/timeline.rs: one third of the gap to each
// neighbour, along the slope through the key. A zero handle means automatic.
function timelineAutoHandles(path, frame) {
  const tl = timelineOf();
  const keys = (tl?.keys || []).filter((k) => k.path === path).sort((a, b) => Number(a.frame) - Number(b.frame));
  const i = keys.findIndex((k) => Number(k.frame) === Number(frame));
  if (i < 0) return [[0, 0], [0, 0]];
  const key = keys[i], before = keys[i - 1], after = keys[i + 1];
  const slope = before && after ? (after.value - before.value) / Math.max(1, after.frame - before.frame)
    : after ? (after.value - key.value) / Math.max(1, after.frame - key.frame)
    : before ? (key.value - before.value) / Math.max(1, key.frame - before.frame) : 0;
  const inDx = before ? (key.frame - before.frame) / 3 : 0;
  const outDx = after ? (after.frame - key.frame) / 3 : 0;
  return [[-inDx, -slope * inDx], [outDx, slope * outDx]];
}
function timelineHandlesOf(path, frame) {
  const tl = timelineOf();
  const key = tl?.keys.find((k) => k.path === path && Number(k.frame) === Number(frame));
  const [autoIn, autoOut] = timelineAutoHandles(path, frame);
  const own = (h, auto) => (Array.isArray(h) && (Number(h[0]) !== 0 || Number(h[1]) !== 0) ? [Number(h[0]), Number(h[1])] : auto);
  return [own(key?.handle_in, autoIn), own(key?.handle_out, autoOut)];
}
function timelineSetHandle(path, frame, out, handle) {
  const tl = timelineOf();
  const key = tl?.keys.find((k) => k.path === path && Number(k.frame) === Number(frame));
  if (!key) return false;
  const h = [Number(handle[0]) || 0, Number(handle[1]) || 0];
  if (out) key.handle_out = h; else key.handle_in = h;
  return true;
}
function timelineResetHandles(path, frame) {
  const tl = timelineOf();
  const key = tl?.keys.find((k) => k.path === path && Number(k.frame) === Number(frame));
  if (!key) return false;
  key.handle_in = [0, 0];
  key.handle_out = [0, 0];
  return true;
}
function timelineLoopRange() {
  const tl = timelineOf();
  if (!tl) return null;
  if (tl.loop_in === null && tl.loop_out === null) return null;
  const a = tl.loop_in ?? tl.start;
  const b = tl.loop_out ?? tl.end;
  return a < b ? [a, b] : null;
}
function timelineSetLoopMark(which) {
  const tl = timelineOf();
  if (!tl) return false;
  const f = clamp(Math.round(state.frame || 0), tl.start, tl.end);
  if (which === "in") {
    if (tl.loop_in === f) { tl.loop_in = null; return true; }
    tl.loop_in = Math.min(f, Math.max(tl.start, tl.end - 1));
    if (tl.loop_out !== null && tl.loop_out <= tl.loop_in) tl.loop_out = tl.loop_in < tl.end ? tl.loop_in + 1 : null;
  } else if (which === "out") {
    if (tl.loop_out === f) { tl.loop_out = null; return true; }
    tl.loop_out = Math.max(f, Math.min(tl.end, tl.start + 1));
    if (tl.loop_in !== null && tl.loop_in >= tl.loop_out) tl.loop_in = tl.loop_out > tl.start ? tl.loop_out - 1 : null;
  } else {
    tl.loop_in = null;
    tl.loop_out = null;
  }
  return true;
}
function timelineSetLoopRange(which, frame) {
  const tl = timelineOf();
  if (!tl) return false;
  const a0 = tl.loop_in ?? tl.start;
  const b0 = tl.loop_out ?? tl.end;
  if (which === "in") tl.loop_in = clamp(frame, tl.start, Math.max(tl.start, b0 - 1));
  else tl.loop_out = clamp(frame, Math.min(tl.end, a0 + 1), tl.end);
  return true;
}
function timelineBaseValue(path) {
  if (path === "camera.fov") return cameraLens(state.camera, cameraNode(), NaN).fov;
  if (path === "render.exposure") return num(renderNode()?.exposure, 1.5);
  if (path === "render.emission") return num(renderNode()?.emission_strength, 0.175);
  if (path === "sim.buoyancy") return num(simNode()?.buoyancy, 1.0);
  if (path === "sim.turbulence") return num(simNode()?.turbulence, 0.0);
  if (path === "sim.vorticity") return num(simNode()?.vorticity_confinement, 0.0);
  const g = graph();
  if (path.startsWith("emitter.")) {
    const scopeId = Number((state.tlScope || "").split(":")[1]);
    const scoped = nodeById(scopeId);
    const node = scoped?.type === "emitter" ? scoped : g?.nodes.find((n) => n.type === "emitter");
    const field = { "emitter.fuel": "fuel", "emitter.rate": "rate", "emitter.temperature": "temperature", "emitter.weight": "weight" }[path];
    return num(node?.[field], DEFAULT_EMITTER[field]);
  }
  if (path.startsWith("particle.") || path.startsWith("burst.")) {
    if (path.startsWith("burst.")) {
      const node = g?.nodes.find((n) => n.type === "burst");
      const fallback = { "burst.fuel": 1, "burst.heat": 2, "burst.weight": 1 }[path] ?? 0;
      const field = { "burst.fuel": "fuel", "burst.heat": "heat" }[path];
      return field ? num(node?.[field], fallback) : fallback;
    }
    const node = g?.nodes.find((n) => n.type === "particle_emitter");
    const fields = { "particle.fuel": ["fuel", 0], "particle.rate": ["rate", 0], "particle.heat": ["heat", 0], "particle.weight": ["weight", 1] }[path] || ["fuel", 0];
    return num(node?.[fields[0]], fields[1]);
  }
  if (path.startsWith("shape.")) {
    const scopeId = Number((state.tlScope || "").split(":")[1]);
    const scoped = nodeById(scopeId);
    const node = scoped?.type === "shape" ? scoped : g?.nodes.find((n) => n.type === "shape");
    const fields = {
      "shape.position.0": ["position", 0], "shape.position.1": ["position", 1], "shape.position.2": ["position", 2],
      "shape.rotation.0": ["rotation", 0], "shape.rotation.1": ["rotation", 1], "shape.rotation.2": ["rotation", 2],
      "shape.scale": ["scale"], "shape.density": ["density"], "shape.temperature": ["temperature"], "shape.velocity": ["emit_velocity"],
    }[path];
    const fallback = fields.length > 1 ? DEFAULT_SHAPE[fields[0]][fields[1]] : DEFAULT_SHAPE[fields[0]];
    const value = fields.length > 1 ? node?.[fields[0]]?.[fields[1]] : node?.[fields[0]];
    return num(value, fallback);
  }
  return 0;
}
function timelineShownValue(path, frame) {
  return keyedValue(path, timelineBaseValue(path), frame);
}
import { colourLook } from "./node-math.js";
function lookFromRender() {
  const r = renderNode() || {};
  const frame = state.frame || 0;
  const baseDt = 1 / Math.max(1, num(simNode()?.frame_rate, 60) || 60);
  const keyedDt = state.engine?.timelineValue ? state.engine.timelineValue("sim.dt", frame) : NaN;
  const base = {
    exposure: clamp(keyedValue("render.exposure", num(r.exposure, 1.5), frame), 0.02, 20),
    emissionStrength: Math.max(0, keyedValue("render.emission", num(r.emission_strength, 0.175), frame)),
    smokeAbsorption: num(r.smoke_absorption, 2.0),
    scatter: r.scattering === false ? 0 : num(r.scatter_amount, 1.0),
    ambient: num(r.ambient_light, 0.04),
    vignette: num(r.vignette_intensity, 0.22),
    gamma: clamp(Number.isFinite(Number(state.web.gamma)) && state.web.gamma !== null ? Number(state.web.gamma) : num(r.gamma, 2.2), 1, 3),
    rampPos: num(r.blackbody_ramp_position, 1.0),
    lightAzimuth: num(r.light_azimuth, -38),
    lightElevation: num(r.light_elevation, 46),
    // 0.75.0 desktop Six Point terms: key direction (zero means use angles),
    // scatter albedo, scatter tint, anisotropy and look on/off.
    keyDirection: arr3(r.key_direction, [0, 0, 0]),
    sixAlbedo: arr3(r.scatter_albedo, [0.88, 0.92, 0.96]),
    sixTint: arr3(r.scatter_color, [1, 1, 1]),
    sixAnisotropy: clamp(num(r.scatter_anisotropy, 0), -0.95, 0.95),
    lookOn: String(r.grade ?? "") !== "legacy",
    shadeOn: (graph()?.nodes || []).some((n) => n.type === "volume_shade"),
    bgTop: arr3(r.background_top, [0.1, 0.13, 0.17]),
    bgBottom: arr3(r.background_bottom, [0.03, 0.04, 0.055]),
    // Scene material presets, shadow catcher and Radiance HDR bands (v0.55.4 parity).
    groundMaterial: GROUND_PRESETS[String(r.ground_material)] ? String(r.ground_material) : "studio",
    groundA: GROUND_PRESETS[String(r.ground_material)]?.color_a ?? GROUND_PRESETS.studio.color_a,
    groundB: GROUND_PRESETS[String(r.ground_material)]?.color_b ?? GROUND_PRESETS.studio.color_b,
    groundRoughness: GROUND_PRESETS[String(r.ground_material)]?.roughness ?? GROUND_PRESETS.studio.roughness,
    groundChecker: GROUND_PRESETS[String(r.ground_material)]?.checker ?? GROUND_PRESETS.studio.checker,
    shadowCatcher: r.shadow_catcher === true,
    skyHdrOn: Boolean(state.hdrSlot.bands && String(r.sky_hdr ?? "").trim() === state.hdrSlot.path),
    skyTop: state.hdrSlot.bands?.top ?? [0.1, 0.13, 0.17],
    skyHorizon: state.hdrSlot.bands?.horizon ?? [0.12, 0.12, 0.14],
    skyBottom: state.hdrSlot.bands?.bottom ?? [0.03, 0.04, 0.055],
    // Scene: checker floor, horizon sky, fog and shadows (Render node / web toggle).
    scene: state.web.scene !== false && state.web.domainView !== 255,
    detail: clamp(num(r.detail_warp, 1.0), 0, 2),
    soot: clamp(num(r.soot_density, 1.0), 0, 4),
    smokeFireSplit: clamp(num(r.smoke_fire_split, 0.0), 0, 1),
    bloom: state.web.bloom !== false,
    temporal: state.web.temporal !== false,
    selfShadow: state.web.selfShadow !== false,
    selfShadowSteps: clamp(Number.isFinite(Number(state.web.selfShadowSteps)) ? Math.round(Number(state.web.selfShadowSteps)) : 4, 0, 16),
    selfShadowHalf: state.web.selfShadowHalf === true,
    selfShadowDistance: 0.65,
    selfShadowStrength: 1.0,
    motionShutter: clamp(Number.isFinite(Number(state.web.motionShutter)) ? Number(state.web.motionShutter) : 0, 0, 4),
    frameSeconds: Number.isFinite(keyedDt) && keyedDt > 0 ? keyedDt : baseDt,
    volumeLights: webVolumeLights(),
  };
  // v0.63.0: the evaluated colour graph drives the viewport look when a colour
  // node is wired into the Render Colour pin; without one the plain Render
  // look stays exactly as it was. colourLook uses desktop colour_map::apply.
  const colourBase = {
    ...base,
    background_top: base.bgTop,
    background_bottom: base.bgBottom,
    shade_colour: [0.88, 0.92, 0.96],
    shade_colour_on: 0,
  };
  const colour = colourLook(graph(), r.id, colourBase);
  const look = { ...base, colourGraph: { changed: false }, flameRamp: { on: 0, ramp: [], source: 0, scale: 1 } };
  if (colour.changed) {
    const c = colour.look;
    look.bgTop = c.background_top;
    look.bgBottom = c.background_bottom;
    look.shadeColour = c.shade_colour;
    look.shadeColourOn = c.shade_colour_on ? 1 : 0;
    look.colourGraph = {
      changed: true,
      ramp: c.ramp.map((point) => point.slice()),
      ramp_blackbody: c.ramp_blackbody,
      ramp_source: c.ramp_source,
      ramp_scale: c.ramp_scale,
      shade_colour: c.shade_colour.slice(),
      shade_colour_on: c.shade_colour_on,
      background_top: c.background_top.slice(),
      background_bottom: c.background_bottom.slice(),
    };
    // 0.64.0: when a wired Colour Ramp (with any map/adjust) supplies the
    // artist ramp, the flame shader samples its four packed points with the
    // desktop colour_map source semantics. Otherwise the blackbody fallback
    // stays on.
    if (c.ramp_blackbody === 0) {
      look.flameRamp = {
        on: 1,
        ramp: c.ramp.map((point) => point.slice()),
        source: c.ramp_source,
        scale: c.ramp_scale,
      };
    }
  }
  const overlayCanvas = state.renderer?.canvas || $("#viewport");
  const overlayW = overlayCanvas?.width || 1;
  const overlayH = overlayCanvas?.height || 1;
  look.meshOverlay = meshOverlayFor(effectiveCamera(effectiveFrameCamera(), overlayW, overlayH), overlayW, overlayH);
  return look;
}
// Desktop light node kinds in the project graph (Volume Light, Point Light,
// Spot Light, Directional Light, Ambient), packed for the WebGL shader.
function webVolumeLights() {
  return webLightPlan(graph(), state.web.volumeLightsOff || {}).packed;
}
function qualityFor() {
  const narrow = $("#canvas-wrap")?.clientWidth < 700 || window.innerWidth < 700;
  if (state.web.quality === "low") return { steps: 28, shadow: 0, scale: 0.5, label: "Low" };
  if (state.web.quality === "medium") return { steps: 48, shadow: 1, scale: 0.75, label: "Medium" };
  if (state.web.quality === "high") return { steps: 88, shadow: 3, scale: 1.0, label: "High" };
  const gl1 = state.renderer?.api === "webgl1";
  const software = state.renderer?.software;
  if (gl1 && software) return { steps: 36, shadow: 0, scale: 0.5, label: "Auto" };
  if (gl1) return { steps: 44, shadow: 1, scale: narrow ? 0.6 : 0.78, label: "Auto" };
  // Software GL draws on the CPU: fewer raymarch steps, one shadow tap and a
  // half-resolution buffer keep playback interactive without a GPU.
  if (software) return { steps: 24, shadow: 1, scale: 0.5, label: "Auto" };
  if (narrow) return { steps: 44, shadow: 1, scale: 0.66, label: "Auto" };
  return { steps: 64, shadow: 2, scale: 1.0, label: "Auto" };
}
function resizeCanvas() {
  const wrap = $("#canvas-wrap");
  if (!wrap || !state.renderer) return;
  const w = wrap.clientWidth;
  const h = wrap.clientHeight;
  if (!w || !h) return;
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const q = qualityFor();
  const capW = 1600;
  let bw = w * dpr * q.scale;
  let bh = h * dpr * q.scale;
  if (bw > capW) { const f = capW / bw; bw *= f; bh *= f; }
  const resized = state.renderer.resize(bw, bh);
  if (resized && typeof resized.catch === "function") resized.catch(() => { /* drawNow reports render worker errors */ });
  state.renderDirty = true;
  state.lastRenderAt = 0;
}
function zeroStats() {
  return { cells: state.engine?.cells?.() || 0, densitySum: 0, densityMax: 0, temperatureSum: 0, temperatureMax: 0, fuelSum: 0, ageSum: 0, ageMax: 0, speedSum: 0, speedMax: 0 };
}
// ---------- solver device limits ----------
function solverLimits() {
  const dl = state.renderer?.deviceLimits?.() || { maxTexture: 2048, deviceMemoryGb: null };
  const memGb = dl.deviceMemoryGb !== null && dl.deviceMemoryGb > 0 ? dl.deviceMemoryGb : 4;
  const budgetGb = Math.min(memGb, 8) / 8;
  const memoryBytes = Math.floor(budgetGb * 1024 * 1024 * 1024);
  return {
    maxTexture: dl.maxTexture,
    memoryBytes,
    deviceMemoryGb: dl.deviceMemoryGb,
    memoryRule: "12.5% of navigator.deviceMemory (fallback 4 GB, cap 8 GB); 192 bytes/cell",
    bytesPerCell: 192,
  };
}
function applyDeviceLimits() {
  const limits = solverLimits();
  state.limits = limits;
  try {
    if (state.engine?.setLimits) state.engine.setLimits(limits.maxTexture, limits.memoryBytes);
    if (state.secondEngine?.setLimits) state.secondEngine.setLimits(limits.maxTexture, limits.memoryBytes);
  } catch (err) {
    state.limitsError = String((err && err.message) || err);
  }
}

// ---------- solver Web Worker ----------
function solverRaw() { return Boolean(state.renderer && state.renderer.api === "webgl1"); }
function solverPost(cmd, args = {}) {
  if (!state.solver.enabled || !state.solver.client) return Promise.resolve(null);
  return state.solver.client.call(cmd, { raw: solverRaw(), ...args }).then((r) => adoptSolverReply(r));
}
function workerFailed(err) {
  if (state.solver.enabled) {
    state.solver.enabled = false;
    state.solver.stepPending = false;
    state.solver.wrapPending = false;
  }
  state.solver.error = String((err && err.message) || err);
  state.busy = false;
  state.fieldsDirty = true;
  showToast("Solver worker stopped, using the main thread: " + shortError(state.solver.error), "error");
}
function adoptSolverReply(r) {
  if (!r) return null;
  state.frame = r.frame;
  state.substeps = r.substeps || 0;
  state.forceCalls = r.forceCalls || 0;
  if (r.steps > 0 && Number.isFinite(r.solveMs)) {
    const ms = r.solveMs / r.steps;
    state.solver.lastSolveMs = ms;
    state.stepMs = state.stepMs ? state.stepMs * 0.75 + ms * 0.25 : ms;
  }
  if (r.stats) state.solver.stats = r.stats;
  if (r.domains) state.solver.domains = r.domains;
  if (r.second !== undefined) state.solver.second = Boolean(r.second);
  if (r.packed) {
    state.solver.payload = { kind: "webgl2", res: r.packed.res, cells: r.packed.cells, fields: r.packed.fields, velocity: r.packed.velocity, pressureScale: r.packed.pressureScale ?? 1.0e-4 };
    state.fieldsDirty = true;
  } else if (r.raw) {
    state.solver.payload = { kind: "webgl1", res: r.raw.res, cells: r.raw.cells, density: r.raw.density, temperature: r.raw.temperature, velocity: r.raw.velocity, fuel: r.raw.fuel, age: r.raw.age || new Float32Array(r.raw.cells), pressure: r.raw.pressure || new Float32Array(r.raw.cells), pressureScale: r.raw.pressureScale ?? 1.0e-4 };
    state.fieldsDirty = true;
  }
  state.renderDirty = true;
  state.lastRenderAt = 0;
  return r;
}
// Field totals for a payload that passed through the volume processing chain
// (packed RGBA WebGL 2 or separate WebGL 1 arrays), so fields() stays the
// solver state while the processed age and density can be checked too.
function payloadFieldStats(p) {
  if (!p) return null;
  let dSum = 0, dMax = 0, aSum = 0, aMax = 0;
  const cells = Number(p.cells) || 0;
  if (p.fields instanceof Float32Array) {
    const f = p.fields;
    for (let i = 0; i < cells; i++) {
      const d = f[i * 4];
      dSum += d; if (d > dMax) dMax = d;
      const a = f[i * 4 + 3];
      aSum += a; if (a > aMax) aMax = a;
    }
  } else if (p.density instanceof Float32Array) {
    for (let i = 0; i < cells; i++) {
      const d = p.density[i];
      dSum += d; if (d > dMax) dMax = d;
      const a = p.age instanceof Float32Array ? p.age[i] : 0;
      aSum += a; if (a > aMax) aMax = a;
    }
  } else return null;
  return {
    cells, densitySum: +dSum.toFixed(2), densityMax: +dMax.toFixed(3),
    ageSum: +aSum.toFixed(3), ageMax: +aMax.toFixed(4),
  };
}
// v0.76.0 item 3: deterministic 64-bit FNV-style hash of one channel's float32
// bit patterns, used by the check to prove the bit-exact chain matches reference.
function payloadFieldHashes(p) {
  if (!p) return null;
  const cells = Number(p.cells) || 0;
  const tmp = new Float32Array(1), words = new Uint32Array(tmp.buffer);
  const hash = (arr, off, stride) => {
    let h1 = 2166136261 >>> 0, h2 = 3735928559 >>> 0;
    for (let i = 0; i < cells; i++) {
      tmp[0] = arr[i * stride + off];
      const w = words[0];
      h1 = Math.imul(h1 ^ w, 16777619) >>> 0;
      h2 = Math.imul(h2 ^ w, 2246822519) >>> 0;
      h2 = (h2 ^ (h2 >>> 13)) >>> 0;
    }
    return h1.toString(16).padStart(8, "0") + h2.toString(16).padStart(8, "0");
  };
  if (p.fields instanceof Float32Array) {
    return { density: hash(p.fields, 0, 4), temperature: hash(p.fields, 1, 4), fuel: hash(p.fields, 2, 4), age: hash(p.fields, 3, 4) };
  }
  if (p.density instanceof Float32Array && p.temperature instanceof Float32Array && p.fuel instanceof Float32Array) {
    return { density: hash(p.density, 0, 1), temperature: hash(p.temperature, 0, 1), fuel: hash(p.fuel, 0, 1), age: p.age instanceof Float32Array ? hash(p.age, 0, 1) : null };
  }
  return null;
}
// WebGL 1 raw payload: separate field arrays plus the last projection's raw
// pressure for the Pressure AOV. pressure() runs before fields() so the pack
// call cannot grow memory and detach the views.
function gl1Payload(engine) {
  const pr = engine.pressure ? engine.pressure() : { pressure: new Float32Array(0), pressureScale: 1.0e-4 };
  const f = engine.fields();
  return {
    kind: "webgl1", res: f.res, cells: f.cells,
    density: f.density, temperature: f.temperature, velocity: f.velocity, fuel: f.fuel,
    age: f.age || new Float32Array(f.cells), pressure: pr.pressure, pressureScale: pr.pressureScale,
  };
}
async function fieldPayload() {
  // WebGL 2 takes RGBA buffers packed inside the solver (worker or main);
  // WebGL 1 needs the separate fields plus raw pressure.
  const raw = state.solver.enabled
    ? state.solver.payload
    : (state.renderer && state.renderer.api === "webgl2" ? state.engine.packed() : gl1Payload(state.engine));
  if (!raw) return raw;
  // v0.70.0 item 7: the active volume processing chain runs on a copy of the
  // solver fields before upload; the solver payload is never mutated and an
  // empty chain returns the raw payload unchanged.
  // v0.71.0 item 2: with the solver worker, the chain runs inside that worker
  // so the page thread only awaits the reply and uploads it. The synchronous
  // main-thread path stays for ?worker=0 and for browsers without workers.
  const document = clone(state.project.document);
  let evaluated = document && document.graph ? document.graph : graph();
  let chain = [];
  let time = 0;
  const secondActive = state.solver.enabled ? Boolean(state.solver.second) : Boolean(state.secondActive);
  try {
    // Use a runtime copy with the current frame's generic modulator writes
    // applied; the saved graph stays unchanged.
    applyGenericWrites(evaluated, state.frame || 0, nodeValueFps());
    chain = volumeProcessingChain(evaluated);
    if (!chain.length) { state.volumePass = { mode: "none", chain: 0, cells: raw.cells, processMs: 0, second: secondActive }; return raw; }
    time = (state.frame || 0) / Math.max(1, nodeValueFps());
    const maxCells = Number(state.volumeMaxCells) || VOLUME_CPU_MAX_CELLS;
    if (state.solver.enabled && state.solver.client) {
      const r = await state.solver.client.call("volume-chain", { chain, time, raw: solverRaw(), maxCells });
      state.volumePass = { mode: "worker", chain: chain.length, cells: r.cells, processMs: +Number(r.processMs || 0).toFixed(2), applied: r.applied !== false, maxCells, stats: payloadFieldStats(r.payload), second: Boolean(r.second), secondCells: r.secondCells || 0 };
      return r.payload;
    }
    // Main-thread path: the second live solver output is the Blend second
    // operand when the graph has a second Simulation node.
    const secondRaw = state.secondActive && state.secondEngine
      ? (state.renderer && state.renderer.api === "webgl2" ? state.secondEngine.packed() : state.secondEngine.fields())
      : null;
    const t0 = performance.now();
    const out = applyVolumeProcessingGraph(raw, evaluated, { time, second: secondRaw, maxCells });
    state.volumePass = { mode: "main", chain: chain.length, cells: raw.cells, processMs: +(performance.now() - t0).toFixed(2), applied: out !== raw, maxCells, stats: payloadFieldStats(out), second: Boolean(secondRaw), secondCells: secondRaw?.cells || 0 };
    return out;
  } catch (err) {
    console.error("volume processing pass skipped:", err);
    state.volumePass = { mode: "skipped", chain: chain.length, cells: raw.cells, processMs: 0, error: String((err && err.message) || err) };
    return raw;
  }
}
async function drawNow(time, opts = {}) {
  if (!state.renderer || !state.engine) return;
  const t0 = performance.now();
  let uploadMs = 0;
  if (state.fieldsDirty) {
    // Clear before the awaits: a worker reply (for example a Domain view
    // switch, or a step while the volume chain runs) that lands during the
    // processing call or `upload` sets fieldsDirty again, and clearing it
    // after the await would drop that newer field set and leave the old
    // volume in the texture (the domain view picker Boxes flake).
    state.fieldsDirty = false;
    try {
      const payload = await fieldPayload();
      if (payload) await state.renderer.upload(payload);
    } catch (err) {
      state.fieldsDirty = true;
      throw err;
    }
    uploadMs = performance.now() - t0;
  }
  const q = qualityFor();
  const t = time || 0;
  let sprites = null;
  if (!opts.noSprites && state.renderer.api === "webgl2" && state.engine.sprites) {
    try { sprites = state.engine.sprites(t); } catch (err) { sprites = null; }
  }
  state.spriteCount = sprites ? sprites.count : 0;
  await state.renderer.render({ camera: effectiveFrameCamera(), look: lookFromRender(), view: aovView(), steps: q.steps, shadowSteps: q.shadow, time: t, sprites, toneMap: toneMapIndex(), atlasQuant: opts.atlasQuant === true });
  updateVolumeLimitNotice(state.engine?.res?.() || state.web.resolution);
  renderColliderGizmo();
  const ms = performance.now() - t0;
  state.renderMs = state.renderMs ? state.renderMs * 0.75 + ms * 0.25 : ms;
  state.lastFrame = { frameMs: +ms.toFixed(2), uploadMs: +uploadMs.toFixed(2), drawMs: +(ms - uploadMs).toFixed(2), stepMs: +(state.lastStepMs || 0).toFixed(2) };
}
function stepSim(n = 1) {
  if (state.solver.enabled) {
    return solverPost("step", { n, fields: true }).then((r) => {
      if (!r) return state.frame;
      state.lastRenderAt = 0;
      updateReadout();
      return state.frame;
    }).catch((err) => {
      setPlaying(false);
      state.solver.stepPending = false;
      showToast("The solver stopped: " + shortError(err.message), "error");
      return state.frame;
    });
  }
  const t0 = performance.now();
  try {
    state.engine.step(n);
    if (state.secondActive && state.secondEngine) state.secondEngine.step(n);
  } catch (err) {
    setPlaying(false);
    showToast("The solver stopped: " + shortError(err.message), "error");
    return;
  }
  const ms = (performance.now() - t0) / Math.max(1, n);
  state.stepMs = state.stepMs ? state.stepMs * 0.75 + ms * 0.25 : ms;
  state.frame = state.engine.frame();
  state.substeps = state.engine.lastSubsteps();
  state.fieldsDirty = true;
}

function tick(ts) {
  requestAnimationFrame(tick);
  const now = ts || performance.now();
  const dt = now - state.lastTick;
  state.lastTick = now;
  if (!state.ready || !state.engine || !state.renderer) return;
  if (state.playing && !state.busy && !document.hidden) {
    const tl = timelineOf();
    const loop = timelineLoopRange();
    const loopEnd = loop ? loop[1] : (tl?.end ?? 0);
    if (tl && state.frame >= loopEnd) {
      if (tl.looping) {
        const loopStart = loop ? loop[0] : 0;
        if (state.solver.enabled) {
          if (!state.solver.wrapPending) {
            state.solver.wrapPending = true;
            solverPost("seek", { reset: true, target: loopStart }).then((r) => {
              state.solver.wrapPending = false;
              if (r) { state.renderer?.clearVolume(); state.fieldsDirty = true; state.renderDirty = true; state.lastRenderAt = 0; }
            }).catch((err) => { state.solver.wrapPending = false; workerFailed(err); });
          }
        } else {
          try {
            state.engine.reset(); if (loopStart > 0) state.engine.step(loopStart);
            if (state.secondActive && state.secondEngine) { state.secondEngine.reset(); if (loopStart > 0) state.secondEngine.step(loopStart); }
          } catch (err) { /* keep the last frame */ }
          state.renderer?.clearVolume();
          state.frame = loopStart;
          state.substeps = state.engine.lastSubsteps();
          state.fieldsDirty = true;
          state.renderDirty = true;
        }
      } else {
        setPlaying(false);
      }
    } else if (state.solver.enabled) {
      // Playback in worker mode: one step request at a time; the page stays
      // free while the worker solves and only uploads + draws the reply.
      if (!state.solver.stepPending) {
        state.solver.stepPending = true;
        solverPost("step", { n: 1, fields: true }).then((r) => {
          state.solver.stepPending = false;
          if (!r || !state.playing) return;
          state.lastRenderAt = 0;
          const done = performance.now();
          const frameMs = Math.max(1, done - (state.solver.lastStepDone || done));
          state.solver.lastStepDone = done;
          state.fpsAccum.frames++;
          state.fpsAccum.ms += frameMs;
          if (state.fpsAccum.ms >= 500) {
            state.fps = (state.fpsAccum.frames * 1000) / state.fpsAccum.ms;
            state.fpsAccum = { frames: 0, ms: 0 };
          }
          state.frameMs = state.frameMs ? state.frameMs * 0.8 + frameMs * 0.2 : frameMs;
        }).catch((err) => { state.solver.stepPending = false; setPlaying(false); workerFailed(err); });
      }
    } else {
      stepSim(1);
      state.fpsAccum.frames++;
      state.fpsAccum.ms += Math.max(1, dt);
      if (state.fpsAccum.ms >= 500) {
        state.fps = (state.fpsAccum.frames * 1000) / state.fpsAccum.ms;
        state.fpsAccum = { frames: 0, ms: 0 };
      }
      // Wall time between animation frames while playing: solver + upload + draw.
      const frameMs = Math.max(1, dt);
      state.frameMs = state.frameMs ? state.frameMs * 0.8 + frameMs * 0.2 : frameMs;
    }
  }
  const throttle = state.playing && state.renderer.software && !state.recording && !state.busy;
  const wait = throttle && now - state.lastRenderAt < 60;
  if ((state.fieldsDirty || state.renderDirty) && !state.busy && !state.resetPending && !wait && !state.renderPending) {
    state.renderDirty = false;
    state.lastRenderAt = now;
    state.renderPending = drawNow(now * 0.001).catch((err) => {
      console.error(err);
    }).finally(() => { state.renderPending = null; });
  }
  if (now - state.lastReadout > 90) {
    state.lastReadout = now;
    updateReadout();
  }
}

function updateReadout() {
  const frameRate = num(simNode()?.frame_rate, 60) || 60;
  const frame = state.frame || 0;
  const setText = (id, text) => { const el = document.getElementById(id); if (el && el.textContent !== text) el.textContent = text; };
  setText("stat-frame", String(frame));
  setText("stat-time", (frame / frameRate).toFixed(2));
  setText("stat-fps", state.playing && state.fps ? String(Math.round(state.fps)) : "–");
  setText("stat-step", state.stepMs ? state.stepMs.toFixed(1) : "–");
  setText("stat-frame-ms", state.frameMs ? state.frameMs.toFixed(0) : "–");
  setText("stat-substeps", state.substeps ? `${state.substeps} substep${state.substeps === 1 ? "" : "s"}` : "");
  syncSliderFill($("#tl-scrub"));
}

// One small readable line from web/checks/report.json (copied into the build as
// check-report.json by build-web.mjs): the last check run's recorded guard
// numbers, not hardcoded prose.
function guardLineText() {
  const r = state.checkReport;
  if (!r || !r.guard) return "Force-cost guard: no check report in this build.";
  const table = (key) => {
    const t = r.guard[key];
    if (!t) return `${key}³ none recorded`;
    const ms = (v) => (typeof v === "number" ? String(+v.toFixed(2)) : "?");
    return `${key}³ ${t.attempts} attempt${t.attempts === 1 ? "" : "s"}, ${t.retry ? "retry ran" : "no retry"}, worst factor ${Number(t.worstOverFactor).toFixed(2)} of budget (${Number(t.worstDeltaMs).toFixed(2)} of ${ms(t.budgetMs)} ms)`;
  };
  const p = r.proof || {};
  const proofText = p.retryInside ? `forced proof: retry ran with chosen attempt ${p.retryInside.chosenAttempt} (${p.retryInside.outcome}, pass ${p.retryInside.pass}); slow-vm ${p.slowVm?.outcome} (pass ${p.slowVm?.pass}); force-only excess ${p.overBudget?.outcome} (pass ${p.overBudget?.pass})` : "";
  const meta = [r.checkedAt, r.version ? `v${r.version}` : ""].filter(Boolean).join(", ");
  return `Force-cost guard, last check run ${meta}: ${table("32")}; ${table("48")}.${proofText ? " " + proofText + "." : ""}`;
}

function updateVolumeLimitNotice(res) {
  // v0.73.0 item 3: keep the 64³ volume-processing limit, but make the skip
  // visible in the viewport chrome whenever a chain is active above it.
  const limitNotice = document.getElementById("volume-limit-notice");
  if (!limitNotice) return;
  const chainLen = volumeProcessingChain(graph()).length;
  const skipped = chainLen > 0 && res > 72 && state.volumePass && state.volumePass.applied === false;
  limitNotice.hidden = !skipped;
  const noticeText = skipped ? `Volume Processing skipped: ${res}³ is above the web limit of 72³, so the viewport shows the unprocessed solver fields. The v0.76.0 bit-exact chain ran 72³ in ${state.volumePass?.processMs ?? "?"} ms in the worker (see docs/measurements/v0.76.0-item3.md), so the limit moved from 64³ to 72³; larger grids keep the plan only. Use 72³ or lower to apply the ${chainLen}-node chain.` : "";
  if (limitNotice.textContent !== noticeText) limitNotice.textContent = noticeText;
}

function updateChrome() {
  const res = state.engine?.res?.() || state.web.resolution;
  const q = qualityFor();
  const api = state.renderer?.api;
  const setText = (id, text) => { const el = document.getElementById(id); if (el) el.textContent = text; };
  setText("build-id", `v${state.build.version} · ${state.build.commit || "local"}`);
  const parts = [`v${state.build.version}`, state.solver.enabled ? "CPU reference solver in Rust/WASM, Web Worker" : "CPU reference solver in Rust/WASM, main thread", `${res}³ grid`];
  if (api) parts.push(api === "webgl2" ? "WebGL 2" : "WebGL 1 fallback");
  if (state.renderer?.software) parts.push("software GL");
  if (state.renderer) parts.push(state.renderer.mode === "worker" ? "OffscreenCanvas worker draw" : "main-thread draw");
  setText("banner-text", parts.join(" · "));
  setText("stat-grid", `${res}³ · ${q.label}`);
  setText("scene-note", state.sceneNote || "");
  updateVolumeLimitNotice(res);
  setText("foot-note", `OpenEmber Web ${state.build.version} · solver openember-core ${state.build.coreVersion || "0.28.0"} (CPU reference, wasm32) · ${Math.round((state.build.wasmBytes || 0) / 1024)} KB WASM`);
  setText("foot-guard", guardLineText());
  const g = graph();
  setText("graph-count", g ? `${g.nodes.length} nodes · ${g.links.length} links` : "0");
  const undoBtn = $("#btn-undo"); const redoBtn = $("#btn-redo");
  if (undoBtn) undoBtn.disabled = state.undo.length === 0;
  if (redoBtn) redoBtn.disabled = state.redo.length === 0;
  const delBtn = $("#btn-delete");
  if (delBtn) delBtn.disabled = !canDeleteSelection();
  updateReadout();
  updateTimelineUi();
  renderColliderGizmo();
}

function canDeleteSelection() {
  const sel = state.selected;
  const g = graph();
  if (!sel || !g) return false;
  if (sel.kind === "link") {
    const link = g.links[sel.index];
    if (!link) return false;
    const src = nodeById(link.from?.node); const dst = nodeById(link.to?.node);
    return !(src?.type === "simulation" && dst?.type === "render");
  }
  const node = nodeById(sel.id);
  return Boolean(node && DELETABLE.has(node.type));
}

// ---------- graph drawing and interaction ----------
function portPos(node, side) {
  const [x, y] = node.canvas || [0, 0];
  return side === "out" ? [x + NODE_W, y + NODE_H / 2] : [x, y + NODE_H / 2];
}
// The timeline frame rate used by the desktop modulator value (frame / fps).
function nodeValueFps() {
  const tl = timelineOf();
  const fps = tl ? Number(tl.fps) : Number(simNode()?.frame_rate);
  return Number.isFinite(fps) && fps > 0 ? fps : 60;
}
function nodeMathValue(node) {
  const m = modulatorNodeValue(node, state.frame || 0, nodeValueFps(), graph());
  if (m !== null) return m;
  const v = volumeNodeValue(node, graph());
  if (v !== null) return v;
  return importNodeValue(node, state.frame || 0, nodeValueFps());
}
function importNodeValueText(value) {
  if (!value || typeof value !== "object") return "–";
  if (value.kind === "mesh") {
    if (!value.path) return "no mesh path";
    return value.animated ? `mesh frame ${value.frame} -> ${value.path}` : `mesh ${value.path}`;
  }
  if (value.kind === "vdb") {
    if (!value.path) return "no VDB path";
    return value.sequence ? `VDB frame ${value.frame} (${value.sequence_count} frame sequence) -> ${value.path}` : `VDB ${value.path}`;
  }
  if (value.kind === "import") {
    return `mesh: ${importNodeValueText(value.mesh)}; volume: ${importNodeValueText(value.volume)}`;
  }
  return "–";
}
function formatNodeValue(value) {
  if (value === null || value === undefined) return "–";
  if (typeof value === "number") return value.toFixed(4);
  if (value && typeof value === "object" && ["mesh", "vdb", "import"].includes(value.kind)) return importNodeValueText(value);
  if (value && typeof value === "object") return JSON.stringify(value);
  return importNodeValueText(value);
}
function nodeSubtitle(node, meta) {
  if (node.type === "simulation") {
    const n = linksForSim().length;
    return `simulation · ${n} emitter${n === 1 ? "" : "s"}`;
  }
  if (node.type === "emitter" || node.type === "particle_emitter") {
    const shape = shapeNodeFor(node);
    return shape ? `emitter · ${String(shape.kind || "shape")}` : "emitter · no shape";
  }
  if (node.type === "shape") return `shape · ${String(node.kind || "sphere")}`;
  if (node.type === "render") return "render · look";
  if (node.type === "force") return `force · ${String(node.kind || "force")}`;
  if (isEvaluatedNode(node)) {
    const value = nodeMathValue(node);
    if (typeof value === "number") {
      return `${node.type === "oscillator" ? "oscillator" : node.type === "mod_combine" ? "combine" : String(node.kind || "constant").replace("_", " ")} · ${value.toFixed(2)}`;
    }
    if (value && value.kind === "mesh") return `mesh import · frame ${value.frame}${value.animated ? "" : " (static)"}`;
    if (value && value.kind === "vdb") return `VDB import · ${value.sequence ? `frame ${value.frame}` : "single file"}`;
    if (value && value.kind === "import") return `import · mesh frame ${value.mesh?.frame ?? 0}, VDB frame ${value.volume?.frame ?? 0}`;
    if (value && typeof value === "object" && value.kind) return `${String(node.type || "node").replace(/_/g, " ")} · ${value.on === false ? "off" : "on"}`;
    return `${String(node.type || "node").replace(/_/g, " ")} · –`;
  }
  const schema = NODE_SCHEMAS[node.type];
  if (schema) return `${String(schema.category || "node").toLowerCase()} · ${String(node.kind || node.type).replace(/_/g, " ")}`;
  return String(node.type || "node").replace(/_/g, " ");
}
function linkPath(link) {
  const a = nodeById(link.from?.node); const b = nodeById(link.to?.node);
  if (!a || !b) return null;
  const [x1, y1] = portPos(a, "out");
  const [x2, y2] = portPos(b, "in");
  const dx = Math.max(36, Math.abs(x2 - x1) * 0.45);
  return { x1, y1, x2, y2, d: `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}` };
}
function renderGraph() {
  const g = graph(); const svg = $("#graph");
  if (!g || !svg) return;
  ensureNodePositions(g);
  const { tx, ty, k } = state.graphView;
  const parts = [];
  g.links.forEach((link, i) => {
    const path = linkPath(link);
    if (!path) return;
    const sel = state.selected?.kind === "link" && state.selected.index === i ? " is-selected" : "";
    parts.push(`<g class="g-link${sel}" data-link="${i}"><path class="g-link-hit" d="${path.d}"/><path class="g-link-path" d="${path.d}"/></g>`);
  });
  for (const node of g.nodes) {
    const meta = nodeMeta(node.type);
    const [x, y] = node.canvas;
    const sel = state.selected?.kind === "node" && state.selected.id === node.id ? " is-selected" : "";
    const name = String(node.name ?? meta.label).slice(0, 18);
    const sub = nodeSubtitle(node, meta).slice(0, 23);
    const inPort = meta.accepts.length ? `<circle class="g-port g-port--in" data-port="in" data-node="${node.id}" cx="0" cy="${NODE_H / 2}" r="6"/>` : "";
    const outPort = meta.out ? `<circle class="g-port g-port--out" data-port="out" data-node="${node.id}" cx="${NODE_W}" cy="${NODE_H / 2}" r="6"/>` : "";
    parts.push(`<g class="g-node g-node--${esc(node.type)}${sel}" data-node="${node.id}" transform="translate(${x} ${y})">
      <rect class="g-card" width="${NODE_W}" height="${NODE_H}" rx="8"/>
      <rect class="g-strip" x="10" y="0" width="${NODE_W - 20}" height="3" rx="1.5"/>
      <text class="g-name" x="12" y="25">${esc(name)}</text>
      <text class="g-type" x="12" y="42">${esc(sub)}</text>
      ${inPort}${outPort}
    </g>`);
  }
  let wireSvg = "";
  if (state.wire) {
    const src = nodeById(state.wire.srcId);
    if (src) {
      const [x1, y1] = portPos(src, "out");
      const x2 = state.wire.x2; const y2 = state.wire.y2;
      const dx = Math.max(30, Math.abs(x2 - x1) * 0.4);
      wireSvg = `<path class="g-wire-temp" d="M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}"/>`;
    }
  }
  svg.innerHTML = `<g id="graph-root" transform="translate(${tx} ${ty}) scale(${k})">${parts.join("")}${wireSvg}</g>`;
  if (state.wire) attachWireTarget();
}
function attachWireTarget() {
  // A live preview does not need extra DOM: pointermove calls updateWire().
}
function updateWire(x2, y2) {
  if (!state.wire) return;
  state.wire.x2 = x2; state.wire.y2 = y2;
  const root = $("#graph-root");
  const src = nodeById(state.wire.srcId);
  if (!root || !src) return;
  let path = root.querySelector(".g-wire-temp");
  if (!path) { path = document.createElementNS("http://www.w3.org/2000/svg", "path"); path.setAttribute("class", "g-wire-temp"); root.appendChild(path); }
  const [x1, y1] = portPos(src, "out");
  const dx = Math.max(30, Math.abs(x2 - x1) * 0.4);
  path.setAttribute("d", `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`);
}
function applyGraphTransform() {
  const root = $("#graph-root");
  if (root) root.setAttribute("transform", `translate(${state.graphView.tx} ${state.graphView.ty}) scale(${state.graphView.k})`);
}
function fitGraph() {
  const wrap = $("#graph-wrap"); const g = graph();
  if (!wrap || !g) return;
  ensureNodePositions(g);
  const W = wrap.clientWidth || 280; const H = wrap.clientHeight || 300;
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const n of g.nodes) {
    const [x, y] = n.canvas;
    minX = Math.min(minX, x); minY = Math.min(minY, y);
    maxX = Math.max(maxX, x + NODE_W); maxY = Math.max(maxY, y + NODE_H);
  }
  if (!Number.isFinite(minX)) { state.graphView = { tx: 0, ty: 0, k: 1 }; renderGraph(); return; }
  const pad = 24;
  const bw = Math.max(1, maxX - minX); const bh = Math.max(1, maxY - minY);
  const k = clamp(Math.min((W - pad * 2) / bw, (H - pad * 2) / bh), 0.2, 1.1);
  state.graphView = { tx: (W - bw * k) / 2 - minX * k, ty: (H - bh * k) / 2 - minY * k, k };
  renderGraph();
}
function svgPoint(e) {
  const svg = $("#graph"); const rect = svg.getBoundingClientRect();
  const sx = e.clientX - rect.left; const sy = e.clientY - rect.top;
  return { sx, sy, gx: (sx - state.graphView.tx) / state.graphView.k, gy: (sy - state.graphView.ty) / state.graphView.k };
}
function selectNode(id) {
  state.selected = { kind: "node", id };
  const node = nodeById(id);
  // Selecting an Emitter or Shape node opens that node's timeline parameters.
  if (node && (node.type === "emitter" || node.type === "shape")) {
    state.tlSelected = null;
    buildTimelineParams(`${node.type}:${id}`);
  }
  renderGraph(); renderDetails(); updateChrome(); updateTimelineUi(true);
}
function selectLink(index) {
  state.selected = { kind: "link", index };
  renderGraph(); renderDetails(); updateChrome();
}
function linkKindFor(src, dst) {
  const kind = nodeMeta(src.type).out;
  const accepts = nodeMeta(dst.type).accepts || [];
  // A Colour Ramp feeds a Colour Selector on its `gradient` input (desktop
  // colourGradientOf reads that pin); other colour chains keep `colour`.
  if (src.type === "colour_ramp" && dst.type === "colour_selector" && accepts.includes("gradient")) return "gradient";
  return kind;
}
function tryConnect(srcId, dstId) {
  const src = nodeById(srcId); const dst = nodeById(dstId);
  if (!src || !dst) { renderGraph(); return; }
  const kind = linkKindFor(src, dst);
  const meta = nodeMeta(dst.type);
  if (!kind || !meta.accepts.includes(kind)) {
    showToast(`A ${meta.label} node does not accept a ${kind || "wire"} wire.`, "error");
    renderGraph();
    return;
  }
  const g = graph();
  const exists = g.links.some((l) => l.from?.node === srcId && l.to?.node === dstId && l.from?.pin?.kind === kind);
  if (exists) { renderGraph(); return; }
  const ok = applyEdit(() => {
    g.links.push({ from: { node: srcId, pin: { kind, direction: "output" } }, to: { node: dstId, pin: { kind, direction: "input" } } });
  }, { structural: true });
  if (ok) selectNode(dstId);
}
function linkNodes(fromId, toId) {
  const g = graph(); const a = nodeById(Number(fromId)); const b = nodeById(Number(toId));
  if (!g || !a || !b) return false;
  const kind = linkKindFor(a, b);
  if (!kind || !(nodeMeta(b.type).accepts || []).includes(kind)) return false;
  if (g.links.some((l) => l.from?.node === a.id && l.to?.node === b.id && l.from?.pin?.kind === kind && l.to?.pin?.kind === kind)) return true;
  return applyEdit(() => {
    g.links.push({ from: { node: a.id, pin: { kind, direction: "output" } }, to: { node: b.id, pin: { kind, direction: "input" } } });
  }, { structural: true });
}
function unlinkNodes(fromId, toId) {
  const g = graph(); const a = nodeById(Number(fromId)); const b = nodeById(Number(toId));
  if (!g || !a || !b) return false;
  let removed = false;
  const ok = applyEdit(() => {
    for (let i = g.links.length - 1; i >= 0; i--) {
      const l = g.links[i];
      if (l.from?.node === a.id && l.to?.node === b.id) { g.links.splice(i, 1); removed = true; }
    }
  }, { structural: true });
  return ok && removed;
}
function addNodeOfType(type) {
  const schema = NODE_SCHEMAS[type];
  const g = graph();
  if (!schema || !g) return null;
  let newId = null;
  const ok = applyEdit(() => {
    const maxId = g.nodes.reduce((m, n) => Math.max(m, Number(n.id) || 0), 0);
    g.next_id = Math.max(Number(g.next_id) || 0, maxId + 1);
    let maxY = -Infinity;
    for (const n of g.nodes) if (Array.isArray(n.canvas) && Number.isFinite(Number(n.canvas[1]))) maxY = Math.max(maxY, Number(n.canvas[1]));
    const y = Number.isFinite(maxY) ? maxY + 94 : 0;
    const count = g.nodes.filter((n) => n.type === type).length;
    const node = clone(schema.defaults || {});
    node.id = g.next_id++;
    node.type = type;
    node.name = `${schema.label || NODE_TYPE_LABELS[type] || type} ${count + 1}`;
    node.canvas = [type === "simulation" ? 80 : 300, y];
    g.nodes.push(node);
    newId = node.id;
  }, { structural: true });
  if (ok && newId != null) {
    selectNode(newId);
    showToast(`Added ${schema.label || type}. Drag wires on the graph to connect it.`);
  }
  return newId;
}
function renderAddMenu() {
  const body = $("#node-add-body");
  if (!body) return;
  body.innerHTML = ADD_MENU_GROUPS.map((group) => `<section class="oe-add-group"><h3 class="oe-add-title spectrum-Heading spectrum-Heading--sizeXS">${esc(group.category)}</h3>
    <div class="oe-add-grid">${group.kinds.map((k) => `<button class="spectrum-ActionButton spectrum-ActionButton--sizeS oe-add-card" type="button" data-add-kind="${esc(k.type)}" title="${esc(k.description || k.label)}">
      <span class="oe-add-label">${esc(k.label)}</span><span class="oe-add-desc">${esc(k.description || "")}</span></button>`).join("")}</div></section>`).join("");
}
function addEmitter() {
  const g = graph(); const sim = simNode();
  if (!g || !sim) return;
  const existing = g.nodes.find((n) => n.type === "emitter");
  const existingShape = existing ? shapeNodeFor(existing) : null;
  let newId = null;
  const ok = applyEdit(() => {
    const maxId = g.nodes.reduce((m, n) => Math.max(m, Number(n.id) || 0), 0);
    g.next_id = Math.max(Number(g.next_id) || 0, maxId + 1);
    const nextId = () => g.next_id++;
    let maxY = -Infinity;
    for (const n of g.nodes) if (Array.isArray(n.canvas) && Number.isFinite(Number(n.canvas[1]))) maxY = Math.max(maxY, Number(n.canvas[1]));
    const y = Number.isFinite(maxY) ? maxY + 94 : 0;
    const shapeCount = g.nodes.filter((n) => n.type === "shape").length;
    const emitterCount = g.nodes.filter((n) => n.type === "emitter").length;
    const shape = clone(existingShape || DEFAULT_SHAPE);
    shape.id = nextId(); shape.name = `Shape ${shapeCount + 1}`; shape.type = "shape"; shape.canvas = [0, y];
    const pos = arr3(shape.position, [0, -0.75, 0]);
    shape.position = [clamp(+(pos[0] + (shapeCount % 3) * 0.06 - 0.06).toFixed(3), -0.5, 0.5), pos[1], pos[2]];
    const emitter = clone(existing || DEFAULT_EMITTER);
    emitter.id = nextId(); emitter.name = `Emitter ${emitterCount + 1}`; emitter.type = "emitter"; emitter.canvas = [250, y];
    if (!emitter.mask) emitter.mask = { kind: "all", size: [1, 1, 1], position: [0, 0, 0] };
    g.nodes.push(shape, emitter);
    g.links.push({ from: { node: shape.id, pin: { kind: "shape", direction: "output" } }, to: { node: emitter.id, pin: { kind: "shape", direction: "input" } } });
    g.links.push({ from: { node: emitter.id, pin: { kind: "emitter", direction: "output" } }, to: { node: sim.id, pin: { kind: "emitter", direction: "input" } } });
    newId = emitter.id;
  }, { structural: true });
  if (ok && newId != null) {
    selectNode(newId);
    showToast("Added a linked Shape and Emitter. It now feeds the Simulation node.");
  }
}
function deleteSelection() {
  const sel = state.selected; const g = graph();
  if (!sel || !g) return;
  if (sel.kind === "link") {
    const link = g.links[sel.index];
    if (!link) return;
    const src = nodeById(link.from?.node); const dst = nodeById(link.to?.node);
    if (src?.type === "simulation" && dst?.type === "render") {
      showToast("The web view always draws the Simulation node's volume, so this wire stays.");
      return;
    }
    applyEdit(() => { g.links.splice(sel.index, 1); }, { structural: true });
    state.selected = { kind: "node", id: simNode()?.id };
    renderGraph(); renderDetails(); updateChrome();
    return;
  }
  const node = nodeById(sel.id);
  if (!node) return;
  if (node.type === "simulation" || node.type === "render") {
    showToast("The Simulation and Render nodes stay in the project.");
    return;
  }
  if (!DELETABLE.has(node.type)) {
    showToast(`A ${nodeMeta(node.type).label} node is read-only in the web build.`);
    return;
  }
  applyEdit(() => {
    g.nodes = g.nodes.filter((n) => n.id !== node.id);
    g.links = g.links.filter((l) => l.from?.node !== node.id && l.to?.node !== node.id);
  }, { structural: true });
  state.selected = { kind: "node", id: simNode()?.id };
  renderGraph(); renderDetails(); updateChrome();
}

// ---------- timeline ----------
function timelineScopeGroups() {
  const g = graph();
  const groups = [{ scope: "volume", label: "Volume", params: TIMELINE_VOLUME_PARAMS }];
  if (!g) return groups;
  let hasParticles = false, hasBurst = false;
  for (const node of g.nodes) {
    if (node.type === "emitter") groups.push({ scope: `emitter:${node.id}`, label: `Emitter: ${node.name || `Emitter ${node.id}`}`, params: TIMELINE_EMITTER_PARAMS });
    else if (node.type === "shape") groups.push({ scope: `shape:${node.id}`, label: `Shape: ${node.name || `Shape ${node.id}`}`, params: TIMELINE_SHAPE_PARAMS });
    else if (node.type === "particle_emitter") hasParticles = true;
    else if (node.type === "burst") hasBurst = true;
  }
  if (hasParticles || hasBurst) {
    const params = TIMELINE_PARTICLE_PARAMS.filter((p) => (p.path.startsWith("particle.") ? hasParticles : hasBurst));
    groups.push({ scope: "particles", label: "Particle / Burst", params });
  }
  // Preset keys: any keyed path loaded from a project or preset file that the
  // fixed parameter menus do not list. The key list and curves can edit them.
  const known = new Set(TIMELINE_PARAMS.map((p) => p.path));
  const presetPaths = [];
  for (const key of timelineOf()?.keys || []) {
    if (key.path && !known.has(key.path) && !presetPaths.includes(key.path)) presetPaths.push(key.path);
  }
  if (presetPaths.length) {
    presetPaths.sort();
    groups.push({ scope: "preset", label: "Preset keys", params: presetPaths.map((path) => ({ ...curveParamInfo(path), path })) });
  }
  return groups;
}
// Fills the parameter menu with optgroups for the volume, each Emitter node and
// each Shape node. Emitter and Shape keys use the desktop's shared paths, so
// the group names the node you picked while the key drives that parameter on
// every node of the same kind (stated in the lane title and Status dialog).
function buildTimelineParams(wantScope = null, wantPath = null) {
  const sel = $("#tl-path");
  if (!sel) return null;
  const groups = timelineScopeGroups();
  const sig = `${groups.map((g) => `${g.scope}:${g.label}:${g.params.map((p) => p.path).join(",")}`).join("|")}#${timelineOf()?.keys?.length || 0}`;
  const curScope = timelineScopeOf(sel.value);
  const curPath = timelinePathOf(sel.value);
  let scope = wantScope || state.tlScope || curScope || "volume";
  let group = groups.find((g) => g.scope === scope);
  if (!group) { scope = "volume"; group = groups[0]; }
  if (state.tlOptionSig !== sig || !sel.options.length) {
    sel.innerHTML = groups.map((g) => `<optgroup label="${esc(g.label)}">${g.params.map((p) => `<option value="${esc(g.scope)}|${esc(p.path)}">${esc(p.label)}</option>`).join("")}</optgroup>`).join("");
    state.tlOptionSig = sig;
  }
  const keep = wantPath || (curScope === scope && group.params.some((p) => p.path === curPath) ? curPath : null);
  const path = keep && group.params.some((p) => p.path === keep) ? keep : group.params[0].path;
  const value = `${scope}|${path}`;
  state.tlScope = scope;
  if (sel.value !== value) sel.value = value;
  return value;
}
// ---------- curve editor ----------
function setCurvesOpen(on) {
  state.curvesOpen = Boolean(on);
  const panel = $("#tl-curves");
  if (panel) panel.hidden = !state.curvesOpen;
  const btn = $("#tl-curves-toggle");
  if (btn) {
    btn.setAttribute("aria-expanded", state.curvesOpen ? "true" : "false");
    btn.classList.toggle("is-active", state.curvesOpen);
  }
  if (state.curvesOpen) {
    const id = state.tlScope || "volume";
    buildTimelineParams(id);
    updateTimelineUi(true);
  }
  return state.curvesOpen;
}
function quantizeValue(value, param) {
  const decimals = param.step >= 0.1 ? 1 : 2;
  const q = 10 ** decimals;
  return Math.round(value * q) / q;
}
function fitText(ctx, text, maxW) {
  let t = String(text ?? "");
  if (ctx.measureText(t).width <= maxW) return t;
  while (t.length > 1 && ctx.measureText(t + "…").width > maxW) t = t.slice(0, -1);
  return t + "…";
}
function curveRowHeight() { return window.innerWidth <= 600 ? 48 : 56; }
function curveLabelWidth(w) { return w <= 460 ? 84 : (w <= 760 ? 104 : 132); }
function curveChannels(tl) {
  const paths = [];
  for (const key of tl.keys) if (key.path && !paths.includes(key.path)) paths.push(key.path);
  const order = TIMELINE_PARAMS.map((p) => p.path);
  paths.sort((a, b) => {
    const ia = order.indexOf(a), ib = order.indexOf(b);
    return (ia < 0 ? 999 : ia) - (ib < 0 ? 999 : ib) || (a < b ? -1 : 1);
  });
  return paths.map((path) => ({ path, param: curveParamInfo(path), keys: tl.keys.filter((k) => k.path === path).sort((a, b) => Number(a.frame) - Number(b.frame)) }));
}
// One row per animated channel. Curves are sampled through the real Rust
// timeline (oe_timeline_value), so Bezier keys bend the drawn curve exactly
// as the solver and renderer see it. Keys are drawn at their frame and value;
// Bezier keys on the selected parameter show their round handles.
function renderCurveEditor() {
  const wrap = $("#tl-curve-wrap"), canvas = $("#tl-curve-canvas"), tl = timelineOf();
  if (!wrap || !canvas || !tl || !state.curvesOpen) return;
  const t0 = performance.now();
  const cssW = Math.max(220, Math.round(wrap.clientWidth || 640));
  const rowH = curveRowHeight();
  const labelW = curveLabelWidth(cssW);
  const x0 = labelW + 6;
  const x1 = Math.max(x0 + 30, cssW - 10);
  const plotW = x1 - x0;
  let view = state.curveView;
  if (view) {
    const vs = clamp(Number(view.start), tl.start, tl.end), ve = clamp(Number(view.end), tl.start, tl.end);
    if (ve - vs < 4 || (vs <= tl.start && ve >= tl.end)) { view = null; state.curveView = null; }
    else { view = { start: vs, end: ve }; state.curveView = view; }
  }
  const vStart = view ? view.start : tl.start;
  const vEnd = view ? view.end : tl.end;
  const span = Math.max(1, vEnd - vStart);
  const channels = curveChannels(tl);
  const cssH = Math.max(132, 8 + Math.max(1, channels.length) * rowH);
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.round(cssW * dpr);
  canvas.height = Math.round(cssH * dpr);
  canvas.style.height = `${cssH}px`;
  const ctx = canvas.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const styles = getComputedStyle(document.documentElement);
  const cssVar = (name, fallback) => (styles.getPropertyValue(name) || "").trim() || fallback;
  // Spectrum 2 tokens, read from the generated token layer (spectrum2.css).
  const colBg = cssVar("--spectrum-background-layer-2-color");
  const colBorder = cssVar("--spectrum-gray-300");
  const colMuted = cssVar("--spectrum-neutral-subdued-content-color-default");
  const colFg = cssVar("--spectrum-neutral-content-color-default");
  const colAccent = cssVar("--spectrum-accent-visual-color");
  const colSelect = cssVar("--spectrum-notice-visual-color");
  const fontStack = cssVar("--spectrum-font-stack");
  const fontMono = cssVar("--spectrum-font-mono-stack");
  const fontS = cssVar("--spectrum-font-size-50");
  const fontM = cssVar("--spectrum-font-size-75");
  ctx.clearRect(0, 0, cssW, cssH);
  const frameToX = (f) => x0 + ((clamp(Number(f), vStart, vEnd) - vStart) / span) * plotW;
  const drag = state.curveDrag;
  const sel = state.tlSelected;
  const selPath = timelinePathOf($("#tl-path")?.value);
  const loop = timelineLoopRange();
  const rows = [];
  const hits = [];
  let samples = 0;
  if (!channels.length) {
    ctx.fillStyle = colMuted;
    ctx.font = `${fontM} ${fontStack}`;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText("No keys yet. Add a key below, then drag it here.", cssW / 2, cssH / 2);
    ctx.textAlign = "left";
  }
  channels.forEach((channel, idx) => {
    const top = 4 + idx * rowH;
    const height = rowH - 4;
    const keys = channel.keys.map((k) => {
      const isDrag = drag && drag.kind === "key" && drag.path === channel.path && Number(k.frame) === Number(drag.fromFrame);
      return { ...k, origFrame: Number(k.frame), frame: isDrag ? drag.frame : Number(k.frame), value: isDrag ? drag.value : Number(k.value) };
    });
    let yMin = Infinity, yMax = -Infinity;
    for (const k of keys) { if (k.value < yMin) yMin = k.value; if (k.value > yMax) yMax = k.value; }
    if (!Number.isFinite(yMin)) { yMin = 0; yMax = 1; }
    const spread = yMax - yMin;
    const padY = spread > 1e-6 ? spread * 0.2 : Math.max(0.25, Math.abs(yMax) * 0.25);
    yMin -= padY; yMax += padY;
    const innerY = (v) => top + 8 + (1 - (clamp(Number(v), yMin, yMax) - yMin) / Math.max(1e-6, yMax - yMin)) * Math.max(4, height - 16);
    const valueAt = (y) => yMax - ((y - (top + 8)) / Math.max(4, height - 16)) * (yMax - yMin);
    const frameAt = (x) => vStart + ((x - x0) / Math.max(1, plotW)) * span;
    const row = { path: channel.path, param: channel.param, keys, top, height, yMin, yMax, x0, x1, frameToX, innerY, valueAt, frameAt, view: { start: vStart, end: vEnd, zoomed: Boolean(view) } };
    rows.push(row);
    if (idx % 2 === 1) { ctx.fillStyle = colBorder; ctx.globalAlpha = 0.12; ctx.fillRect(0, top, cssW, height); ctx.globalAlpha = 1; }
    if (loop) {
      ctx.fillStyle = colAccent; ctx.globalAlpha = 0.08;
      ctx.fillRect(frameToX(loop[0]), top, Math.max(1, frameToX(loop[1]) - frameToX(loop[0])), height);
      ctx.globalAlpha = 1;
    }
    ctx.strokeStyle = colBorder; ctx.globalAlpha = 0.55; ctx.lineWidth = 1;
    ctx.beginPath();
    for (let i = 1; i < 4; i++) { const gx = Math.round(x0 + (plotW * i) / 4) + 0.5; ctx.moveTo(gx, top); ctx.lineTo(gx, top + height); }
    ctx.stroke();
    ctx.globalAlpha = 1;
    ctx.fillStyle = colFg; ctx.font = `bold ${fontS} ${fontStack}`; ctx.textBaseline = "middle";
    ctx.fillText(fitText(ctx, channel.param.label, labelW - 8), 4, top + height * 0.36);
    ctx.fillStyle = colMuted; ctx.font = `${fontS} ${fontMono}`;
    ctx.fillText(fitText(ctx, channel.path, labelW - 8), 4, top + height * 0.68);
    if (idx === 0) {
      ctx.fillStyle = colMuted; ctx.font = `${fontS} ${fontMono}`; ctx.textAlign = "center";
      for (let i = 0; i <= 4; i++) {
        const f = Math.round(vStart + (span * i) / 4);
        const tx = clamp(frameToX(f), x0 + 12, x1 - 12);
        ctx.fillText(String(f), tx, top + 8);
      }
      ctx.textAlign = "left";
    }
    if (yMin < 0 && yMax > 0) {
      ctx.strokeStyle = colMuted; ctx.globalAlpha = 0.5; ctx.setLineDash([3, 3]);
      ctx.beginPath(); const zy = Math.round(innerY(0)) + 0.5; ctx.moveTo(x0, zy); ctx.lineTo(x1, zy); ctx.stroke();
      ctx.setLineDash([]); ctx.globalAlpha = 1;
    }
    const n = clamp(Math.round(plotW / 3), 24, 240);
    ctx.strokeStyle = colAccent; ctx.lineWidth = 1.6; ctx.beginPath();
    let firstPoint = true;
    for (let i = 0; i <= n; i++) {
      const f = vStart + (span * i) / n;
      let v = state.engine?.timelineValue ? state.engine.timelineValue(channel.path, f) : NaN;
      if (!Number.isFinite(v)) v = keys[0]?.value ?? 0;
      samples++;
      const px = frameToX(f), py = innerY(v);
      if (firstPoint) { ctx.moveTo(px, py); firstPoint = false; } else ctx.lineTo(px, py);
    }
    ctx.stroke();
    for (const k of keys) {
      if (Number(k.frame) < vStart - 0.001 || Number(k.frame) > vEnd + 0.001) continue;
      const kx = frameToX(k.frame), ky = innerY(k.value);
      const kind = TIMELINE_INTERPS.includes(k.interpolation) ? k.interpolation : "linear";
      const selected = sel && sel.path === channel.path && Number(sel.frame) === Number(k.origFrame) && !drag;
      if (selected) {
        ctx.strokeStyle = colSelect; ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(kx, ky, 8.5, 0, Math.PI * 2); ctx.stroke();
      }
      ctx.fillStyle = colBg; ctx.strokeStyle = colAccent; ctx.lineWidth = 2;
      ctx.beginPath();
      if (kind === "smooth") ctx.arc(kx, ky, 4.5, 0, Math.PI * 2);
      else if (kind === "bezier") ctx.arc(kx, ky, 5, 0, Math.PI * 2);
      else if (kind === "step") { ctx.moveTo(kx, ky - 5.5); ctx.lineTo(kx + 5.5, ky); ctx.lineTo(kx, ky + 5.5); ctx.lineTo(kx - 5.5, ky); ctx.closePath(); }
      else ctx.rect(kx - 4.5, ky - 4.5, 9, 9);
      if (kind === "linear" || kind === "step") { ctx.fillStyle = colAccent; ctx.fill(); ctx.strokeStyle = colFg; ctx.lineWidth = 1; ctx.stroke(); }
      else { ctx.fill(); if (kind === "bezier") { ctx.strokeStyle = colAccent; ctx.stroke(); ctx.fillStyle = colAccent; ctx.beginPath(); ctx.arc(kx, ky, 1.8, 0, Math.PI * 2); ctx.fill(); } else ctx.stroke(); }
      hits.push({ kind: "key", path: channel.path, frame: k.origFrame, value: Number(k.value), x: kx, y: ky });
    }
    if (channel.path === selPath) {
      ctx.lineWidth = 1.2;
      keys.forEach((k, idxK) => {
        if (k.interpolation !== "bezier") return;
        if (Number(k.frame) < vStart - 0.001 || Number(k.frame) > vEnd + 0.001) return;
        const kx = frameToX(k.frame), ky = innerY(k.value);
        const [hIn, hOut] = timelineHandlesOf(channel.path, k.origFrame);
        const prev = keys[idxK - 1] || null;
        const next = keys[idxK + 1] || null;
        const useDrag = drag && drag.kind === "handle" && drag.path === channel.path && Number(drag.fromFrame) === Number(k.origFrame);
        const pieces = [];
        if (prev) pieces.push({ which: "in", h: useDrag && drag.which === "in" ? [drag.dx, drag.dy] : hIn, minDx: Number(prev.frame) - Number(k.frame), maxDx: 0 });
        if (next) pieces.push({ which: "out", h: useDrag && drag.which === "out" ? [drag.dx, drag.dy] : hOut, minDx: 0, maxDx: Number(next.frame) - Number(k.frame) });
        for (const piece of pieces) {
          const hx = frameToX(Number(k.frame) + piece.h[0]);
          const hy = innerY(Number(k.value) + piece.h[1]);
          ctx.strokeStyle = colAccent; ctx.globalAlpha = 0.75;
          ctx.beginPath(); ctx.moveTo(kx, ky); ctx.lineTo(hx, hy); ctx.stroke();
          ctx.globalAlpha = 1;
          ctx.fillStyle = colAccent; ctx.strokeStyle = colBg; ctx.lineWidth = 1.5;
          ctx.beginPath(); ctx.arc(hx, hy, 4, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
          hits.push({ kind: "handle", path: channel.path, frame: k.origFrame, which: piece.which, x: hx, y: hy, hf: Number(k.frame) + piece.h[0], hv: Number(k.value) + piece.h[1], minDx: piece.minDx, maxDx: piece.maxDx, row });
        }
      });
    }
    ctx.strokeStyle = colBorder; ctx.lineWidth = 1; ctx.beginPath();
    const sy = Math.round(top + height) + 0.5; ctx.moveTo(0, sy); ctx.lineTo(cssW, sy); ctx.stroke();
  });
  if (channels.length) {
    const px = Math.round(frameToX(state.frame || 0)) + 0.5;
    ctx.strokeStyle = colFg; ctx.globalAlpha = 0.8; ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(px, 4); ctx.lineTo(px, 4 + channels.length * rowH - 4); ctx.stroke();
    ctx.globalAlpha = 1;
  }
  const drawMs = +(performance.now() - t0).toFixed(2);
  state.curveLayout = { w: cssW, h: cssH, rowH, labelW, x0, x1, rows, hits, drawMs, samples, view: { start: vStart, end: vEnd, zoomed: Boolean(view) } };
  const read = $("#tl-curve-read");
  if (read) read.textContent = `${channels.length} channel${channels.length === 1 ? "" : "s"} · ${tl.keys.length} keys${view ? ` · view ${Math.round(vStart)}–${Math.round(vEnd)}` : ""} · draw ${drawMs} ms`;
  const zoomReset = $("#tl-curve-reset-zoom");
  if (zoomReset) zoomReset.disabled = !view;
}
function renderCurveKeyList(tl, path) {
  const body = $("#tl-key-rows");
  if (!body) return;
  // A per-node key list: every keyed channel of the selected timeline node
  // group (Volume, an Emitter, a Shape, Particle / Burst) and, in the Preset
  // keys group, every keyed path a loaded preset or project carries outside
  // the fixed parameter menus. Selecting any row focuses that parameter.
  const scope = timelineScopeOf($("#tl-path")?.value) || state.tlScope || "volume";
  const group = timelineScopeGroups().find((g) => g.scope === scope) || timelineScopeGroups()[0];
  const rows = [];
  for (const info of group.params) {
    const param = curveParamInfo(info.path);
    const keys = tl.keys.filter((k) => k.path === info.path).sort((a, b) => Number(a.frame) - Number(b.frame));
    for (const k of keys) rows.push({ param, k });
  }
  if (!rows.length) {
    const label = group.scope === "preset" ? "preset keys" : group.label;
    body.innerHTML = `<tr><td colspan="5" class="oe-kl-empty">No keys for ${esc(label)} yet. Add a key below or double-click a curve row.</td></tr>`;
    return;
  }
  const opts = (cur) => TIMELINE_INTERPS.map((k) => `<option value="${k}"${k === cur ? " selected" : ""}>${k[0].toUpperCase() + k.slice(1)}</option>`).join("");
  const sel = state.tlSelected;
  body.innerHTML = rows.map(({ param, k }) => {
    const kind = TIMELINE_INTERPS.includes(k.interpolation) ? k.interpolation : "linear";
    const on = sel && sel.path === k.path && Number(sel.frame) === Number(k.frame);
    const step = param.fallback ? 0.01 : (param.step >= 0.1 ? 0.1 : 0.01);
    const label = param.label && param.label !== k.path ? `${param.label} · ${k.path}` : k.path;
    return `<tr data-path="${esc(k.path)}" data-frame="${Number(k.frame)}" tabindex="0" aria-selected="${on ? "true" : "false"}"${on ? ' class="selected"' : ""}><td class="oe-kl-name" title="${esc(label)}">${esc(param.label)}<span class="oe-kl-path">${esc(k.path)}</span></td>
      <td><span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-kl-frame" data-field="frame" type="number" step="1" value="${Number(k.frame)}" aria-label="${esc(param.label)} key frame"></span></td>
      <td><span class="spectrum-NumberField spectrum-NumberField--sizeS"><input class="spectrum-NumberField-input oe-kl-value" data-field="value" type="number" step="${step}" value="${+Number(k.value).toFixed(3)}" aria-label="${esc(param.label)} key value"></span></td>
      <td><span class="spectrum-Picker spectrum-Picker--sizeS"><select class="spectrum-Picker-input oe-kl-interp" data-field="interp" aria-label="${esc(param.label)} key interpolation">${opts(kind)}</select></span></td>
      <td class="oe-kl-actions"><button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" type="button" data-action="jump" title="Move the playhead to this key">Go</button><button class="spectrum-ActionButton spectrum-ActionButton--sizeS spectrum-ActionButton--quiet oe-icon-only" type="button" data-action="delete" title="Delete this key" aria-label="Delete key on frame ${Number(k.frame)}"><span data-icon="trash"></span></button></td></tr>`;
  }).join("");
  body.querySelectorAll("[data-icon]").forEach((el) => { el.innerHTML = icon(el.dataset.icon, 12); });
}
// ---------- curve key clipboard and right-click menu ----------
function curveKeyLabel(path) { return curveParamInfo(path).label; }
function selectedCurveKey() {
  const sel = state.tlSelected, tl = timelineOf();
  if (!sel || !tl) return null;
  const key = tl.keys.find((k) => k.path === sel.path && Number(k.frame) === Number(sel.frame));
  return key ? { path: sel.path, key } : null;
}
function focusCurveKey(path, frame) {
  const group = timelineScopeGroups().find((g) => g.params.some((p) => p.path === path));
  if (group) {
    buildTimelineParams(group.scope, path);
    state.tlScope = group.scope;
    const sel = $("#tl-path");
    if (sel) sel.value = `${group.scope}|${path}`;
  }
  state.tlSelected = { path, frame: Number(frame) };
}
// Copies one key (value, interpolation and Bezier handles) into an in-page
// clipboard. The OS clipboard is not used, so copying large text still works.
function copyTimelineKey(path, frame) {
  const tl = timelineOf();
  if (!tl) return false;
  const picked = path != null && frame != null
    ? tl.keys.find((k) => k.path === path && Number(k.frame) === Number(frame))
    : selectedCurveKey()?.key;
  const from = path != null && frame != null ? path : state.tlSelected?.path;
  if (!picked || !from) { showToast("Select a key first to copy it.", "error"); return false; }
  state.keyClip = {
    path: from,
    key: clone({
      frame: Number(picked.frame),
      value: Number(picked.value),
      interpolation: TIMELINE_INTERPS.includes(picked.interpolation) ? picked.interpolation : "linear",
      handle_in: Array.isArray(picked.handle_in) ? picked.handle_in : [0, 0],
      handle_out: Array.isArray(picked.handle_out) ? picked.handle_out : [0, 0],
    }),
  };
  showToast(`Copied ${curveKeyLabel(from)} key ${state.keyClip.key.frame} = ${+state.keyClip.key.value.toFixed(3)}.`);
  return true;
}
// Pastes the copied key's value, interpolation and handles on the target
// parameter at the given frame (the playhead by default). A key already on
// that frame is replaced. One undo step.
function pasteTimelineKey(targetPath, atFrame) {
  const clip = state.keyClip, tl = timelineOf();
  if (!clip || !tl) { showToast("Nothing to paste: copy a key first.", "error"); return false; }
  if (state.busy) return false;
  const path = targetPath || timelinePathOf($("#tl-path")?.value);
  const param = curveParamInfo(path);
  const frame = clamp(Math.round(Number(atFrame != null ? atFrame : (state.frame || 0)) || 0), tl.start, tl.end);
  const replaced = tl.keys.some((k) => k.path === path && Number(k.frame) === frame);
  const lo = param.fallback ? -1000 : param.min;
  const hi = param.fallback ? 1000 : param.max;
  const value = clamp(Number(clip.key.value), lo, hi);
  const interp = TIMELINE_INTERPS.includes(clip.key.interpolation) ? clip.key.interpolation : "linear";
  const ok = applyEdit(() => {
    const k = timelineSetKey(path, frame, value, interp);
    if (!k) return;
    k.interpolation = interp;
    k.handle_in = [...(clip.key.handle_in || [0, 0])];
    k.handle_out = [...(clip.key.handle_out || [0, 0])];
    sortTimelineKeys(tl);
  }, { rerender: true });
  if (ok) {
    focusCurveKey(path, frame);
    showToast(`Pasted ${param.label} key at frame ${frame} = ${+value.toFixed(3)}${replaced ? " (replaced the key there)" : ""}.`);
    updateTimelineUi(true);
  }
  return ok;
}
function copySelectedTimelineKey() { return copyTimelineKey(); }
function pasteTimelineKeyAtPlayhead() {
  return pasteTimelineKey(timelinePathOf($("#tl-path")?.value), state.frame || 0);
}
function closeCurveMenu() {
  const menu = $("#tl-curve-menu");
  if (menu) menu.hidden = true;
  state.curveMenu = null;
}
function openCurveMenu(clientX, clientY, hit, point) {
  const menu = $("#tl-curve-menu"), tl = timelineOf();
  if (!menu || !tl || state.busy) { closeCurveMenu(); return; }
  const L = state.curveLayout;
  if (!L) return;
  const row = hit ? L.rows.find((r) => r.path === hit.path) : L.rows.find((r) => point.y >= r.top && point.y <= r.top + r.height);
  if (!row) { closeCurveMenu(); return; }
  const path = row.path;
  const key = hit && hit.kind === "key" ? tl.keys.find((k) => k.path === path && Number(k.frame) === Number(hit.frame)) : null;
  const selected = state.tlSelected && state.tlSelected.path === path ? tl.keys.find((k) => k.path === path && Number(k.frame) === Number(state.tlSelected.frame)) : null;
  const target = key || selected || null;
  const kind = target ? (TIMELINE_INTERPS.includes(target.interpolation) ? target.interpolation : "linear") : null;
  const pasteFrame = clamp(Math.round(state.frame || 0), tl.start, tl.end);
  state.curveMenu = { path, frame: target ? Number(target.frame) : null };
  const item = (action, label, extra = "", disabled = false) => `<button type="button" role="menuitem" class="oe-curve-menu-item spectrum-Menu-item${extra}" data-curve-action="${action}"${disabled ? " disabled" : ""}>${label}</button>`;
  let h = `<div class="oe-curve-menu-title">${esc(curveParamInfo(path).label)} · ${target ? `key ${target.frame}` : esc(path)}</div>`;
  h += item("copy", target ? "Copy key" : "Copy key (select a key)", "", !target);
  h += item("paste", `Paste at frame ${pasteFrame}`, "", !state.keyClip);
  h += item("delete", "Delete key", "", !target);
  h += `<div class="oe-curve-menu-sep" role="separator"></div><div class="oe-curve-menu-title">Interpolation</div>`;
  for (const k of TIMELINE_INTERPS) h += item(`interp:${k}`, `${kind === k ? "✓ " : ""}${k[0].toUpperCase() + k.slice(1)}`, kind === k ? " is-current" : "", !target);
  menu.innerHTML = h;
  menu.hidden = false;
  const rect = menu.getBoundingClientRect();
  const vw = window.innerWidth, vh = window.innerHeight;
  menu.style.left = `${Math.max(4, Math.min(clientX, vw - rect.width - 4))}px`;
  menu.style.top = `${Math.max(4, Math.min(clientY, vh - rect.height - 4))}px`;
}
function updateTimelineUi(force = false) {
  const tl = timelineOf();
  const scrub = $("#tl-scrub");
  if (!tl || !scrub) return;
  scrub.min = String(tl.start);
  scrub.max = String(tl.end);
  const frame = clamp(Math.round(state.frame || 0), tl.start, tl.end);
  if (force || document.activeElement !== scrub) scrub.value = String(frame);
  const value = buildTimelineParams();
  const path = timelinePathOf(value);
  const set = (id, text) => { const el = document.getElementById(id); if (el && el.textContent !== text) el.textContent = text; };
  set("tl-frame", String(frame));
  set("tl-end", String(tl.end));
  set("tl-keycount", String(tl.keys.length));
  const valEl = $("#tl-value");
  if (valEl && (force || document.activeElement !== valEl)) valEl.value = String(+timelineShownValue(path, frame).toFixed(3));
  const has = tl.keys.some((k) => k.path === path && Number(k.frame) === frame);
  const anyForPath = tl.keys.some((k) => k.path === path);
  if (state.tlSelected && !tl.keys.some((k) => k.path === state.tlSelected.path && Number(k.frame) === Number(state.tlSelected.frame))) state.tlSelected = null;
  const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
  const anySelected = state.tlSelected || null;
  set("tl-note", has ? `key on frame ${frame}` : (selected ? `selected key on frame ${selected.frame} — Delete removes it` : (anyForPath ? "no key here" : "no keys for this value")));
  const frameEl = $("#tl-key-frame");
  if (frameEl) {
    frameEl.disabled = !selected;
    if (force || document.activeElement !== frameEl) frameEl.value = selected ? String(selected.frame) : "";
    frameEl.title = selected ? `Selected ${timelineParam(path).label} key frame; type a frame (${tl.start}–${tl.end}) and press Enter` : "Select a key to edit its frame";
  }
  const rm = $("#tl-remove");
  if (rm) {
    rm.disabled = !(has || anySelected);
    rm.title = anySelected ? `Delete the selected key on frame ${anySelected.frame}` : "Remove the key on the current frame";
  }
  const add = $("#tl-add");
  if (add) add.textContent = has ? "Update key" : "Add key";
  const interp = $("#tl-interp");
  if (interp) {
    const interpFrame = selected ? selected.frame : frame;
    interp.disabled = !(has || selected);
    const kind = timelineInterpolationAt(path, interpFrame);
    if (document.activeElement !== interp || force) interp.value = kind;
  }
  renderTimelineKeys(tl, path, frame);
  const curves = $("#tl-curves");
  if (curves) {
    const open = Boolean(state.curvesOpen);
    curves.hidden = !open;
    const toggle = $("#tl-curves-toggle");
    if (toggle) { toggle.setAttribute("aria-expanded", open ? "true" : "false"); toggle.classList.toggle("is-active", open); }
    const snap = $("#tl-snap");
    if (snap) snap.checked = Boolean(tl.snap);
    const stepEl = $("#tl-snap-step");
    if (stepEl && (force || document.activeElement !== stepEl)) stepEl.value = String(tl.snap_step);
    const loop = timelineLoopRange();
    const clearLoop = $("#tl-loop-clear");
    if (clearLoop) clearLoop.disabled = !loop;
    set("tl-loop-read", loop ? `loop ${loop[0]}–${loop[1]}` : "loop: whole range");
    const resetH = $("#tl-reset-handles");
    if (resetH) {
      const pickedKey = selected ? tl.keys.find((k) => k.path === path && Number(k.frame) === Number(selected.frame)) : null;
      resetH.disabled = !(pickedKey && pickedKey.interpolation === "bezier");
    }
    const copyBtn = $("#tl-copy-key");
    if (copyBtn) copyBtn.disabled = !(anySelected && tl.keys.some((k) => k.path === anySelected.path && Number(k.frame) === Number(anySelected.frame)));
    const pasteBtn = $("#tl-paste-key");
    if (pasteBtn) pasteBtn.disabled = !state.keyClip || Boolean(state.busy);
    if (state.curveMenu && (state.busy || !tl.keys.some((k) => k.path === state.curveMenu.path && (state.curveMenu.frame == null || Number(k.frame) === Number(state.curveMenu.frame))))) closeCurveMenu();
    renderCurveKeyList(tl, path);
    renderCurveEditor();
  }
}
// Categorical tick colours come from the Spectrum 2 palette tokens, so they
// follow the dark and light schemes. Read once on first use.
const TL_TICK_COLOR_TOKENS = ["red", "orange", "yellow", "green", "celery", "seafoam", "cyan", "blue", "indigo", "purple", "magenta", "chartreuse"];
let tlTickColors = null;
function tickColors() {
  if (!tlTickColors) {
    const styles = getComputedStyle(document.documentElement);
    tlTickColors = TL_TICK_COLOR_TOKENS.map((name) => (styles.getPropertyValue(`--spectrum-${name}-visual-color`) || "").trim());
  }
  return tlTickColors;
}
// A tick per key for every parameter in the selected menu group, drawn in a
// thin rail above the key markers. Clicking a tick switches to that parameter
// and selects the key.
function selectTimelineKey(path, keyFrame) {
  const tl = timelineOf();
  if (!tl) return false;
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === Number(keyFrame));
  if (!key) return false;
  const sel = $("#tl-path");
  const groups = timelineScopeGroups();
  let group = groups.find((g) => g.scope === timelineScopeOf(sel?.value) && g.params.some((p) => p.path === path));
  if (!group) group = groups.find((g) => g.params.some((p) => p.path === path));
  if (sel && group) {
    const value = `${group.scope}|${path}`;
    if (sel.value !== value) sel.value = value;
    state.tlScope = group.scope;
  }
  state.tlSelected = { path, frame: Number(key.frame) };
  updateTimelineUi(true);
  const note = document.getElementById("tl-note");
  if (note) note.textContent = `selected ${paramsLabel(timelineParam(path))} key frame ${key.frame} — Delete removes it`;
  return true;
}
function renderTimelineTicks(tl, pct) {
  const rail = $("#tl-ticks");
  if (!rail) return;
  rail.querySelectorAll(".oe-tl-tick").forEach((el) => el.remove());
  const selValue = $("#tl-path")?.value || "";
  const scope = timelineScopeOf(selValue);
  const group = timelineScopeGroups().find((g) => g.scope === scope) || timelineScopeGroups()[0];
  const selected = state.tlSelected;
  group.params.forEach((p, idx) => {
    const colors = tickColors();
    const color = colors[idx % colors.length] || "currentColor";
    for (const key of tl.keys.filter((k) => k.path === p.path).sort((a, b) => Number(a.frame) - Number(b.frame))) {
      const el = document.createElement("button");
      el.type = "button";
      const isSelected = Boolean(selected && selected.path === p.path && Number(selected.frame) === Number(key.frame));
      el.className = `oe-tl-tick spectrum-ActionButton spectrum-ActionButton--sizeS spectrum-ActionButton--quiet${isSelected ? " selected" : ""}`;
      el.style.left = pct(key.frame);
      el.style.background = color;
      el.dataset.path = p.path;
      el.dataset.frame = String(key.frame);
      el.dataset.scope = scope;
      el.dataset.param = String(idx);
      el.title = `${p.label} key frame ${key.frame} = ${+Number(key.value).toFixed(3)} — click to select`;
      el.setAttribute("aria-label", `${p.label} tick frame ${key.frame}${isSelected ? ", selected" : ""}`);
      el.addEventListener("click", (ev) => { ev.preventDefault(); ev.stopPropagation(); selectTimelineKey(p.path, Number(key.frame)); });
      rail.appendChild(el);
    }
  });
}
function renderTimelineKeys(tl, path, frame) {
  const track = $("#tl-track");
  if (!track) return;
  const span = Math.max(1, tl.end - tl.start);
  const pct = (f) => `${((clamp(Number(f), tl.start, tl.end) - tl.start) / span) * 100}%`;
  track.querySelectorAll(".oe-tl-key").forEach((el) => el.remove());
  const band = $("#tl-loop-band");
  if (band) {
    const loop = timelineLoopRange();
    band.hidden = false;
    band.classList.toggle("unset", !loop);
    const a = loop ? loop[0] : tl.start, b = loop ? loop[1] : tl.end;
    band.style.left = pct(a);
    band.style.width = `${((b - a) / span) * 100}%`;
  }
  renderTimelineTicks(tl, pct);
  const label = timelineParam(path).label;
  const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
  for (const key of tl.keys.filter((k) => k.path === path).sort((a, b) => Number(a.frame) - Number(b.frame))) {
    const kind = TIMELINE_INTERPS.includes(key.interpolation) ? key.interpolation : "linear";
    const el = document.createElement("button");
    el.type = "button";
    const isSelected = Boolean(selected && Number(selected.frame) === Number(key.frame));
    el.className = `oe-tl-key spectrum-ActionButton spectrum-ActionButton--sizeS spectrum-ActionButton--quiet ${kind}${Number(key.frame) === frame ? " current" : ""}${isSelected ? " selected" : ""}`;
    el.style.left = pct(key.frame);
    el.dataset.frame = String(key.frame);
    el.dataset.path = path;
    el.dataset.value = String(key.value);
    el.dataset.interp = kind;
    el.title = `${label} key frame ${key.frame} = ${+Number(key.value).toFixed(3)} (${kind}). Drag sideways to move the frame, up/down to change the value. Click to select; Delete or Remove key removes it.`;
    el.setAttribute("aria-label", `Key frame ${key.frame}, value ${+Number(key.value).toFixed(3)}, ${kind}${isSelected ? ", selected" : ""}`);
    el.addEventListener("pointerdown", (ev) => beginTimelineKeyDrag(ev, path, Number(key.frame), track));
    track.appendChild(el);
  }
  const playhead = $("#tl-playhead");
  if (playhead) playhead.style.left = pct(frame);
  const laneLabel = $("#tl-lane-label");
  if (laneLabel) laneLabel.textContent = `${label} keys`;
  track.title = "Drag a key sideways to move its frame, up/down to change its value. Click a key to select it, then press Delete or click Remove key.";
}
function beginTimelineKeyDrag(ev, path, fromFrame, track) {
  if (ev.button !== undefined && ev.button !== 0) return;
  const tl = timelineOf();
  if (!tl) return;
  ev.preventDefault();
  const el = ev.currentTarget;
  const key = tl.keys.find((k) => k.path === path && Number(k.frame) === fromFrame);
  if (!key) return;
  const param = timelineParam(path);
  const rect = track.getBoundingClientRect();
  const span = Math.max(1, tl.end - tl.start);
  const frameAt = (clientX) => timelineSnapFrame(tl.start + ((clientX - rect.left) / Math.max(1, rect.width)) * span);
  const startValue = Number(key.value) || 0;
  const decimals = param.step >= 0.1 ? 1 : 2;
  const quantum = 10 ** decimals;
  let targetFrame = fromFrame;
  let targetValue = startValue;
  let movedX = false;
  let movedY = false;
  let popup = null;
  const startX = ev.clientX;
  const startY = ev.clientY;
  const valueText = () => String(+(targetValue).toFixed(decimals));
  const placePopup = () => {
    if (!popup) {
      popup = document.createElement("span");
      popup.className = "oe-tl-dragval";
      track.appendChild(popup);
    }
    popup.textContent = `${valueText()}`;
    popup.style.left = `${((clamp(targetFrame, tl.start, tl.end) - tl.start) / span) * 100}%`;
  };
  try { el.setPointerCapture(ev.pointerId); } catch (e) { /* pointer capture is optional */ }
  const onMove = (e2) => {
    const dx = e2.clientX - startX;
    const dy = e2.clientY - startY;
    if (Math.abs(dx) > 2) movedX = true;
    if (Math.abs(dy) > 2) movedY = true;
    if (movedX) {
      targetFrame = frameAt(e2.clientX);
      el.style.left = `${((targetFrame - tl.start) / span) * 100}%`;
    }
    if (movedY) {
      // 100 px of vertical drag spans the parameter's slider range.
      const range = Math.max(1e-6, param.max - param.min);
      const raw = startValue - (dy / 100) * range;
      targetValue = clamp(Math.round(raw * quantum) / quantum, param.min, param.max);
    }
    const note = document.getElementById("tl-note");
    if (note) {
      if (movedY && movedX) note.textContent = `drag to frame ${targetFrame} = ${valueText()}`;
      else if (movedY) note.textContent = `drag value ${valueText()}`;
      else if (movedX) note.textContent = `drag to frame ${targetFrame}`;
    }
    if (movedX || movedY) placePopup();
  };
  const finish = (commit) => {
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
    window.removeEventListener("pointercancel", onCancel);
    if (popup) popup.remove();
    const changedFrame = targetFrame !== fromFrame;
    const changedValue = Math.abs(targetValue - startValue) > 1e-9;
    if (commit && !movedX && !movedY) {
      // A plain click selects the key; Delete, Backspace or Remove key deletes it.
      selectTimelineKey(path, fromFrame);
      return;
    }
    state.tlSelected = null;
    if (commit && (changedFrame || changedValue)) {
      const label = param.label;
      const ok = applyEdit(() => timelineMoveKeyValue(path, fromFrame, targetFrame, targetValue), { rerender: true });
      if (ok) {
        state.tlSelected = null;
        showToast(changedFrame && changedValue ? `Moved ${label} key to frame ${targetFrame} = ${valueText()}.` : changedFrame ? `Moved ${label} key from frame ${fromFrame} to frame ${targetFrame}.` : `Set ${label} key on frame ${fromFrame} to ${valueText()}.`);
      } else showToast(`Frame ${targetFrame} already has a ${label} key.`, "error");
    }
    updateTimelineUi(true);
  };
  const onUp = () => finish(true);
  const onCancel = () => finish(false);
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
  window.addEventListener("pointercancel", onCancel);
}
function paramsLabel(param) { return param.label || param.path; }
function deleteSelectedTimelineKey() {
  const selected = state.tlSelected;
  const tl = timelineOf();
  if (!selected || !tl) return false;
  const label = timelineParam(selected.path).label;
  const ok = applyEdit(() => timelineRemoveKey(selected.path, selected.frame), { rerender: true });
  if (ok) {
    state.tlSelected = null;
    showToast(`Deleted the ${label} key on frame ${selected.frame}.`);
    updateTimelineUi(true);
  }
  return ok;
}
function timelineEditKey(add) {
  const tl = timelineOf();
  if (!tl || !state.engine) return false;
  const value = buildTimelineParams();
  const path = timelinePathOf(value);
  const param = timelineParam(path);
  const frame = clamp(Math.round(state.frame || 0), tl.start, tl.end);
  if (add) {
    let v = Number($("#tl-value")?.value);
    if (!Number.isFinite(v)) v = timelineShownValue(path, frame);
    v = clamp(v, -1000, 1000);
    const interpSel = $("#tl-interp");
    const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
    const keyFrame = selected ? selected.frame : frame;
    const interp = TIMELINE_INTERPS.includes(interpSel?.value) && (selected || tl.keys.some((k) => k.path === path && Number(k.frame) === frame)) ? interpSel.value : "linear";
    const ok = applyEdit(() => { timelineSetKey(path, keyFrame, v, interp); }, { rerender: true });
    if (ok) {
      state.tlSelected = null;
      showToast(`Keyed ${param.label} = ${v} on frame ${keyFrame}.`);
    }
    return ok;
  }
  const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
  if (selected) return deleteSelectedTimelineKey();
  const has = tl.keys.some((k) => k.path === path && Number(k.frame) === frame);
  if (!has) return false;
  const ok = applyEdit(() => timelineRemoveKey(path, frame), { rerender: true });
  if (ok) showToast(`Removed the ${param.label} key on frame ${frame}.`);
  return ok;
}
// Typing a frame number moves the selected key to that exact frame. An empty
// or non-numeric entry leaves the key unchanged. Frames are clamped to the
// timeline range and a frame that already has a key of the same parameter is
// refused with a message (same collision rule as dragging a key).
function moveSelectedTimelineKeyToFrame(raw) {
  const tl = timelineOf();
  if (!tl) return false;
  const selected = state.tlSelected;
  const path = selected?.path || "";
  const from = Number(selected?.frame);
  const has = path && tl.keys.some((k) => k.path === path && Number(k.frame) === from);
  const frameEl = $("#tl-key-frame");
  if (!has) { updateTimelineUi(true); return false; }
  const text = String(raw ?? "").trim();
  const n = text === "" ? NaN : Number(text);
  if (!Number.isFinite(n)) { updateTimelineUi(true); return false; }
  const to = clamp(Math.round(n), tl.start, tl.end);
  if (to === from) { if (frameEl) frameEl.value = String(from); return false; }
  const param = timelineParam(path);
  if (tl.keys.some((k) => k.path === path && Number(k.frame) === to)) {
    showToast(`Frame ${to} already has a ${param.label} key.`, "error");
    updateTimelineUi(true);
    return false;
  }
  const ok = applyEdit(() => timelineMoveKey(path, from, to), { rerender: true });
  if (ok) {
    state.tlSelected = { path, frame: to };
    showToast(`Moved ${param.label} key from frame ${from} to frame ${to}.`);
    updateTimelineUi(true);
    const note = document.getElementById("tl-note");
    if (note) note.textContent = `selected ${param.label} key frame ${to} — Delete removes it`;
  } else {
    updateTimelineUi(true);
  }
  return ok;
}
function seekFrame(target) {
  if (!state.engine || state.busy) return state.frame || 0;
  pause();
  const tl = timelineOf();
  const start = tl ? tl.start : 0;
  const end = tl ? tl.end : 100000;
  const frame = clamp(Math.round(Number(target) || 0), start, end);
  if (state.solver.enabled) {
    // Scrubbing runs in the worker: reset + replay when moving back, step the
    // difference when moving forward. The main thread only posts and waits.
    const cur = state.frame || 0;
    if (frame === cur) { updateReadout(); updateTimelineUi(true); return Promise.resolve(frame); }
    state.busy = true;
    return solverPost("seek", { target: frame }).then((r) => {
      state.busy = false;
      if (r) { state.fieldsDirty = true; state.lastRenderAt = 0; }
      updateReadout();
      updateTimelineUi(true);
      return state.frame;
    }).catch((err) => {
      state.busy = false;
      workerFailed(err);
      return state.frame;
    });
  }
  const cur = state.engine.frame();
  state.busy = true;
  try {
    if (frame < cur) {
      state.engine.reset();
      if (state.secondActive && state.secondEngine) state.secondEngine.reset();
      state.renderer?.clearVolume();
    }
    let togo = frame - state.engine.frame();
    while (togo > 0) {
      const n = Math.min(togo, 12);
      state.engine.step(n);
      if (state.secondActive && state.secondEngine) state.secondEngine.step(n);
      togo -= n;
    }
    state.frame = state.engine.frame();
    state.substeps = state.engine.lastSubsteps();
    state.fieldsDirty = true;
    state.renderDirty = true;
    state.lastRenderAt = 0;
  } catch (err) {
    showToast("Could not move to that frame: " + shortError(err.message), "error");
  }
  state.busy = false;
  updateReadout();
  updateTimelineUi(true);
  return state.frame;
}

// ---------- playback and camera ----------
function setPlaying(on) {
  state.playing = Boolean(on && state.engine && state.renderer);
  const label = $("#play-label"); const ic = $("#play-icon");
  if (label) label.textContent = state.playing ? "Pause" : "Play";
  if (ic) ic.innerHTML = icon(state.playing ? "pause" : "play", 16);
  if (state.playing) { state.fpsAccum = { frames: 0, ms: 0 }; state.fps = 0; state.solver.lastStepDone = performance.now(); } else { state.fps = 0; }
  state.lastRenderAt = 0;
  updateReadout();
}
function pause() { if (state.playing) setPlaying(false); }
function togglePlay() {
  if (!state.engine || !state.renderer) return;
  setPlaying(!state.playing);
}
function stepButton() {
  if (!state.engine || state.busy) return;
  pause();
  stepSim(1);
  state.lastRenderAt = 0;
  updateReadout();
}
function resetSim() {
  if (!state.engine || state.busy) return;
  pause();
  if (state.solver.enabled) {
    state.frame = 0; state.substeps = 0; state.forceCalls = 0; state.stepMs = 0; state.renderMs = 0; state.frameMs = 0;
    state.solver.stats = zeroStats();
    state.solver.payload = null;
    // The page's own engine supplies the particle sprites; reset it as the
    // main-thread path does so frame 0 does not draw stale sprites.
    try { state.engine.reset(); } catch (err) { /* the worker reset still runs */ }
    state.renderer?.clearVolume();
    state.fieldsDirty = false; state.renderDirty = true; state.lastRenderAt = 0;
    const resetting = solverPost("reset", {}).then((r) => {
      if (r) {
        state.frame = r.frame; state.substeps = 0; state.forceCalls = 0;
        // A playback step reply can arrive between the click and the reset
        // reply, and an older render can still be in flight. Upload the empty
        // fields from the reset page engine and invalidate older draws so the
        // first frame after Reset is always empty.
        const p = state.engine.packed();
        state.solver.payload = state.renderer?.api === "webgl1"
          ? gl1Payload(state.engine)
          : { kind: "webgl2", res: p.res, cells: p.cells, fields: p.fields, velocity: p.velocity };
        state.renderer?.clearVolume();
        state.fieldsDirty = true; state.renderDirty = true; state.lastRenderAt = 0;
      }
      updateReadout();
    }).catch((err) => workerFailed(err)).finally(() => { if (state.resetPending === resetting) state.resetPending = null; });
    state.resetPending = resetting;
    updateReadout();
    return;
  }
  try {
    state.engine.reset();
    if (state.secondActive && state.secondEngine) state.secondEngine.reset();
  } catch (err) { showToast("Reset failed: " + shortError(err.message), "error"); return; }
  state.frame = 0; state.substeps = 0; state.stepMs = 0; state.renderMs = 0; state.frameMs = 0;
  state.renderer?.clearVolume();
  state.fieldsDirty = true; state.renderDirty = true; state.lastRenderAt = 0;
  updateReadout();
}
function paintViewTabs() {
  $$(".oe-view-tab").forEach((b) => {
    const on = Number(b.dataset.view) === state.view;
    b.classList.toggle("is-active", on);
    b.setAttribute("aria-selected", on ? "true" : "false");
  });
}
// The view tabs are quick channels: picking one clears a separate AOV pass.
function setView(view) {
  state.view = clamp(Number(view) || 0, 0, 3);
  const tabAov = ["beauty", "density", "temperature", "velocity"][state.view];
  if (state.web.aov !== tabAov) { state.web.aov = tabAov; syncWeb(); if (state.selected) renderDetails(); }
  paintViewTabs();
  state.renderDirty = true; state.lastRenderAt = 0;
}
// WebGL 1 has the four base views plus Pressure (12) and Six Point (13);
// the other seven extra AOV passes fall back to Render. The note names the
// exact seven passes that use the fallback (measured reason in
// docs/measurements/v0.75.0-item2a.md).
const GL1_FALLBACK_AOVS = ["emission", "motion-vector", "depth", "normal", "shadow", "scattering", "fuel"];
const GL1_FALLBACK_NAMES = GL1_FALLBACK_AOVS.map((a) => AOV_LABELS[a]).join(", ");
function aovNoteText(api, aov) {
  if (api === "webgl2") return "WebGL 2 pass, desktop names and values";
  const mode = AOV_MODES[aov] ?? 0;
  if (mode <= 3 || mode === 12 || mode === 13) return "WebGL 1 pass, desktop names and values from 8-bit field atlases (measured vs WebGL 2 fixed frame: Beauty max channel error 200/255 (78.4%), Pressure 16/255 (6.3%), Six Point 25/255 (9.8%))";
  return `WebGL 1 fallback: shows Render for ${AOV_LABELS[aov] || aov} (WebGL 1 draws Beauty, Density, Temperature, Velocity, Pressure and Six Point natively; the seven fallback AOVs are ${GL1_FALLBACK_NAMES}; they need WebGL 2)`;
}
// The AOV picker chooses the render pass; Density, Temperature and the beauty
// view stay in step with the view tabs.
function setAov(aov) {
  state.web.aov = AOVS.includes(aov) ? aov : "beauty";
  state.view = AOV_TABS[state.web.aov] ?? 0;
  paintViewTabs();
  syncWeb();
  state.renderDirty = true; state.lastRenderAt = 0;
  if (state.selected) renderDetails();
}
function cameraFromProject(project) {
  const r = project?.render || {};
  const yaw = Number.isFinite(Number(r.yaw)) ? Number(r.yaw) : 0.62;
  const pitch = Number.isFinite(Number(r.pitch)) ? clamp(Number(r.pitch), -1.2, 1.25) : 0.36;
  const zoom = Number.isFinite(Number(r.zoom)) && Number(r.zoom) > 0.2 ? clamp(Number(r.zoom), 0.35, 2.6) : 0.95;
  // Effective lens: a project may carry its own field of view, roll and lens
  // distance scale; the renderer and the gizmo projection both use them.
  const fov = Number.isFinite(Number(r.camera_fov ?? r.fov)) && Number(r.camera_fov ?? r.fov) > 0 ? Number(r.camera_fov ?? r.fov) : undefined;
  const roll = Number.isFinite(Number(r.camera_roll ?? r.roll)) ? Number(r.camera_roll ?? r.roll) : 0;
  const lensZoom = Number.isFinite(Number(r.lens_zoom)) && Number(r.lens_zoom) > 0 ? Number(r.lens_zoom) : 1;
  return fov === undefined ? { yaw, pitch, zoom, roll, lensZoom } : { yaw, pitch, zoom, fov, roll, lensZoom };
}
function resetCamera() {
  state.camera = cameraFromProject(state.project);
  state.renderDirty = true; state.lastRenderAt = 0;
}
// The camera one frame looks through: the orbit state plus the keyed FOV, the
// enabled Camera node lens distance scale and the roll. Both the volume
// renderer and the gizmo projection use this same object.
function effectiveFrameCamera(frame = state.frame || 0) {
  const keyedFov = state.engine?.timelineValue ? state.engine.timelineValue("camera.fov", frame) : NaN;
  return cameraLens(state.camera, cameraNode(), keyedFov);
}

// ---------- collider gizmo overlay (outline and drag handles) ----------
function gzSub(a, b) { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
function gzAdd(a, b) { return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; }
function gzMul(a, s) { return [a[0] * s, a[1] * s, a[2] * s]; }
function gzDot(a, b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
function gzCross(a, b) { return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; }
function gzNorm(a) { const l = Math.hypot(a[0], a[1], a[2]); return l > 1e-8 ? [a[0] / l, a[1] / l, a[2] / l] : [0, 0, 0]; }
function gzRotXYZ(v, deg) {
  const [rx, ry, rz] = deg.map((d) => (Number(d) || 0) * Math.PI / 180);
  let [x, y, z] = v;
  let c = Math.cos(rx), s = Math.sin(rx);
  [y, z] = [y * c - z * s, y * s + z * c];
  c = Math.cos(ry); s = Math.sin(ry);
  [x, z] = [x * c + z * s, -x * s + z * c];
  c = Math.cos(rz); s = Math.sin(rz);
  [x, y] = [x * c - y * s, x * s + y * c];
  return [x, y, z];
}
function gzCamera(cam, w, h) {
  return effectiveCamera(cam, w, h);
}
function gzProject(point, cam, w, h) {
  return projectPoint(point, cam, w, h);
}
function gzRayDir(cam, rect, clientX, clientY) {
  const nx = ((clientX - rect.left) / Math.max(1, rect.width)) * 2 - 1;
  const ny = 1 - ((clientY - rect.top) / Math.max(1, rect.height)) * 2;
  const aspect = Math.max(0.01, rect.width / Math.max(1, rect.height));
  return gzNorm(gzAdd(cam.fwd, gzAdd(gzMul(cam.right, nx * aspect / cam.f), gzMul(cam.up, ny / cam.f))));
}
function gzGroundPoint(cam, rect, clientX, clientY, height) {
  const dir = gzRayDir(cam, rect, clientX, clientY);
  if (Math.abs(dir[1]) < 1e-4) return null;
  const t = (height - cam.eye[1]) / dir[1];
  if (!(t > 0)) return null;
  return gzAdd(cam.eye, gzMul(dir, t));
}
function gzAxisParam(cam, rect, clientX, clientY, origin, axis) {
  const dir = gzRayDir(cam, rect, clientX, clientY);
  const w0 = gzSub(cam.eye, origin);
  const b = gzDot(dir, axis);
  const d = gzDot(dir, w0);
  const e = gzDot(axis, w0);
  const denom = 1 - b * b;
  if (Math.abs(denom) < 1e-5) return null;
  const t = (e - b * d) / denom;
  return Number.isFinite(t) ? t : null;
}
function colliderParamsOf(node) {
  return {
    kind: colliderKindOf(node),
    size: arr3(node.size, [0.4, 0.4, 0.4]),
    radius: num(node.radius, 0.2),
    position: arr3(node.position, [0, 0, 0]),
    rotation: arr3(node.rotation, [0, 0, 0]),
    axis: arr3(node.axis, [0, 1, 0]),
    normal: arr3(node.normal, [0, 1, 0]),
    colour: arr3(node.colour, [0.95, 0.47, 0.16]),
    preview: node.preview !== false,
  };
}
function colliderOutline(p) {
  const rot = (v) => gzRotXYZ(v, p.rotation);
  const place = (v) => gzAdd(p.position, rot(v));
  const lines = [];
  const ringXZ = (radius, height) => {
    let last = null;
    for (let i = 0; i <= 24; i++) {
      const a = i / 24 * Math.PI * 2;
      const pt = place([radius * Math.cos(a), height, radius * Math.sin(a)]);
      if (last) lines.push([last, pt]);
      last = pt;
    }
  };
  if (p.kind === "box" || p.kind === "mesh") {
    const h = p.size.map((v) => v * 0.5);
    const corner = (x, y, z) => place([x * h[0], y * h[1], z * h[2]]);
    for (const [a, b] of [
      [corner(-1, -1, -1), corner(1, -1, -1)], [corner(1, -1, -1), corner(1, -1, 1)], [corner(1, -1, 1), corner(-1, -1, 1)], [corner(-1, -1, 1), corner(-1, -1, -1)],
      [corner(-1, 1, -1), corner(1, 1, -1)], [corner(1, 1, -1), corner(1, 1, 1)], [corner(1, 1, 1), corner(-1, 1, 1)], [corner(-1, 1, 1), corner(-1, 1, -1)],
      [corner(-1, -1, -1), corner(-1, 1, -1)], [corner(1, -1, -1), corner(1, 1, -1)], [corner(1, -1, 1), corner(1, 1, 1)], [corner(-1, -1, 1), corner(-1, 1, 1)],
    ]) lines.push([a, b]);
  } else if (p.kind === "sphere") {
    ringXZ(p.radius, 0);
    let last = null;
    for (let i = 0; i <= 24; i++) {
      const a = i / 24 * Math.PI * 2;
      const pt = place([p.radius * Math.cos(a), p.radius * Math.sin(a), 0]);
      if (last) lines.push([last, pt]);
      last = pt;
    }
  } else if (p.kind === "plane") {
    const w = Math.max(0.05, p.size[0]) * 0.5, d = Math.max(0.05, p.size[2]) * 0.5;
    const corner = (x, z) => place([x * w, 0, z * d]);
    lines.push([corner(-1, -1), corner(1, -1)], [corner(1, -1), corner(1, 1)], [corner(1, 1), corner(-1, 1)], [corner(-1, 1), corner(-1, -1)]);
    const n = gzNorm(p.normal);
    lines.push([place([0, 0, 0]), gzAdd(place([0, 0, 0]), rot(gzMul(n, 0.12)))]);
  } else if (p.kind === "cylinder") {
    const half = Math.max(0.05, p.size[1]) * 0.5;
    const axis = gzNorm(p.axis);
    const helper = Math.abs(axis[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const u = gzNorm(gzCross(axis, helper));
    const v = gzCross(axis, u);
    for (const s of [-1, 1]) {
      let last = null;
      for (let i = 0; i <= 24; i++) {
        const a = i / 24 * Math.PI * 2;
        const local = gzAdd(gzAdd(gzMul(u, p.radius * Math.cos(a)), gzMul(v, p.radius * Math.sin(a))), gzMul(axis, s * half));
        const pt = place(local);
        if (last) lines.push([last, pt]);
        last = pt;
      }
    }
    for (let i = 0; i < 4; i++) {
      const a = i / 4 * Math.PI * 2;
      const local = gzAdd(gzMul(u, p.radius * Math.cos(a)), gzMul(v, p.radius * Math.sin(a)));
      lines.push([place(gzSub(local, gzMul(axis, half))), place(gzAdd(local, gzMul(axis, half)))]);
    }
  }
  return lines;
}
function colliderHandlePoints(p) {
  const c = p.position;
  const out = [{ axis: null, at: c }];
  if (p.kind === "box") {
    out.push({ axis: 0, at: gzAdd(c, [Math.abs(p.size[0]) * 0.5, 0, 0]) });
    out.push({ axis: 1, at: gzAdd(c, [0, Math.abs(p.size[1]) * 0.5, 0]) });
    out.push({ axis: 2, at: gzAdd(c, [0, 0, Math.abs(p.size[2]) * 0.5]) });
  } else if (p.kind === "sphere") {
    out.push({ axis: 0, at: gzAdd(c, [Math.abs(p.radius), 0, 0]) });
  } else if (p.kind === "cylinder") {
    out.push({ axis: 0, at: gzAdd(c, [Math.abs(p.radius), 0, 0]) });
    out.push({ axis: 1, at: gzAdd(c, [0, Math.abs(p.size[1]) * 0.5, 0]) });
  }
  return out;
}
function renderColliderGizmo() {
  const svg = typeof document !== "undefined" ? document.getElementById("gizmo") : null;
  const canvas = typeof document !== "undefined" ? document.getElementById("viewport") : null;
  const wrap = typeof document !== "undefined" ? document.getElementById("canvas-wrap") : null;
  if (!svg || !canvas || !wrap) return;
  const w = wrap.clientWidth, h = wrap.clientHeight;
  if (!w || !h) { state.gizmoLayout = null; return; }
  svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
  const cam = gzCamera(effectiveFrameCamera(), w, h);
  const nodes = (graph()?.nodes || []).filter((n) => n.type === "collider" || n.type === "cylinder_collider");
  const handles = [];
  let lines = "", dots = "";
  for (const node of nodes) {
    const p = colliderParamsOf(node);
    if (!p.preview) continue;
    const selected = state.selected?.kind === "node" && state.selected.id === node.id;
    const c = p.colour.map((v) => ((clamp(v, 0, 1) * 0.55 + 0.45)).toFixed(4));
    const stroke = `color(srgb ${c.join(" ")})`;
    const sw = selected ? 2.2 : 1.5;
    for (const [a, b] of colliderOutline(p)) {
      const pa = gzProject(a, cam, w, h), pb = gzProject(b, cam, w, h);
      if (!pa || !pb) continue;
      lines += `<line class="oe-gizmo-line${selected ? " is-selected" : ""}" x1="${pa.x.toFixed(1)}" y1="${pa.y.toFixed(1)}" x2="${pb.x.toFixed(1)}" y2="${pb.y.toFixed(1)}" style="stroke:${stroke};stroke-width:${sw}"/>`;
    }
    for (const hnd of colliderHandlePoints(p)) {
      const pt = gzProject(hnd.at, cam, w, h);
      if (!pt) continue;
      const x = +pt.x.toFixed(1), y = +pt.y.toFixed(1);
      if (hnd.axis === null) {
        dots += `<circle class="oe-gizmo-move" cx="${x}" cy="${y}" r="5.6" style="stroke:${stroke};stroke-width:${selected ? 2.2 : 1.6}"/><circle cx="${x}" cy="${y}" r="1.8" fill="${stroke}"/>`;
      } else {
        dots += `<circle class="oe-gizmo-handle" cx="${x}" cy="${y}" r="4.8" fill="${stroke}" style="stroke-width:${selected ? 1.8 : 1.2}"/>`;
      }
      handles.push({ nodeId: node.id, axis: hnd.axis, x, y });
    }
  }
  svg.innerHTML = lines + dots;
  state.gizmoLayout = { w, h, handles };
}
function gizmoHit(clientX, clientY) {
  const canvas = typeof document !== "undefined" ? document.getElementById("viewport") : null;
  const layout = state.gizmoLayout;
  if (!canvas || !layout || !layout.handles.length) return null;
  const r = canvas.getBoundingClientRect();
  const x = clientX - r.left, y = clientY - r.top;
  let best = null;
  for (const hnd of layout.handles) {
    const d = Math.hypot(x - hnd.x, y - hnd.y);
    const limit = hnd.axis === null ? 18 : 12;
    if (d > limit) continue;
    const score = d + (hnd.axis === null ? 6 : 0);
    if (!best || score < best.score) best = { ...hnd, score };
  }
  return best;
}
function startColliderDrag(hit, e) {
  const node = nodeById(hit.nodeId);
  const canvas = $("#viewport");
  if (!node || !canvas) return false;
  if (!(state.selected?.kind === "node" && state.selected.id === node.id)) {
    state.selected = { kind: "node", id: node.id };
    renderGraph(); renderDetails(); updateChrome();
  }
  const p = colliderParamsOf(node);
  const r = canvas.getBoundingClientRect();
  const rect = { left: r.left, top: r.top, width: canvas.clientWidth, height: canvas.clientHeight };
  const cam = gzCamera(effectiveFrameCamera(), canvas.clientWidth, canvas.clientHeight);
  const point = colliderHandlePoints(p).find((h) => h.axis === hit.axis);
  if (!point) return false;
  state.colliderDrag = {
    nodeId: node.id, axis: hit.axis, pointerId: e.pointerId, cam, rect, screen: { x: hit.x, y: hit.y },
    startX: e.clientX, startY: e.clientY, groundY: p.position[1],
    origin: point.at, worldAxis: hit.axis === 0 ? [1, 0, 0] : hit.axis === 1 ? [0, 1, 0] : [0, 0, 1],
    before: { position: [...p.position], size: [...p.size], radius: p.radius, kind: p.kind },
    moved: false,
  };
  e.preventDefault();
  try { canvas.setPointerCapture(e.pointerId); } catch (err) { /* older browsers */ }
  return true;
}
function moveColliderDrag(e) {
  const drag = state.colliderDrag;
  if (!drag || e.pointerId !== drag.pointerId) return false;
  const node = nodeById(drag.nodeId);
  if (!node) return false;
  if (drag.axis === null) {
    const a = gzGroundPoint(drag.cam, drag.rect, drag.startX, drag.startY, drag.groundY);
    const b = gzGroundPoint(drag.cam, drag.rect, e.clientX, e.clientY, drag.groundY);
    if (!a || !b) return true;
    const nx = +clamp(drag.before.position[0] + (b[0] - a[0]), -1.1, 1.1).toFixed(4);
    const nz = +clamp(drag.before.position[2] + (b[2] - a[2]), -1.1, 1.1).toFixed(4);
    const cur = arr3(node.position, [0, 0, 0]);
    if (cur[0] === nx && cur[2] === nz) return true;
    drag.moved = true;
    applyEdit(() => { node.position = [nx, drag.before.position[1], nz]; }, { coalesce: `gizmo:${drag.nodeId}:move` });
    return true;
  }
  const t0 = gzAxisParam(drag.cam, drag.rect, drag.startX, drag.startY, drag.origin, drag.worldAxis);
  const t1 = gzAxisParam(drag.cam, drag.rect, e.clientX, e.clientY, drag.origin, drag.worldAxis);
  if (t0 === null || t1 === null) return true;
  const delta = t1 - t0;
  const b = drag.before;
  let nextSize = null, nextRadius = null;
  if (b.kind === "box" && drag.axis >= 0 && drag.axis < 3) {
    nextSize = [...b.size];
    nextSize[drag.axis] = +clamp(b.size[drag.axis] + 2 * delta, 0.02, 4).toFixed(4);
  } else if (b.kind === "sphere" && drag.axis === 0) {
    nextRadius = +clamp(b.radius + delta, 0.01, 2).toFixed(4);
  } else if (b.kind === "cylinder" && drag.axis === 0) {
    nextRadius = +clamp(b.radius + delta, 0.01, 2).toFixed(4);
  } else if (b.kind === "cylinder" && drag.axis === 1) {
    nextSize = [...b.size];
    nextSize[1] = +clamp(b.size[1] + 2 * delta, 0.02, 4).toFixed(4);
  }
  if (!nextSize && nextRadius === null) return true;
  const curSize = arr3(node.size, [0.4, 0.4, 0.4]);
  if (nextSize && nextSize.every((v, i) => curSize[i] === v)) return true;
  if (nextRadius !== null && Number(node.radius) === nextRadius) return true;
  drag.moved = true;
  applyEdit(() => {
    if (nextSize) node.size = nextSize;
    if (nextRadius !== null) node.radius = nextRadius;
  }, { coalesce: `gizmo:${drag.nodeId}:${drag.axis}` });
  return true;
}
function endColliderDrag(e) {
  const drag = state.colliderDrag;
  if (!drag || (e && e.pointerId !== drag.pointerId)) return false;
  state.colliderDrag = null;
  if (drag.moved) renderDetails();
  renderColliderGizmo();
  return true;
}

function bindCanvas() {
  const canvas = $("#viewport");
  let drag = null;
  canvas.addEventListener("pointerdown", (e) => {
    if (e.button !== undefined && e.button !== 0) return;
    const ghit = gizmoHit(e.clientX, e.clientY);
    if (ghit && startColliderDrag(ghit, e)) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, yaw: state.camera.yaw, pitch: state.camera.pitch };
    try { canvas.setPointerCapture(e.pointerId); } catch (err) { /* older browsers */ }
  });
  canvas.addEventListener("pointermove", (e) => {
    if (state.colliderDrag) { moveColliderDrag(e); return; }
    if (!drag || e.pointerId !== drag.id) return;
    const dx = e.clientX - drag.x; const dy = e.clientY - drag.y;
    state.camera.yaw = drag.yaw - dx * 0.0075;
    state.camera.pitch = clamp(drag.pitch + dy * 0.0055, -1.2, 1.25);
    state.renderDirty = true; state.lastRenderAt = 0;
    renderColliderGizmo();
  });
  const end = (e) => { if (state.colliderDrag) endColliderDrag(e); if (drag && e.pointerId === drag.id) drag = null; };
  canvas.addEventListener("pointerup", end);
  canvas.addEventListener("pointercancel", end);
  canvas.addEventListener("wheel", (e) => {
    e.preventDefault();
    const factor = Math.exp(-e.deltaY * 0.0011);
    state.camera.zoom = clamp(state.camera.zoom * factor, 0.35, 2.6);
    state.renderDirty = true; state.lastRenderAt = 0;
    renderColliderGizmo();
  }, { passive: false });
  canvas.addEventListener("dblclick", () => resetCamera());
  $("#btn-zoom-in")?.addEventListener("click", () => { state.camera.zoom = clamp(state.camera.zoom * 1.18, 0.35, 2.6); state.renderDirty = true; state.lastRenderAt = 0; renderColliderGizmo(); });
  $("#btn-zoom-out")?.addEventListener("click", () => { state.camera.zoom = clamp(state.camera.zoom / 1.18, 0.35, 2.6); state.renderDirty = true; state.lastRenderAt = 0; renderColliderGizmo(); });
}

// ---------- toast, flash, modal ----------
function showToast(text, kind = "info") {
  const toast = $("#toast");
  if (!toast) return;
  toast.textContent = text;
  toast.className = "oe-toast spectrum-Toast" + (kind === "error" ? " is-error" : "");
  toast.hidden = false;
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => { toast.hidden = true; }, kind === "error" ? 4600 : 2800);
}
function setFlash(text, kind = "warn") {
  const el = $("#export-flash");
  if (!el) return;
  el.hidden = !text;
  el.textContent = text || "";
  el.className = "oe-flash spectrum-InLineAlert" + (kind === "error" ? " spectrum-InLineAlert--negative" : kind === "ok" ? " spectrum-InLineAlert--positive" : " spectrum-InLineAlert--notice");
}
function openModal(name) {
  $$(".oe-modal").forEach((m) => { m.hidden = m.id !== `modal-${name}`; });
  if (name === "status") renderStatus();
  if (name === "export") syncParticleExportDialog();
}
function closeModals() { $$(".oe-modal").forEach((m) => { m.hidden = true; }); }

// ---------- presets and projects ----------
// Showcase presets open on the highest grid that stays usable in a browser:
// 48³ on desktop (110,592 cells, 3.4x the cells of 32³), 32³ on a phone. A
// project that stores its own web.resolution keeps that value.
const SHOWCASE_PRESETS = [
  "campfire-night", "candle-flame", "candle-study", "dusk-smoke", "explosion-breakdown",
  "fireball", "jet-afterburner", "rolling-smoke", "__new__",
  "campfire_ring", "campfire", "candle", "bonfire", "explosion", "chimney", "plume",
];
function normalizeResolution(v) {
  const n = Number(v);
  if (Number.isInteger(n) && n >= 8 && n <= 256) return n;
  return window.innerWidth <= 760 ? 24 : 32;
}
function defaultResolution() { return window.innerWidth <= 760 ? 24 : 32; }
function showcaseResolution() { return window.innerWidth <= 760 ? 24 : 48; }
function defaultResolutionFor(presetId) {
  return presetId && SHOWCASE_PRESETS.includes(presetId) ? showcaseResolution() : defaultResolution();
}
function populatePresets() {
  const sel = $("#preset-select");
  let html = `<option value="__new__">New plume (built-in)</option>`;
  for (const p of state.presets) html += `<option value="${esc(p.id)}">${esc(p.title)}</option>`;
  sel.innerHTML = html;
}
async function adoptProject(project, { presetId = null, description = "", title = "" } = {}) {
  if (!project || typeof project !== "object" || !project.document) throw new Error("this is not an OpenEmber project (no document)");
  const res = normalizeResolution(project.web?.resolution ?? state.forcedRes ?? defaultResolutionFor(presetId));
  const quality = QUALITY_NAMES.includes(project.web?.quality) ? project.web.quality : "auto";
  pause();
  state.loading = true;
  state.engine.loadProject(JSON.stringify(project), res);
  syncSecondEngine(JSON.stringify(project), res, "load");
  state.project = project;
  state.importLoaded.clear();
  const rawGamma = project.web?.gamma;
  state.web = {
    version: 1, resolution: res, quality,
    tonemap: TONEMAPS.includes(project.web?.tonemap) ? project.web.tonemap : "aces",
    gamma: rawGamma !== null && Number.isFinite(Number(rawGamma)) ? clamp(Number(rawGamma), 1, 3) : null,
    aov: AOVS.includes(project.web?.aov) ? project.web.aov : "beauty",
    domainView: Number.isFinite(Number(project.web?.domainView)) ? clamp(Math.round(Number(project.web.domainView)), 0, 255) : 0,
    scene: project.web?.scene !== false,
    bloom: project.web?.bloom !== undefined ? project.web.bloom !== false : !state.renderer?.software,
    temporal: project.web?.temporal !== undefined ? project.web.temporal !== false : !state.renderer?.software,
    selfShadow: project.web?.selfShadow !== undefined ? project.web.selfShadow !== false : true,
    selfShadowSteps: Number.isFinite(Number(project.web?.selfShadowSteps)) ? clamp(Math.round(Number(project.web.selfShadowSteps)), 0, 16) : 4,
    selfShadowHalf: project.web?.selfShadowHalf === true,
    motionShutter: Number.isFinite(Number(project.web?.motionShutter)) ? clamp(Number(project.web.motionShutter), 0, 4) : 0,
    volumeLightsOff: project.web?.volumeLightsOff && typeof project.web.volumeLightsOff === "object" ? { ...project.web.volumeLightsOff } : {},
    vdbUnitScale: Number.isFinite(Number(project.web?.vdbUnitScale)) && Number(project.web.vdbUnitScale) > 0 ? Number(project.web.vdbUnitScale) : 1,
    vdbUpAxis: String(project.web?.vdbUpAxis || "y").toLowerCase() === "z" ? "z" : "y",
  };
  const vdbScaleInput = $("#export-vdb-unit-scale");
  if (vdbScaleInput) vdbScaleInput.value = String(state.web.vdbUnitScale);
  const vdbAxisInput = $("#export-vdb-up-axis");
  if (vdbAxisInput) vdbAxisInput.value = state.web.vdbUpAxis;
  syncWeb();
  syncSkyHdr();
  state.view = AOV_TABS[state.web.aov] ?? 0;
  paintViewTabs();
  try { state.engine.setDomainView(state.web.domainView); } catch (err) { state.web.domainView = 0; }
  if (state.secondEngine) {
    const count = typeof state.secondEngine.domainCount === "function" ? state.secondEngine.domainCount() : 0;
    const view = Number(state.web.domainView) || 0;
    const valid = view === 0 || view === 255 || (view >= 1 && view <= count);
    try { state.secondEngine.setDomainView(valid ? view : 0); } catch (err) {}
  }
  state.camera = cameraFromProject(project);
  state.presetId = presetId;
  state.selected = { kind: "node", id: simNode()?.id };
  state.undo = []; state.redo = []; state.lastEdit = null;
  state.frame = 0; state.substeps = 0; state.stepMs = 0; state.renderMs = 0; state.frameMs = 0; state.fps = 0;
  state.fieldsDirty = true; state.renderDirty = true; state.lastRenderAt = 0;
  state.tlScope = "volume"; state.tlSelected = null; state.tlOptionSig = "";
  state.sceneTitle = title || project.document.name || "project";
  const docDesc = project.document.description ? String(project.document.description) : "";
  state.sceneNote = description || docDesc || "";
  state.renderer?.clearVolume();
  if (state.solver.enabled) {
    // Load the same project into the solver worker and wait for its frame 0
    // (empty fields + zero stats) before the scene is reported as loaded.
    try {
      state.solver.stats = zeroStats();
      state.solver.payload = null;
      await solverPost("load", { json: JSON.stringify(project), res });
      state.frame = 0; state.substeps = 0; state.forceCalls = 0;
      if (state.web.domainView) await solverPost("view", { view: state.web.domainView });
    } catch (err) {
      workerFailed(err);
    }
  }
  const sel = $("#preset-select");
  if (presetId) {
    if (!Array.from(sel.options).some((o) => o.value === presetId)) {
      const opt = document.createElement("option"); opt.value = presetId; opt.textContent = state.sceneTitle; sel.appendChild(opt);
    }
    sel.value = presetId;
  } else {
    let opt = sel.querySelector('option[value="__file__"]');
    if (!opt) { opt = document.createElement("option"); opt.value = "__file__"; sel.appendChild(opt); }
    opt.textContent = `${state.sceneTitle} (opened)`;
    sel.value = "__file__";
  }
  resizeCanvas();
  fitGraph();
  buildTimelineParams("volume");
  renderGraph();
  renderDetails();
  updateChrome();
  updateTimelineUi(true);
  state.loading = false;
  if (state.autoplay) setPlaying(true);
}
async function loadPreset(id) {
  try {
    pause();
    if (id === "__new__") {
      const json = state.engine.newProject("untitled");
      const project = JSON.parse(json);
      await adoptProject(project, { presetId: "__new__", title: "New plume", description: "Built-in plume template from the desktop app: one emitter, one simulation and one render node." });
    } else {
      const meta = state.presets.find((p) => p.id === id);
      if (!meta) throw new Error("unknown scene");
      const res = await fetch(meta.file, { cache: "no-cache" });
      if (!res.ok) throw new Error(`could not load ${meta.file} (${res.status})`);
      const project = await res.json();
      await adoptProject(project, { presetId: id, title: meta.title, description: meta.description });
    }
    showToast(`Loaded ${state.sceneTitle}.`);
  } catch (err) {
    state.loading = false;
    showToast("Could not load the scene: " + shortError(err.message), "error");
    const sel = $("#preset-select");
    if (state.presetId) sel.value = state.presetId;
  }
}
async function openProjectFromFile(file) {
  try {
    pause();
    const text = await file.text();
    let raw = null;
    try { raw = JSON.parse(text); } catch (err) { raw = null; }
    const canonical = state.engine.normalizeProject(text);
    const project = JSON.parse(canonical);
    if (raw && raw.web && typeof raw.web === "object") project.web = raw.web;
    // Normalization has no rows for the optional lens settings; carry them
    // from the opened file so the camera and a later save keep them.
    if (raw && raw.render && typeof raw.render === "object") {
      project.render = project.render || {};
      for (const key of ["camera_fov", "fov", "camera_roll", "roll", "lens_zoom"]) {
        if (raw.render[key] !== undefined) project.render[key] = raw.render[key];
      }
    }
    await adoptProject(project, { presetId: null, title: project.document.name || file.name, description: project.document.description || "" });
    showToast(`Opened ${file.name}.`);
  } catch (err) {
    state.loading = false;
    showToast("Could not open the project: " + shortError(err.message), "error");
  }
}

// ---------- exports ----------
function downloadBlob(blob, name) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url; a.download = name; a.style.display = "none";
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 30000);
}
function canvasToBlob(canvasEl, type) {
  return new Promise((resolve, reject) => {
    canvasEl.toBlob((blob) => blob ? resolve(blob) : reject(new Error("the browser could not encode the image")), type);
  });
}
async function renderStill(width, height, steps = 120, view = aovView()) {
  await state.renderer.resize(width, height);
  const payload = await fieldPayload();
  state.fieldsDirty = false;
  if (payload) await state.renderer.upload(payload);
  await state.renderer.resetHistory?.();
  await state.renderer.render({ camera: effectiveFrameCamera(), look: lookFromRender(), view, steps, shadowSteps: 4, time: 0, toneMap: toneMapIndex() });
  return $("#viewport");
}
function exportPassSuffix() {
  return state.web.aov && state.web.aov !== "beauty" ? `-${state.web.aov}` : "";
}
async function exportPngFrame(width, height) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  pause();
  state.busy = true;
  try {
    const canvasEl = await renderStill(width, height, 120);
    const blob = await canvasToBlob(canvasEl, "image/png");
    downloadBlob(blob, `${docName()}${exportPassSuffix()}-frame-${String(state.frame).padStart(4, "0")}-${width}x${height}.png`);
    return blob;
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
  }
}
async function exportPngSequenceZip(width, height, count) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  pause();
  state.busy = true;
  const files = [];
  const frames = [];
  const startFrame = state.frame;
  try {
    for (let i = 0; i < count; i++) {
      const canvasEl = await renderStill(width, height, i === 0 ? 120 : 96);
      const blob = await canvasToBlob(canvasEl, "image/png");
      const data = new Uint8Array(await blob.arrayBuffer());
      const name = `frame-${String(state.frame).padStart(4, "0")}.png`;
      files.push({ name, data });
      frames.push({ name, frame: state.frame, bytes: data.length });
      if (i < count - 1) await stepSim(1);
    }
    const manifest = {
      generator: "OpenEmber Web", version: state.build.version || "", appVersion: state.build.version || "",
      aov: state.web.aov, tonemap: state.web.tonemap, width, height, startFrame, endFrame: state.frame, frames,
    };
    files.push({ name: "manifest.json", data: JSON.stringify(manifest, null, 2) });
    const zip = makeZip(files);
    const blob = new Blob([zip], { type: "application/zip" });
    downloadBlob(blob, `${docName()}${exportPassSuffix()}-sequence-f${String(startFrame).padStart(4, "0")}-to-f${String(state.frame).padStart(4, "0")}-${width}x${height}.zip`);
    return { blob, manifest, frameCount: count };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
async function exportExrFrame(width, height, bitDepth = 32) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  pause();
  state.busy = true;
  try {
    const canvasEl = await renderStill(width, height, 120);
    // Draw through a 2D scratch canvas so this works for both the worker's 2D
    // visible canvas and the main-thread WebGL canvas.
    const tmp = document.createElement("canvas");
    tmp.width = width; tmp.height = height;
    const ctx = tmp.getContext("2d", { willReadFrequently: true });
    ctx.drawImage(canvasEl, 0, 0, width, height);
    const px = ctx.getImageData(0, 0, width, height).data;
    const rgba = new Float32Array(width * height * 4);
    for (let i = 0, n = width * height; i < n; i++) {
      const o = i * 4;
      rgba[o] = srgbChannelToLinear(px[o] / 255);
      rgba[o + 1] = srgbChannelToLinear(px[o + 1] / 255);
      rgba[o + 2] = srgbChannelToLinear(px[o + 2] / 255);
      rgba[o + 3] = 1;
    }
    const depth = Number(bitDepth) === 16 ? 16 : 32;
    const bytes = encodeExrRgba(width, height, rgba, { bitDepth: depth });
    const blob = new Blob([bytes], { type: "image/x-exr" });
    downloadBlob(blob, `${docName()}${exportPassSuffix()}-frame-${String(state.frame).padStart(4, "0")}-${width}x${height}.exr`);
    return { blob, bytes, bitDepth: depth };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
  }
}
// Multi-layer EXR: every web-drawable AOV pass as its own <pass>.A/B/G/R
// layer in one scanline file, like desktop Format::ExrLayers.
function viewForPass(pass, fallbackView) {
  if (pass === "beauty") return 0;
  const mode = AOV_MODES[pass];
  return mode == null ? fallbackView : mode;
}
async function captureExrLayers(width, height, passes = AOVS) {
  const savedView = state.view;
  const names = Array.isArray(passes) && passes.length ? passes.filter((p) => AOVS.includes(p)) : AOVS.slice();
  const layers = [];
  for (const pass of names) {
    // Pass the pass view explicitly so a view-tab or AOV click during the
    // worker round trips cannot change the pixels stored under this name.
    const canvasEl = await renderStill(width, height, 120, viewForPass(pass, savedView));
    const tmp = document.createElement("canvas");
    tmp.width = width; tmp.height = height;
    const ctx = tmp.getContext("2d", { willReadFrequently: true });
    ctx.drawImage(canvasEl, 0, 0, width, height);
    const px = ctx.getImageData(0, 0, width, height).data;
    const rgba = new Float32Array(width * height * 4);
    for (let i = 0, n = width * height; i < n; i++) {
      const o = i * 4;
      rgba[o] = srgbChannelToLinear(px[o] / 255);
      rgba[o + 1] = srgbChannelToLinear(px[o + 1] / 255);
      rgba[o + 2] = srgbChannelToLinear(px[o + 2] / 255);
      rgba[o + 3] = 1;
    }
    layers.push({ name: pass, rgba });
  }
  const bytes = encodeExrLayers(width, height, layers);
  return { bytes, layers: layers.map((layer) => layer.name), bitDepth: 32 };
}
async function exportExrLayersFrame(width, height, passes = AOVS) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  state.busy = true;
  const startFrame = state.frame;
  try {
    const out = await captureExrLayers(width, height, passes);
    const blob = new Blob([out.bytes], { type: "image/x-exr" });
    downloadBlob(blob, `${docName()}-all-passes-frame-${String(startFrame).padStart(4, "0")}-${width}x${height}.exr`);
    return { blob, ...out };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
// Animated GIF: the same 256-colour median-cut palette, no dithering, infinite
// loop and frame delay as desktop Format::Gif. Frames step the simulation.
async function captureGif(width, height, count, fps = 12) {
  const frames = [];
  const startFrame = state.frame;
  let endFrame = startFrame;
  for (let i = 0; i < count; i++) {
    const frameNumber = startFrame + i;
    const canvasEl = await renderStill(width, height, i === 0 ? 120 : 96);
    const tmp = document.createElement("canvas");
    tmp.width = width; tmp.height = height;
    const ctx = tmp.getContext("2d", { willReadFrequently: true });
    ctx.drawImage(canvasEl, 0, 0, width, height);
    const px = ctx.getImageData(0, 0, width, height).data;
    frames.push(new Uint8Array(px));
    endFrame = frameNumber;
    if (i < count - 1) {
      const next = await stepExportFrame();
      if (next !== frameNumber + 1) {
        throw new Error(`the solver stopped at frame ${next} (wanted ${frameNumber + 1})`);
      }
    }
  }
  const bytes = encodeGif(width, height, frames, fps);
  return { bytes, frames: frames.length, fps: Math.max(1, Math.round(Number(fps) || 12)), startFrame, endFrame };
}
async function exportGif(width, height, count, fps = 12) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  state.busy = true;
  try {
    const out = await captureGif(width, height, count, fps);
    const blob = new Blob([out.bytes], { type: "image/gif" });
    downloadBlob(blob, `${docName()}${exportPassSuffix()}-f${String(out.startFrame).padStart(4, "0")}-to-f${String(out.endFrame).padStart(4, "0")}-${width}x${height}.gif`);
    return { blob, ...out };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
function folderSafeName(raw, fallback) {
  const name = String(raw || "").trim().replace(/[^A-Za-z0-9._-]+/g, "-").replace(/^[.-]+/, "");
  return name || fallback;
}
async function readFolderManifest(dir, name) {
  try {
    const handle = await dir.getFileHandle(rangeManifestPath(name));
    const file = await handle.getFile();
    if (file.size > 0) return JSON.parse(await file.text());
  } catch (err) { /* missing or unreadable manifest: write fresh */ }
  return null;
}
async function readFolderDiskFiles(dir, expected) {
  const diskFiles = new Map();
  for (const want of expected) {
    try {
      const handle = await dir.getFileHandle(want.path);
      const file = await handle.getFile();
      diskFiles.set(want.path, new Uint8Array(await file.arrayBuffer()));
    } catch (err) { /* missing: written below */ }
  }
  return diskFiles;
}
async function writeFolderFile(dir, path, bytes) {
  const handle = await dir.getFileHandle(path, { create: true });
  const writable = await handle.createWritable();
  await writable.write(bytes);
  await writable.close();
}
// Animated GIF written into a chosen folder with the shared range manifest.
// The GIF is one joined file; a matching manifest and checksum resume it
// without re-rendering. No second GIF encoder is used.
async function exportGifFolder(request = {}) {
  if (!sequenceFolderSupported()) {
    throw new Error("this browser has no folder picker; use Download GIF or a browser with the File System Access API");
  }
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  const dom = (id) => $(id)?.value;
  const [w0, h0] = String(request.size ?? dom("#export-gif-size") ?? "640x360").split("x").map(Number);
  const width = Number(request.width ?? w0);
  const height = Number(request.height ?? h0);
  const count = Math.max(1, Number(request.count ?? dom("#export-gif-frames") ?? 6) || 6);
  const fps = Math.max(1, Math.round(Number(request.fps ?? dom("#export-gif-fps") ?? 12) || 12));
  const start = Math.max(0, Math.trunc(Number(request.start ?? state.frame) || 0));
  const name = folderSafeName(request.name ?? `${docName()}${exportPassSuffix()}-f${String(start).padStart(4, "0")}`, "frames-gif");
  const spec = {
    kind: "gif", format: "gif", name, joined: true, file: `${name}.gif`,
    start, end: start + count - 1, step: 1, width, height, fps,
    source_identity: String(request.source_identity ?? sequenceIdentity()),
  };
  const dir = request.dir || await window.showDirectoryPicker({ mode: "readwrite" });
  const expected = rangeExpectedFiles(spec);
  const resume = request.resume !== false;
  const previous = resume ? await readFolderManifest(dir, name) : null;
  const diskFiles = resume && previous ? await readFolderDiskFiles(dir, expected) : new Map();
  const plan = rangeResumePlan(previous, spec, diskFiles);
  const kept = plan.reusable.get(spec.file);
  const sameSource = () => {
    if (sequenceIdentity() !== spec.source_identity) throw new Error("the scene changed during GIF export; start the export again");
  };
  if (kept) {
    sameSource();
    const entries = [kept];
    const manifest = rangeManifest(spec, entries, 1);
    const manifestText = JSON.stringify(manifest, null, 2);
    await writeFolderFile(dir, rangeManifestPath(name), new TextEncoder().encode(manifestText));
    return { spec, entries, manifest, manifestText, names: [spec.file, rangeManifestPath(name)], frameCount: 1, resumed: 1, frames: kept.frames || count, bytes: kept.bytes };
  }
  state.busy = true;
  try {
    const out = await captureGif(width, height, count, fps);
    sameSource();
    const entry = { path: spec.file, frame: null, bytes: out.bytes.length, checksum: fnv1a64Hex(out.bytes), frames: out.frames, fps: out.fps };
    await writeFolderFile(dir, spec.file, out.bytes);
    const entries = [entry];
    const manifest = rangeManifest(spec, entries, 0);
    const manifestText = JSON.stringify(manifest, null, 2);
    await writeFolderFile(dir, rangeManifestPath(name), new TextEncoder().encode(manifestText));
    return { spec, entries, manifest, manifestText, names: [spec.file, rangeManifestPath(name)], frameCount: 1, resumed: 0, frames: out.frames, bytes: out.bytes.length };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
// Multi-layer EXR frames written into a chosen folder, one EXR with every
// selected AOV per frame, with the shared range manifest and checksum resume.
// Each frame uses the same captureExrLayers path as the single-frame action.
async function exportExrLayersFolder(request = {}) {
  if (!sequenceFolderSupported()) {
    throw new Error("this browser has no folder picker; use Download layer EXR or a browser with the File System Access API");
  }
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  const dom = (id) => $(id)?.value;
  const [w0, h0] = String(request.size ?? dom("#export-exr-layers-size") ?? "640x360").split("x").map(Number);
  const width = Number(request.width ?? w0);
  const height = Number(request.height ?? h0);
  const count = Math.max(1, Number(request.count ?? dom("#export-exr-layers-frames") ?? 3) || 3);
  const start = Math.max(0, Math.trunc(Number(request.start ?? state.frame) || 0));
  const name = folderSafeName(request.name ?? `${docName()}-all-passes-layers`, "layers");
  const spec = {
    kind: "exr-layers", format: "exr", name, joined: false, file: "",
    start, end: start + count - 1, step: 1, width, height, fps: 0,
    source_identity: String(request.source_identity ?? sequenceIdentity()),
  };
  const dir = request.dir || await window.showDirectoryPicker({ mode: "readwrite" });
  const expected = rangeExpectedFiles(spec);
  const resume = request.resume !== false;
  const previous = resume ? await readFolderManifest(dir, name) : null;
  const diskFiles = resume && previous ? await readFolderDiskFiles(dir, expected) : new Map();
  const plan = rangeResumePlan(previous, spec, diskFiles);
  const sameSource = () => {
    if (sequenceIdentity() !== spec.source_identity) throw new Error("the scene changed during layer EXR export; start the export again");
  };
  const entries = [];
  const encoded = [];
  const anyMissing = expected.some((want) => !plan.reusable.has(want.path));
  state.busy = true;
  try {
    for (let i = 0; i < expected.length; i++) {
      const want = expected[i];
      const kept = plan.reusable.get(want.path);
      if (kept) {
        entries.push(kept);
      } else {
        sameSource();
        if (state.frame !== want.frame) throw new Error(`the solver is at frame ${state.frame}; wanted ${want.frame}`);
        const out = await captureExrLayers(width, height);
        const entry = { path: want.path, frame: want.frame, bytes: out.bytes.length, checksum: fnv1a64Hex(out.bytes), layers: out.layers.length };
        await writeFolderFile(dir, want.path, out.bytes);
        entries.push(entry);
        encoded.push(want.path);
      }
      if (anyMissing && i < expected.length - 1) {
        const next = await stepExportFrame();
        if (next !== want.frame + 1) throw new Error(`the solver stopped at frame ${next} (wanted ${want.frame + 1})`);
      }
    }
    sameSource();
    const resumed = entries.length - encoded.length;
    const manifest = rangeManifest(spec, entries, resumed);
    const manifestText = JSON.stringify(manifest, null, 2);
    await writeFolderFile(dir, rangeManifestPath(name), new TextEncoder().encode(manifestText));
    return { spec, entries, manifest, manifestText, names: [...entries.map((entry) => entry.path), rangeManifestPath(name)], frameCount: entries.length, resumed, encoded };
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
// ---------- frame sequence export (PNG / half-float EXR, shared exporter) ----------
const SEQUENCE_PATTERN = "{name}_{frame:04}.{ext}";
function sequenceFolderSupported() { return typeof window.showDirectoryPicker === "function"; }
function setSequenceBusy(busy) {
  const folder = $("#btn-export-seq-folder");
  const zip = $("#btn-export-seq-zip");
  const cancel = $("#btn-export-seq-cancel");
  if (folder) folder.disabled = busy || !sequenceFolderSupported();
  if (zip) zip.disabled = busy;
  if (cancel) cancel.disabled = !busy;
}
function fnv1a64(bytes) {
  let hash = 0xcbf29ce484222325n;
  for (let i = 0; i < bytes.length; i++) {
    hash ^= BigInt(bytes[i]);
    hash = BigInt.asUintN(64, hash * 0x100000001b3n);
  }
  return hash.toString(16).padStart(16, "0");
}
function sequenceEncoding() {
  const value = $("#export-seq-format")?.value || "png";
  if (value === "exr16") return { format: 1, bitDepth: 16, ext: "exr", label: "EXR half-float" };
  if (value === "exr32") return { format: 1, bitDepth: 32, ext: "exr", label: "EXR float" };
  return { format: 0, bitDepth: 32, ext: "png", label: "PNG" };
}
function setSequenceProgress(text) {
  const el = $("#export-seq-progress");
  if (el) el.textContent = text;
  const status = $("#export-seq-status");
  if (status) status.textContent = text;
}
function sequenceBaseName() {
  return `${docName()}${exportPassSuffix()}`;
}
function sequenceFrameBytes(canvasEl, width, height, enc) {
  const tmp = document.createElement("canvas");
  tmp.width = width; tmp.height = height;
  const ctx = tmp.getContext("2d", { willReadFrequently: true });
  ctx.drawImage(canvasEl, 0, 0, width, height);
  const px = ctx.getImageData(0, 0, width, height).data;
  if (enc.format === 0) {
    return state.engine.exportSequenceFrame(width, height, 0, 32, new Uint8Array(px.buffer, px.byteOffset, px.byteLength));
  }
  const rgba = new Float32Array(width * height * 4);
  for (let i = 0, n = width * height; i < n; i++) {
    const o = i * 4;
    rgba[o] = srgbChannelToLinear(px[o] / 255);
    rgba[o + 1] = srgbChannelToLinear(px[o + 1] / 255);
    rgba[o + 2] = srgbChannelToLinear(px[o + 2] / 255);
    rgba[o + 3] = 1;
  }
  return state.engine.exportSequenceFrame(width, height, 1, enc.bitDepth, new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength));
}
async function settlePlayback() {
  pause();
  // An already-sent worker step can still resolve; let it settle before the
  // start frame is captured so filenames and pixels agree.
  const pending = () => state.solver.stepPending || state.solver.busy || state.solver.wrapPending;
  for (let i = 0; i < 600 && pending(); i++) {
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  if (pending()) throw new Error("the solver is still busy; try the export again");
}
function sequenceIdentity() {
  const project = { ...state.project, history: undefined };
  const payload = JSON.stringify({
    project, camera: state.camera,
    web: {
      aov: state.web.aov, resolution: state.web.resolution, quality: state.web.quality,
      tonemap: state.web.tonemap, gamma: state.web.gamma, scene: state.web.scene !== false,
      bloom: state.web.bloom !== false, temporal: state.web.temporal !== false,
    },
    hdr: state.hdrSlot.path || "", hdrBands: state.hdrSlot.bands || null,
  });
  return fnv1a64(new TextEncoder().encode(payload));
}
async function stepExportFrame() {
  // Like stepSim, but a solver failure or a frame that does not advance stops
  // the export instead of repeating the same frame under a new name.
  if (state.solver.enabled) {
    const r = await solverPost("step", { n: 1, fields: true });
    if (!r) throw new Error("the solver step failed");
    state.lastRenderAt = 0;
    updateReadout();
    return state.frame;
  }
  pause();
  state.engine.step(1);
  if (state.secondActive && state.secondEngine) state.secondEngine.step(1);
  state.frame = state.engine.frame();
  state.substeps = state.engine.lastSubsteps();
  state.fieldsDirty = true;
  return state.frame;
}
function sequenceManifest(spec) {
  return state.engine.exportSequenceManifest({
    name: sequenceBaseName(), pattern: SEQUENCE_PATTERN, pass: state.web.aov || "beauty",
    fps: Math.max(1, Math.round(num(simNode()?.frame_rate, 60) || 60)),
    identity: spec.identity || sequenceIdentity(),
    start: spec.start, end: spec.end, step: spec.step, width: spec.width, height: spec.height,
    format: spec.enc.format, bit_depth: spec.enc.bitDepth, cancelled: Boolean(spec.cancelled), resumed: spec.resumed || 0,
    files: spec.entries,
  });
}
async function exportSequenceZip(width, height, count, enc) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  if (!state.engine.exportSequenceFrame) throw new Error("the exporter bridge is not loaded");
  state.sequenceCancel = false;
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  state.busy = true;
  const startFrame = state.frame;
  const identity = sequenceIdentity();
  const files = [];
  const entries = [];
  let cancelled = false;
  try {
    for (let i = 0; i < count; i++) {
      if (state.sequenceCancel) { cancelled = true; break; }
      const frameNumber = startFrame + i;
      const canvasEl = await renderStill(width, height, i === 0 ? 120 : 96);
      const bytes = sequenceFrameBytes(canvasEl, width, height, enc);
      const name = state.engine.exportFrameName(SEQUENCE_PATTERN, sequenceBaseName(), frameNumber, enc.ext);
      files.push({ name, data: bytes });
      entries.push({ path: name, frame: frameNumber, bytes: bytes.length, checksum: fnv1a64(bytes) });
      setSequenceProgress(`frame ${entries.length} of ${count} (${name})`);
      if (i < count - 1 && !state.sequenceCancel) {
        const next = await stepExportFrame();
        if (next !== frameNumber + 1) {
          throw new Error(`the solver stopped at frame ${next} (wanted ${frameNumber + 1})`);
        }
      }
    }
    const endFrame = entries.length ? entries[entries.length - 1].frame : startFrame;
    const manifestText = sequenceManifest({ start: startFrame, end: endFrame, step: 1, width, height, enc, cancelled, resumed: 0, entries, identity });
    files.push({ name: "manifest.json", data: new TextEncoder().encode(manifestText) });
    const zip = makeZip(files);
    const blob = new Blob([zip], { type: "application/zip" });
    downloadBlob(blob, `${sequenceBaseName()}-${enc.label.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-f${String(startFrame).padStart(4, "0")}-to-f${String(endFrame).padStart(4, "0")}-${width}x${height}.zip`);
    return { blob, manifest: JSON.parse(manifestText), frameCount: entries.length, cancelled };
  } finally {
    state.busy = false;
    state.sequenceCancel = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
async function exportSequenceFolder(width, height, count, enc) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  if (!state.engine.exportSequenceFrame) throw new Error("the exporter bridge is not loaded");
  if (!sequenceFolderSupported()) {
    throw new Error("this browser has no folder picker; use Download ZIP or a browser with the File System Access API");
  }
  state.sequenceCancel = false;
  const dir = await window.showDirectoryPicker({ mode: "readwrite" });
  if (state.busy) throw new Error("another export is running");
  await settlePlayback();
  if (state.busy) throw new Error("another export is running");
  state.busy = true;
  const startFrame = state.frame;
  const identity = sequenceIdentity();
  const entries = [];
  let resumed = 0;
  let cancelled = false;
  const ext = enc.ext;
  try {
    const expectedFormat = enc.format === 0 ? "png" : "exr";
    const expectedDepth = enc.format === 1 ? enc.bitDepth : 0;
    let previous = null;
    try {
      const handle = await dir.getFileHandle("manifest.json");
      const file = await handle.getFile();
      if (file.size > 0) previous = JSON.parse(await file.text());
    } catch (err) { previous = null; }
    const compatible = Boolean(previous) && previous.name === sequenceBaseName() && previous.pattern === SEQUENCE_PATTERN
      && previous.width === width && previous.height === height && previous.start === startFrame
      && previous.end === startFrame + count - 1 && previous.step === 1
      && previous.format === expectedFormat && previous.bit_depth === expectedDepth
      && typeof previous.source_identity === "string" && previous.source_identity.length > 0
      && previous.source_identity === identity;
    const byPath = new Map();
    if (compatible && Array.isArray(previous.files)) {
      for (const item of previous.files) if (item && typeof item.path === "string") byPath.set(item.path, item);
    }
    // Resume: keep a leading run of frames whose bytes still match the
    // previous manifest's size and checksum.
    for (let i = 0; i < count; i++) {
      if (state.sequenceCancel) { cancelled = true; break; }
      const frame = startFrame + i;
      const name = state.engine.exportFrameName(SEQUENCE_PATTERN, sequenceBaseName(), frame, ext);
      const recorded = compatible ? byPath.get(name) : null;
      if (!recorded || recorded.frame !== frame) break;
      try {
        const handle = await dir.getFileHandle(name);
        const file = await handle.getFile();
        const bytes = new Uint8Array(await file.arrayBuffer());
        if (bytes.length === Number(recorded.bytes) && fnv1a64(bytes) === recorded.checksum) {
          entries.push({ path: name, frame, bytes: bytes.length, checksum: recorded.checksum });
          resumed++;
          continue;
        }
      } catch (err) { /* missing or unreadable: render fresh */ }
      break;
    }
    if (!cancelled) {
      const target = startFrame + resumed;
      while (state.frame < target && !state.sequenceCancel) {
        const before = state.frame;
        const after = await stepExportFrame();
        if (!(after > before)) throw new Error(`the solver stopped at frame ${after} (wanted ${before + 1})`);
      }
      if (state.sequenceCancel) cancelled = true;
    }
    setSequenceProgress(resumed ? `resuming after frame ${startFrame + resumed - 1} (${resumed} kept)` : "starting");
    if (!cancelled) {
      for (let i = resumed; i < count; i++) {
        if (state.sequenceCancel) { cancelled = true; break; }
        const frameNumber = startFrame + i;
        const canvasEl = await renderStill(width, height, i === 0 ? 120 : 96);
        const bytes = sequenceFrameBytes(canvasEl, width, height, enc);
        const name = state.engine.exportFrameName(SEQUENCE_PATTERN, sequenceBaseName(), frameNumber, ext);
        const handle = await dir.getFileHandle(name, { create: true });
        const writable = await handle.createWritable();
        await writable.write(bytes);
        await writable.close();
        entries.push({ path: name, frame: frameNumber, bytes: bytes.length, checksum: fnv1a64(bytes) });
        setSequenceProgress(`frame ${entries.length} of ${count} (${name})`);
        if (i < count - 1 && !state.sequenceCancel) {
          const next = await stepExportFrame();
          if (next !== frameNumber + 1) {
            throw new Error(`the solver stopped at frame ${next} (wanted ${frameNumber + 1})`);
          }
        }
      }
    }
    const endFrame = startFrame + count - 1;
    const manifestText = sequenceManifest({ start: startFrame, end: endFrame, step: 1, width, height, enc, cancelled, resumed, entries, identity });
    const manifestHandle = await dir.getFileHandle("manifest.json", { create: true });
    const manifestWritable = await manifestHandle.createWritable();
    await manifestWritable.write(manifestText);
    await manifestWritable.close();
    return { manifest: JSON.parse(manifestText), frameCount: entries.length, resumed, cancelled };
  } finally {
    state.busy = false;
    state.sequenceCancel = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
function vdbTransformFrom(options = {}) {
  const scaleInput = $("#export-vdb-unit-scale");
  const axisInput = $("#export-vdb-up-axis");
  const rawScale = options.unitScale ?? scaleInput?.value ?? state.web.vdbUnitScale ?? 1;
  const unitScale = Number(rawScale);
  if (!Number.isFinite(unitScale) || unitScale <= 0) {
    throw new Error("VDB unit scale must be a positive number of metres per VDB unit");
  }
  const rawAxis = String(options.upAxis ?? axisInput?.value ?? state.web.vdbUpAxis ?? "y").trim().toLowerCase();
  const upAxis = (rawAxis === "z" || rawAxis === "z-up" || rawAxis === "zup") ? "z"
    : (rawAxis === "y" || rawAxis === "y-up" || rawAxis === "yup") ? "y" : "";
  if (!upAxis) throw new Error("VDB up axis must be y or z");
  return { unitScale, upAxis };
}
function syncVdbInputs() {
  const scaleInput = $("#export-vdb-unit-scale");
  const axisInput = $("#export-vdb-up-axis");
  if (scaleInput) scaleInput.value = String(state.web.vdbUnitScale);
  if (axisInput) axisInput.value = state.web.vdbUpAxis;
}
async function exportVdb(options = null) {
  const { unitScale, upAxis } = vdbTransformFrom(options || {});
  if (!(Number.isFinite(unitScale) && unitScale > 0)) throw new Error("VDB unit scale must be a positive number of metres per VDB unit");
  const fields = Array.isArray(options?.fields)
    ? options.fields.slice()
    : ["density", "temperature", ...($("#export-vdb-fuel")?.checked ? ["fuel"] : []), ...($("#export-vdb-velocity")?.checked ? ["velocity"] : [])];
  const compression = String(options?.compression ?? $("#export-vdb-compression")?.value ?? "none").toLowerCase();
  state.web.vdbUnitScale = unitScale;
  state.web.vdbUpAxis = upAxis;
  syncWeb();
  syncVdbInputs();
  const bytes = state.solver.enabled
    ? (await state.solver.client.call("vdb", { unitScale, upAxis, fields, compression })).bytes
    : state.engine.exportVdb({ unitScale, upAxis, fields, compression });
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const report = validateVdbHeader(u8);
  const blob = new Blob([u8], { type: "application/octet-stream" });
  downloadBlob(blob, `${docName()}-frame-${String(state.frame).padStart(4, "0")}.vdb`);
  return { blob, bytes: u8, report, unitScale, upAxis, fields, compression };
}
// The owning domain of an import: explicit option, else the selected import
// node's saved seed_domain, else the single domain picked in Domain view, else
// the first domain. 0-based; 0 seeds the first domain, 1 the second.
function importSeedDomain(explicit) {
  const count = Math.max(1, domainNodes().length);
  let raw = explicit;
  if (raw === undefined || raw === null) {
    const selected = nodeById(state.selected?.id);
    if (selected && (selected.type === "vdb_import" || selected.type === "mesh_import" || selected.type === "import")) {
      const value = selected.type === "import" ? selected.volume?.seed_domain : selected.seed_domain;
      if (value !== undefined && value !== null) raw = value;
    }
  }
  if ((raw === undefined || raw === null) && state.web.domainView >= 1 && state.web.domainView <= count) raw = state.web.domainView - 1;
  const index = raw === undefined || raw === null ? 0 : Number(raw);
  if (!Number.isFinite(index) || !Number.isInteger(index) || index < 0 || index >= count) {
    throw new Error(`seed domain ${raw} is out of range: the project has ${count} domain(s); 0 seeds the first domain`);
  }
  return index;
}
async function importVdbBytes(bytes, options = {}) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const { unitScale, upAxis } = vdbTransformFrom(options);
  const seedDomain = importSeedDomain(options.seedDomain);
  const report = validateVdbHeader(u8, { forImport: true });
  if (!report.ok) throw new Error(`VDB import: ${report.note}`);
  state.web.vdbUnitScale = unitScale;
  state.web.vdbUpAxis = upAxis;
  syncWeb();
  syncVdbInputs();
  let info;
  if (state.solver.enabled) {
    const r = await state.solver.client.call("vdb-import", { bytes: u8, unitScale, upAxis, seedDomain, raw: solverRaw() }, [u8.buffer]);
    adoptSolverReply(r);
    info = r.info;
  } else {
    info = state.engine.importVdb(u8, { unitScale, upAxis, seedDomain });
    state.fieldsDirty = true;
    state.renderDirty = true;
    state.lastRenderAt = 0;
    updateReadout();
  }
  state.renderer?.resetHistory?.();
  updateChrome();
  return { info, report, unitScale, upAxis, seedDomain };
}
async function importVdbFile(file, options = {}) {
  // Resolve the target domain before the read so a selection change while
  // the file is loading cannot redirect the import.
  const seedDomain = importSeedDomain(options.seedDomain);
  const bytes = new Uint8Array(await file.arrayBuffer());
  return importVdbBytes(bytes, { ...options, seedDomain });
}
// Browser OBJ import: parses a local mesh and seeds its owning domain with
// surface samples. Bad files are refused before any field changes.
//
// The parsed triangles also stay in memory for the viewport mesh overlay
// (desktop mesh_gizmo.rs parity): runtime-only, keyed by the saved mesh path.
const MESH_OVERLAY_LIMITS = { segments: 4000, triangles: 6000 };
function parseObjGeometry(text) {
  const verts = [];
  const flat = [];
  const boundsMin = [Infinity, Infinity, Infinity];
  const boundsMax = [-Infinity, -Infinity, -Infinity];
  for (const raw of String(text).split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith("#")) continue;
    const parts = line.split(/\s+/);
    if (parts[0] === "v" && parts.length >= 4) {
      const p = parts.slice(1, 4).map(Number);
      if (!p.every(Number.isFinite)) continue;
      verts.push(p);
      for (let i = 0; i < 3; i++) {
        if (p[i] < boundsMin[i]) boundsMin[i] = p[i];
        if (p[i] > boundsMax[i]) boundsMax[i] = p[i];
      }
    } else if (parts[0] === "f" && parts.length >= 4) {
      const idx = parts.slice(1).map((tok) => {
        const n = Number.parseInt(tok.split("/")[0], 10);
        return n < 0 ? verts.length + n : n - 1;
      });
      if (!idx.every((i) => Number.isInteger(i) && i >= 0 && i < verts.length)) {
        throw new Error("mesh import: face index outside the vertex list");
      }
      for (let i = 1; i + 1 < idx.length; i++) flat.push(...verts[idx[0]], ...verts[idx[i]], ...verts[idx[i + 1]]);
    }
  }
  if (!flat.length) throw new Error("mesh import: the OBJ file has no faces");
  const centre = [0, 1, 2].map((i) => (boundsMin[i] + boundsMax[i]) / 2);
  const triangles = new Float32Array(flat);
  // Runtime mesh bytes: the retained triangle buffer (9 floats = 36 bytes per triangle).
  return { triangles, triangleCount: triangles.length / 9, bytes: triangles.byteLength, sourceBytes: new TextEncoder().encode(String(text)).length, boundsMin, boundsMax, centre };
}
function meshOverlayFor(camera, width, height) {
  const out = { lines: new Float32Array(0), tris: new Float32Array(0), drawnLines: 0, drawnTriangles: 0, nodes: [], missing: [] };
  const g = graph();
  if (!camera || !g || !(width > 0) || !(height > 0)) { state.meshOverlaySummary = out; return out; }
  const lines = [];
  const tris = [];
  let drawnLines = 0;
  let drawnTris = 0;
  const light = gzNorm([0.3, 0.8, 0.5]);
  const projects = (p) => projectPoint(p, camera, width, height);
  const visible = (q) => Boolean(q) && q.x >= 0 && q.x <= width && q.y >= 0 && q.y <= height;
  const pushVertex = (arr, q, rgb, alpha) => {
    arr.push(q.x, q.y, clamp(rgb[0], 0, 1), clamp(rgb[1], 0, 1), clamp(rgb[2], 0, 1), clamp(alpha, 0, 1));
  };
  for (const node of g.nodes || []) {
    let mesh = null;
    let look = null;
    if (node.type === "shape" && node.enabled !== false && node.mesh && typeof node.mesh === "object") {
      mesh = node.mesh;
      look = { colour: arr3(node.mesh_color, [0.95, 0.47, 0.16]), shaded: false, wireframe: true, opacity: 1 };
    } else if (node.type === "mesh_import") {
      if (node.show_in_viewport === false) continue;
      mesh = node.mesh && typeof node.mesh === "object" ? node.mesh : null;
      look = { colour: arr3(node.mesh_color, [0.95, 0.47, 0.16]), shaded: node.shaded !== false, wireframe: node.wireframe !== false, opacity: clamp(num(node.opacity, 0.32), 0, 1) };
    } else if (node.type === "import") {
      if (node.use_mesh === false || node.show_in_viewport === false) continue;
      mesh = node.mesh && typeof node.mesh === "object" ? node.mesh : null;
      look = { colour: arr3(node.mesh_color, [0.95, 0.47, 0.16]), shaded: node.shaded !== false, wireframe: node.wireframe !== false, opacity: clamp(num(node.opacity, 0.32), 0, 1) };
    }
    if (!mesh || !look) continue;
    const path = String(mesh.path || "").trim();
    if (!path) continue;
    const geometry = state.sessionMeshes[path];
    if (!geometry) { out.missing.push({ nodeId: node.id, type: node.type, path }); continue; }
    const offset = arr3(mesh.offset, [0, 0, 0]);
    const scale = Number.isFinite(Number(mesh.scale)) ? Number(mesh.scale) : 1;
    const rotation = arr3(mesh.rotation, [0, 0, 0]);
    const centre = geometry.centre;
    const place = (p) => gzAdd(offset, gzRotXYZ(gzMul(gzSub(p, centre), scale), rotation));
    const t = geometry.triangles;
    const triCount = geometry.triangleCount;
    const lineRgba = [look.colour[0], look.colour[1], look.colour[2], 0.9 * Math.max(look.opacity, 0.35)];
    const nodeInfo = { nodeId: node.id, type: node.type, path, rotation: rotation.slice(), triangles: 0, segments: 0, shaded: look.shaded, wireframe: look.wireframe, opacity: look.opacity };
    if (look.wireframe) {
      for (let tri = 0; tri < triCount && drawnLines < MESH_OVERLAY_LIMITS.segments; tri++) {
        const i = tri * 9;
        const world = [place([t[i], t[i + 1], t[i + 2]]), place([t[i + 3], t[i + 4], t[i + 5]]), place([t[i + 6], t[i + 7], t[i + 8]])];
        const screen = world.map(projects);
        for (const [a, b] of [[0, 1], [1, 2], [2, 0]]) {
          if (drawnLines >= MESH_OVERLAY_LIMITS.segments) break;
          if (!visible(screen[a]) || !visible(screen[b])) continue;
          pushVertex(lines, screen[a], lineRgba, lineRgba[3]);
          pushVertex(lines, screen[b], lineRgba, lineRgba[3]);
          drawnLines++;
          nodeInfo.segments++;
        }
      }
    }
    if (look.shaded && look.opacity > 0) {
      for (let tri = 0; tri < triCount && drawnTris < MESH_OVERLAY_LIMITS.triangles; tri++) {
        const i = tri * 9;
        const a = place([t[i], t[i + 1], t[i + 2]]);
        const b = place([t[i + 3], t[i + 4], t[i + 5]]);
        const c = place([t[i + 6], t[i + 7], t[i + 8]]);
        const normal = gzNorm(gzCross(gzSub(b, a), gzSub(c, a)));
        const lambert = 0.45 + 0.55 * Math.abs(gzDot(normal, light));
        const rgba = [look.colour[0] * lambert, look.colour[1] * lambert, look.colour[2] * lambert, look.opacity];
        const screen = [a, b, c].map(projects);
        if (!screen.every(visible)) continue;
        for (const q of screen) pushVertex(tris, q, rgba, rgba[3]);
        drawnTris++;
        nodeInfo.triangles++;
      }
    }
    out.nodes.push(nodeInfo);
  }
  out.lines = new Float32Array(lines);
  out.tris = new Float32Array(tris);
  out.drawnLines = drawnLines;
  out.drawnTriangles = drawnTris;
  state.meshOverlaySummary = out;
  return out;
}
function meshViewSummary() {
  const loaded = Object.entries(state.sessionMeshes).map(([path, geometry]) => ({
    path, triangles: geometry.triangleCount, bytes: geometry.bytes || geometry.triangles.byteLength, parsedBytes: geometry.sourceBytes ?? geometry.parsedBytes ?? 0, boundsMin: geometry.boundsMin.slice(), boundsMax: geometry.boundsMax.slice(),
  }));
  const overlay = state.meshOverlaySummary || { drawnLines: 0, drawnTriangles: 0, nodes: [], missing: [] };
  const linesBytes = overlay.lines?.byteLength || 0;
  const trisBytes = overlay.tris?.byteLength || 0;
  const loadedBytes = loaded.reduce((n, m) => n + m.bytes, 0);
  return { loaded, loadedBytes, overlayLinesBytes: linesBytes, overlayTrisBytes: trisBytes, overlayBytes: linesBytes + trisBytes, totalBytes: loadedBytes + linesBytes + trisBytes, drawnLines: overlay.drawnLines, drawnTriangles: overlay.drawnTriangles, nodes: clone(overlay.nodes), missing: clone(overlay.missing) };
}
async function importMeshBytes(bytes, options = {}) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const seedDomain = importSeedDomain(options.seedDomain);
  const selected = nodeById(state.selected?.id);
  const targetId = options.nodeId !== undefined && options.nodeId !== null ? Number(options.nodeId) : (selected && (selected.type === "mesh_import" || selected.type === "import") ? Number(selected.id) : null);
  const targetNode = targetId !== null ? nodeById(targetId) : null;
  const mesh = targetNode?.mesh || (selected && (selected.type === "mesh_import" || selected.type === "import") ? selected.mesh : null);
  let objText;
  try {
    objText = new TextDecoder("utf-8", { fatal: true }).decode(u8);
  } catch (err) {
    throw new Error("mesh import: the file is not UTF-8 OBJ text");
  }
  const geometry = parseObjGeometry(objText);
  geometry.sourceBytes = u8.byteLength;
  const samples = Math.max(1, Math.min(200000, Math.round(Number(options.samples ?? mesh?.samples ?? 2000) || 2000)));
  const scale = Number(options.scale ?? mesh?.scale ?? 1);
  const offset = Array.isArray(options.offset) ? options.offset : (Array.isArray(mesh?.offset) ? mesh.offset : [0, 0, 0]);
  const rotation = Array.isArray(options.rotation) ? options.rotation : (Array.isArray(mesh?.rotation) ? mesh.rotation : [0, 0, 0]);
  const density = Number(options.density ?? mesh?.density ?? 0.6);
  const temperature = Number(options.temperature ?? mesh?.temperature ?? 0.0);
  const seed = Number(options.seed ?? mesh?.seed ?? 1) >>> 0;
  let info;
  if (state.solver.enabled) {
    const r = await state.solver.client.call("mesh-import", { bytes: u8, seedDomain, samples, scale, offset, rotation, density, temperature, seed, raw: solverRaw() }, [u8.buffer]);
    adoptSolverReply(r);
    info = r.info;
  } else {
    info = state.engine.importMesh(u8, { seedDomain, samples, scale, offset, rotation, density, temperature, seed });
    state.fieldsDirty = true;
    state.renderDirty = true;
    state.lastRenderAt = 0;
    updateReadout();
  }
  let meshPath = String(options.meshPath || "").trim();
  if (!meshPath && targetNode?.mesh?.path) meshPath = String(targetNode.mesh.path).trim();
  if (!meshPath) meshPath = "imported.obj";
  state.sessionMeshes[meshPath] = geometry;
  if (targetNode) {
    if (!targetNode.mesh || typeof targetNode.mesh !== "object") targetNode.mesh = { mode: "collide", path: "", samples: 2000, offset: [0, 0, 0], scale: 1, rotation: [0, 0, 0], density: 0.6, temperature: 0, seed: 1 };
    targetNode.mesh.path = meshPath;
    if (Array.isArray(options.rotation)) targetNode.mesh.rotation = arr3(options.rotation, [0, 0, 0]);
    state.importLoaded.set(Number(targetNode.id), { kind: "mesh", fileName: meshPath, error: null, value: { triangles: geometry.triangleCount, boundsMin: geometry.boundsMin, boundsMax: geometry.boundsMax, info } });
    if (state.selected?.id === Number(targetNode.id)) renderDetails();
  }
  state.renderer?.resetHistory?.();
  state.renderDirty = true;
  state.lastRenderAt = 0;
  updateChrome();
  return { info, seedDomain, mesh: { path: meshPath, triangles: geometry.triangleCount, bytes: geometry.bytes, boundsMin: geometry.boundsMin, boundsMax: geometry.boundsMax, targetNodeId: targetNode ? Number(targetNode.id) : null } };
}
async function importMeshFile(file, options = {}) {
  // Capture the owning domain, node and mesh settings before the read so closing
  // the dialog or selecting another node cannot change the import target.
  const seedDomain = importSeedDomain(options.seedDomain);
  const selected = nodeById(state.selected?.id);
  const mesh = selected && (selected.type === "mesh_import" || selected.type === "import") ? selected.mesh : null;
  const captured = {
    ...options,
    seedDomain,
    nodeId: options.nodeId ?? (selected && (selected.type === "mesh_import" || selected.type === "import") ? Number(selected.id) : undefined),
    meshPath: options.meshPath ?? file.name,
    samples: options.samples ?? mesh?.samples,
    scale: options.scale ?? mesh?.scale,
    offset: options.offset ?? mesh?.offset,
    rotation: options.rotation ?? mesh?.rotation,
    density: options.density ?? mesh?.density,
    temperature: options.temperature ?? mesh?.temperature,
    seed: options.seed ?? mesh?.seed,
  };
  const bytes = new Uint8Array(await file.arrayBuffer());
  return importMeshBytes(bytes, captured);
}
// Export: Particles node <-> Export dialog controls (v0.70.0 item 3). The
// dialog opens with the saved node values, writes every control back to the
// node, and creates the node on first edit when the project has none yet.
function syncParticleExportDialog() {
  const controls = particleControlsFromNode(exportParticlesNode());
  const set = (id, value) => { const el = $(id); if (el) el.value = String(value); };
  set("#export-particle-format", controls.format);
  set("#export-particle-stream", controls.stream);
  set("#export-particle-one-file", controls.oneFilePerFrame ? "1" : "0");
  set("#export-particle-spawn", controls.spawnPerFrame ? "1" : "0");
  set("#export-particle-start", controls.start);
  set("#export-particle-end", controls.end);
  set("#export-particle-step", controls.step);
  set("#export-particle-name", controls.filename);
  set("#export-particle-spawn-start", controls.spawnStart);
  set("#export-particle-spawn-end", controls.spawnEnd);
}
function particleControlsFromDom() {
  const dom = (id) => $(id)?.value;
  return {
    filename: dom("#export-particle-name"),
    format: String(dom("#export-particle-format") ?? "json") === "csv" ? "csv" : "json",
    stream: String(dom("#export-particle-stream") ?? "full") === "points" ? "points" : "full",
    oneFilePerFrame: String(dom("#export-particle-one-file") ?? "1") !== "0",
    spawnPerFrame: String(dom("#export-particle-spawn") ?? "0") === "1",
    start: dom("#export-particle-start"),
    end: dom("#export-particle-end"),
    step: dom("#export-particle-step"),
    spawnStart: dom("#export-particle-spawn-start"),
    spawnEnd: dom("#export-particle-spawn-end"),
  };
}
function writeParticleExportNodeFromControls() {
  const g = graph();
  if (!g) return false;
  const controls = particleControlsFromDom();
  const node = exportParticlesNode();
  if (node) {
    const patch = particleNodePatchFromControls(controls, node);
    const keys = Object.keys(patch);
    if (keys.every((key) => JSON.stringify(node[key]) === JSON.stringify(patch[key]))) return true;
    return applyEdit(() => { Object.assign(node, patch); }, {
      rerender: state.selected?.kind === "node" && state.selected.id === node.id,
      coalesce: "ctl:export_particles",
    });
  }
  const schema = NODE_SCHEMAS.export_particles;
  if (!schema) return false;
  const merged = { ...PARTICLE_EXPORT_DEFAULTS, ...(schema.defaults || {}) };
  const patch = particleNodePatchFromControls(controls, merged);
  const baseline = particleNodePatchFromControls(particleControlsFromNode(null), merged);
  // Accepting the defaults on a project without the node must not change the
  // graph (existing projects stay untouched until a control really changes).
  if (JSON.stringify(patch) === JSON.stringify(baseline)) return true;
  return applyEdit(() => {
    const maxId = g.nodes.reduce((m, n) => Math.max(m, Number(n.id) || 0), 0);
    g.next_id = Math.max(Number(g.next_id) || 0, maxId + 1);
    let maxY = -Infinity;
    for (const n of g.nodes) if (Array.isArray(n.canvas) && Number.isFinite(Number(n.canvas[1]))) maxY = Math.max(maxY, Number(n.canvas[1]));
    const count = g.nodes.filter((n) => n.type === "export_particles").length;
    g.nodes.push({
      ...clone(schema.defaults || {}), ...patch,
      id: g.next_id++, type: "export_particles",
      name: `${schema.label || "Export: Particles"} ${count + 1}`,
      canvas: [300, Number.isFinite(maxY) ? maxY + 94 : 0],
    });
  }, { structural: true });
}
function exportParticles(format = "json", stream = "full") {
  const spec = particleSpecFromRequest({ format, stream, start: state.frame, end: state.frame, step: 1, one_file_per_frame: true });
  const text = particleTextForFrame(spec, state.frame);
  const isCsv = spec.format === "csv";
  const blob = new Blob([text], { type: isCsv ? "text/csv" : "application/json" });
  downloadBlob(blob, `${docName()}-particles-f${String(state.frame).padStart(4, "0")}.${isCsv ? "csv" : "json"}`);
  return { blob, text, spec };
}
// Multi-frame particle stream export: the desktop Export: Particles range,
// step, naming, spawn range and shared <name>.manifest.json format. The
// manifest JSON is built by the Rust shared type through the WASM bridge.
function particleSpecFromRequest(request = {}) {
  const dom = (id) => $(id)?.value;
  const format = String(request.format ?? dom("#export-particle-format") ?? "json") === "csv" ? "csv" : "json";
  const stream = String(request.stream ?? dom("#export-particle-stream") ?? "full") === "points" ? "points" : "full";
  const oneRaw = request.one_file_per_frame ?? request.oneFilePerFrame ?? (String(dom("#export-particle-one-file") ?? "1") !== "0");
  const one = typeof oneRaw === "string" ? oneRaw !== "0" && oneRaw !== "false" : Boolean(oneRaw);
  const spawnRaw = request.spawn_per_frame ?? request.spawnPerFrame ?? (String(dom("#export-particle-spawn") ?? "0") === "1");
  const spawn = typeof spawnRaw === "string" ? spawnRaw === "1" || spawnRaw === "true" : Boolean(spawnRaw);
  const bound = (value, label, min) => {
    if (value === null || value === undefined || (typeof value === "string" && value.trim() === "")) {
      throw new Error(`particle export ${label} must be an integer from ${min} to 4294967295`);
    }
    const n = Number(value);
    if (!Number.isFinite(n) || !Number.isInteger(n) || n < min || n > 0xffffffff) {
      throw new Error(`particle export ${label} must be an integer from ${min} to 4294967295`);
    }
    return n;
  };
  const start = bound(request.start ?? dom("#export-particle-start") ?? 0, "start", 0);
  const end = bound(request.end ?? dom("#export-particle-end") ?? start, "end", 0);
  const stepValue = bound(request.step ?? dom("#export-particle-step") ?? 1, "step", 0);
  const step = Math.max(1, stepValue);
  const rangeReq = Array.isArray(request.spawn_range) ? request.spawn_range : null;
  const spawnLow = bound(rangeReq ? rangeReq[0] : (request.spawnStart ?? request.spawn_start ?? dom("#export-particle-spawn-start") ?? 0), "spawn start", 0);
  const spawnHigh = bound(rangeReq ? rangeReq[1] : (request.spawnEnd ?? request.spawn_end ?? dom("#export-particle-spawn-end") ?? 60), "spawn end", 0);
  const rawName = String(request.name ?? dom("#export-particle-name") ?? "particles").trim();
  const name = rawName.replace(/[^A-Za-z0-9._-]+/g, "-").replace(/^[.-]+/, "") || "particles";
  return {
    name, format, stream, start, end, step,
    one_file_per_frame: one,
    spawn_per_frame: spawn,
    spawn_range: [spawnLow, spawnHigh],
    source_identity: String(request.source_identity ?? request.identity ?? sequenceIdentity()),
  };
}
function particleTextForFrame(spec, frame) {
  const spawn = Array.isArray(spec.spawn_range) ? spec.spawn_range : [0, 60];
  return state.engine.particlesExport(frame, spec.format, spec.stream === "full", spec.spawn_per_frame, spawn[0], spawn[1]);
}
function particleBytesForExpected(spec, want) {
  if (spec.one_file_per_frame) return particleTextForFrame(spec, want.frame);
  const parts = particleFrameList(spec.start, spec.end, spec.step).map((frame) => particleTextForFrame(spec, frame));
  return combineParticleFrames(parts, spec.format);
}
function particleEntryFor(spec, want) {
  const text = particleBytesForExpected(spec, want);
  const bytes = new TextEncoder().encode(text);
  return { entry: { path: want.path, frame: want.frame, bytes: bytes.length, checksum: fnv1a64Hex(bytes) }, bytes };
}
function particleManifestText(spec, entries, options = {}) {
  if (!state.engine.particleManifest) throw new Error("the particle manifest bridge is not loaded");
  return state.engine.particleManifest({
    ...spec,
    cancelled: Boolean(options.cancelled),
    resumed: options.resumed || 0,
    files: entries,
  });
}
async function exportParticlesRange(request = {}) {
  const sourceToken = sequenceIdentity();
  const spec = particleSpecFromRequest(request);
  const expected = particleExpectedFiles(spec);
  const entries = [];
  const files = [];
  for (const want of expected) {
    const { entry, bytes } = particleEntryFor(spec, want);
    entries.push(entry);
    files.push({ name: entry.path, data: bytes });
  }
  if (sequenceIdentity() !== sourceToken) {
    throw new Error("the scene changed during particle export; start the export again");
  }
  const manifestText = particleManifestText(spec, entries, { resumed: 0, cancelled: false });
  const manifest = JSON.parse(manifestText);
  files.push({ name: particleManifestPath(spec.name), data: new TextEncoder().encode(manifestText) });
  return {
    spec, entries, files, manifest, manifestText,
    names: entries.map((entry) => entry.path),
    frameCount: entries.length, resumed: 0, cancelled: false,
  };
}
import { readZip, buildParticleRangeZip, particleZipResumePlan } from "./export-formats.js";
import { saveParticleZip, loadParticleZip, clearParticleZip } from "./particle-zip-store.js";
function particleZipSummary(record) {
  if (!record) return null;
  const manifest = record.manifest || {};
  const bytes = record.bytes instanceof Uint8Array ? record.bytes.length : (record.byteLength || 0);
  return {
    zipName: record.zipName || "",
    name: record.name || "",
    format: record.format || "",
    stream: record.stream || "",
    start: record.start,
    end: record.end,
    step: record.step,
    oneFilePerFrame: record.one_file_per_frame !== false,
    spawnPerFrame: record.spawn_per_frame === true,
    frameCount: Array.isArray(manifest.frames) ? manifest.frames.length : (manifest.file_count || 0),
    resumed: Number.isFinite(manifest.resumed) ? manifest.resumed : 0,
    fileCount: manifest.file_count || 0,
    byteLength: bytes,
    savedAt: record.savedAt || 0,
    manifest: clone(manifest),
  };
}
function updateParticleZipOffer() {
  const row = $("#export-particle-zip-saved");
  const text = $("#export-particle-zip-saved-text");
  const useBtn = $("#btn-export-particles-zip-use");
  const forgetBtn = $("#btn-export-particles-zip-forget");
  if (!row || !text) return;
  const summary = particleZipSummary(state.savedParticleZip);
  if (!summary) {
    row.hidden = true;
    text.textContent = "";
    if (useBtn) { useBtn.hidden = false; useBtn.disabled = false; useBtn.textContent = "Use saved ZIP"; }
    if (forgetBtn) forgetBtn.hidden = false;
    return;
  }
  row.hidden = false;
  const saved = summary.savedAt ? new Date(summary.savedAt).toISOString().replace("T", " ").slice(0, 19) + " UTC" : "unknown time";
  const manifest = summary.manifest || {};
  const frames = Array.isArray(manifest.frames) ? manifest.frames.join(", ") : `${summary.start}..${summary.end}`;
  const ready = state.useSavedParticleZip ? " Ready: Download range ZIP will keep matching frames from this ZIP." : " Use saved ZIP keeps matching frames after a reload.";
  text.textContent = `Saved ZIP: ${summary.zipName} (${summary.byteLength} bytes): manifest name ${summary.name || "?"}, format ${summary.format}, stream ${summary.stream}, frames [${frames}], step ${summary.step}, file_count ${summary.fileCount}, resumed ${summary.resumed}; saved ${saved}.${ready}`;
  if (useBtn) {
    useBtn.hidden = state.useSavedParticleZip;
    useBtn.disabled = state.useSavedParticleZip;
    useBtn.textContent = "Use saved ZIP";
  }
  if (forgetBtn) forgetBtn.hidden = false;
}
async function forgetSavedParticleZip() {
  try {
    await clearParticleZip();
    state.savedParticleZip = null;
    state.useSavedParticleZip = false;
    state.lastParticleZip = null;
    state.particleZipStorageError = "";
    updateParticleZipOffer();
    return true;
  } catch (err) {
    state.particleZipStorageError = shortError(err && err.message ? err.message : String(err));
    updateParticleZipOffer();
    return false;
  }
}
async function refreshSavedParticleZip() {
  try {
    const record = await loadParticleZip();
    if (record && record.bytes) {
      if (!(record.bytes instanceof Uint8Array)) {
        if (record.bytes instanceof ArrayBuffer) record.bytes = new Uint8Array(record.bytes);
        else if (ArrayBuffer.isView(record.bytes)) record.bytes = new Uint8Array(record.bytes.buffer, record.bytes.byteOffset, record.bytes.byteLength);
        else record.bytes = null;
      }
    }
    state.savedParticleZip = record && record.bytes ? record : null;
    state.useSavedParticleZip = false;
    state.particleZipStorageError = "";
  } catch (err) {
    state.savedParticleZip = null;
    state.useSavedParticleZip = false;
    state.particleZipStorageError = shortError(err && err.message ? err.message : String(err));
  }
  updateParticleZipOffer();
}
// Particle range download as a ZIP archive with resumable frames. The archive
// writes <name>.manifest.json as its first entry, before every frame entry.
// Pass `previousZip` (Uint8Array/ArrayBuffer/Blob) to reuse matching frames from
// an earlier ZIP after one frame is deleted. With no explicit previousZip the
// last ZIP downloaded in this page session is used; after a reload, the saved
// IndexedDB ZIP is used when the user clicks Use saved ZIP.
async function exportParticlesRangeZip(request = {}) {
  const sourceToken = sequenceIdentity();
  const spec = particleSpecFromRequest(request);
  const dom = (id) => $(id)?.value;
  const resumeRaw = request.resume ?? dom("#export-particle-resume") ?? "1";
  const resume = !(resumeRaw === false || resumeRaw === "0" || resumeRaw === 0 || resumeRaw === "false");
  let previousZip = request.previousZip ?? request.resumeZip ?? request.resumeFrom ?? null;
  if (previousZip && typeof previousZip.arrayBuffer === "function") previousZip = new Uint8Array(await previousZip.arrayBuffer());
  if (!previousZip && resume) {
    if (state.useSavedParticleZip && state.savedParticleZip?.bytes) previousZip = state.savedParticleZip.bytes;
    else if (state.lastParticleZip) previousZip = state.lastParticleZip;
  }
  const sameSource = () => {
    if (sequenceIdentity() !== sourceToken) {
      throw new Error("the scene changed during particle export; start the export again");
    }
  };
  const out = buildParticleRangeZip(spec, {
    previousZip: resume ? previousZip : null,
    encodeFrame: (want) => { sameSource(); return particleBytesForExpected(spec, want); },
    buildManifest: (entries, resumed) => particleManifestText(spec, entries, { resumed, cancelled: false }),
  });
  sameSource();
  const blob = new Blob([out.zip], { type: "application/zip" });
  const frameLabel = spec.start === spec.end ? `f${spec.start}` : `f${spec.start}-f${spec.end}`;
  const zipName = `${spec.name}-particles-${frameLabel}.zip`;
  state.lastParticleZip = out.zip;
  state.useSavedParticleZip = false;
  let saved = false;
  let saveError = null;
  try {
    const record = {
      key: "last",
      zipName,
      name: spec.name,
      format: spec.format,
      stream: spec.stream,
      start: spec.start,
      end: spec.end,
      step: spec.step,
      one_file_per_frame: spec.one_file_per_frame,
      spawn_per_frame: spec.spawn_per_frame,
      manifest: out.manifest,
      manifestText: out.manifestText,
      bytes: out.zip,
      byteLength: out.zip.length,
      savedAt: Date.now(),
    };
    await saveParticleZip(record);
    state.savedParticleZip = record;
    state.particleZipStorageError = "";
    saved = true;
  } catch (err) {
    saveError = shortError(err && err.message ? err.message : String(err));
    state.particleZipStorageError = saveError;
  }
  updateParticleZipOffer();
  return {
    ...out, blob, zipName,
    spec,
    names: out.entries.map((entry) => entry.path),
    archiveNames: out.names,
    cancelled: false,
    saved,
    saveError,
  };
}
async function exportParticlesRangeFolder(request = {}) {
  if (!sequenceFolderSupported()) {
    throw new Error("this browser has no folder picker; use Download range ZIP or a browser with the File System Access API");
  }
  const sourceToken = sequenceIdentity();
  const spec = particleSpecFromRequest(request);
  const dom = (id) => $(id)?.value;
  const resumeRaw = request.resume ?? dom("#export-particle-resume") ?? "1";
  const resume = !(resumeRaw === false || resumeRaw === "0" || resumeRaw === 0 || resumeRaw === "false");
  const dir = await window.showDirectoryPicker({ mode: "readwrite" });
  const sameSource = () => {
    if (sequenceIdentity() !== sourceToken) {
      throw new Error("the scene changed during particle export; no manifest was written, start the export again");
    }
  };
  sameSource();
  const expected = particleExpectedFiles(spec);
  let resumed = 0;
  let previous = null;
  if (resume) {
    try {
      const handle = await dir.getFileHandle(particleManifestPath(spec.name));
      const file = await handle.getFile();
      if (file.size > 0) previous = JSON.parse(await file.text());
    } catch (err) { previous = null; }
  }
  const diskFiles = new Map();
  if (previous) {
    for (const want of expected) {
      try {
        const handle = await dir.getFileHandle(want.path);
        const file = await handle.getFile();
        diskFiles.set(want.path, new Uint8Array(await file.arrayBuffer()));
      } catch (err) { /* missing: written below */ }
    }
  }
  const plan = particleResumePlan(previous, spec, diskFiles);
  const entries = [];
  for (const want of expected) {
    const kept = plan.reusable.get(want.path);
    if (kept) {
      entries.push(kept);
      resumed++;
      continue;
    }
    sameSource();
    const { entry, bytes } = particleEntryFor(spec, want);
    const handle = await dir.getFileHandle(entry.path, { create: true });
    const writable = await handle.createWritable();
    await writable.write(bytes);
    await writable.close();
    entries.push(entry);
  }
  sameSource();
  const manifestText = particleManifestText(spec, entries, { resumed, cancelled: false });
  const manifest = JSON.parse(manifestText);
  const manifestHandle = await dir.getFileHandle(particleManifestPath(spec.name), { create: true });
  const manifestWritable = await manifestHandle.createWritable();
  await manifestWritable.write(manifestText);
  await manifestWritable.close();
  return {
    spec, entries, manifest, manifestText,
    names: entries.map((entry) => entry.path),
    frameCount: entries.length, resumed, cancelled: false,
  };
}
async function exportFlipbook(stride) {
  if (state.busy) throw new Error("another export is running");
  if (!state.renderer) throw new Error("no renderer");
  pause();
  state.busy = true;
  const tileW = 480, tileH = 270, cols = 4, rows = 4;
  const sheet = document.createElement("canvas");
  sheet.width = tileW * cols; sheet.height = tileH * rows;
  const ctx = sheet.getContext("2d");
  ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--spectrum-background-base-color").trim();
  ctx.fillRect(0, 0, sheet.width, sheet.height);
  const canvasEl = $("#viewport");
  const startFrame = state.frame;
  try {
    for (let i = 0; i < cols * rows; i++) {
      await state.renderer.resize(tileW, tileH);
      const payload = await fieldPayload();
      if (payload) await state.renderer.upload(payload);
      await state.renderer.resetHistory?.();
      await state.renderer.render({ camera: effectiveFrameCamera(), look: lookFromRender(), view: aovView(), steps: 96, shadowSteps: 3, time: 0, toneMap: toneMapIndex() });
      ctx.drawImage(canvasEl, (i % cols) * tileW, Math.floor(i / cols) * tileH, tileW, tileH);
      if (i < cols * rows - 1) {
        if (state.solver.enabled) {
          await solverPost("step", { n: stride, fields: true });
        } else {
          state.engine.step(stride);
          if (state.secondActive && state.secondEngine) state.secondEngine.step(stride);
          state.frame = state.engine.frame();
          state.substeps = state.engine.lastSubsteps();
        }
      }
    }
    state.fieldsDirty = true;
    const blob = await canvasToBlob(sheet, "image/png");
    downloadBlob(blob, `${docName()}-flipbook-4x4-f${String(startFrame).padStart(4, "0")}-to-f${String(state.frame).padStart(4, "0")}.png`);
    return blob;
  } finally {
    state.busy = false;
    resizeCanvas();
    state.lastRenderAt = 0;
    state.renderDirty = true;
    updateChrome();
  }
}
const MP4_EXPORT_REFUSAL = "MP4 frame-range export is not available in the browser: the page has no ffmpeg or MP4 encoder. Use Desktop -> Render queue with ffmpeg, or in Frame sequence (PNG or EXR) choose PNG, download the sequence ZIP and run: ffmpeg -framerate <fps from manifest.json> -start_number <first frame> -i <name>_%04d.png -c:v libx264 -pix_fmt yuv420p out.mp4";
function clipMime() {
  if (typeof MediaRecorder === "undefined" || !HTMLCanvasElement.prototype.captureStream) return null;
  const options = ["video/webm;codecs=vp9", "video/webm;codecs=vp8", "video/webm", "video/mp4"];
  for (const m of options) if (MediaRecorder.isTypeSupported(m)) return m;
  return null;
}
async function exportClip(seconds) {
  const mime = clipMime();
  if (!mime) throw new Error("this browser cannot record a canvas clip");
  if (state.recording) throw new Error("a clip is already recording");
  const canvasEl = $("#viewport");
  const stream = canvasEl.captureStream(30);
  let rec;
  try {
    rec = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 6000000 });
  } catch (err) {
    rec = new MediaRecorder(stream);
  }
  const chunks = [];
  rec.ondataavailable = (e) => { if (e.data && e.data.size) chunks.push(e.data); };
  const done = new Promise((resolve) => { rec.onstop = () => resolve(new Blob(chunks, { type: rec.mimeType || mime })); });
  state.recording = true;
  try {
    rec.start();
    if (state.autoplay || true) setPlaying(true);
    setFlash(`Recording ${seconds} s at the current viewport size…`, "warn");
    await new Promise((r) => setTimeout(r, Math.max(1, seconds) * 1000));
    rec.stop();
    const blob = await done;
    const ext = (rec.mimeType || mime).includes("mp4") ? "mp4" : "webm";
    downloadBlob(blob, `${docName()}-clip-${seconds}s-${canvasEl.width}x${canvasEl.height}.${ext}`);
    return blob;
  } finally {
    state.recording = false;
    stream.getTracks().forEach((t) => { try { t.stop(); } catch (err) { /* ignore */ } });
    updateChrome();
  }
}
async function saveProject() {
  const p = clone(state.project);
  p.history = { undo: [], redo: [] };
  const roll = Number(state.camera.roll) || 0;
  p.render = { ...(p.render || {}), yaw: +state.camera.yaw.toFixed(5), pitch: +state.camera.pitch.toFixed(5), zoom: +state.camera.zoom.toFixed(5) };
  if (roll) p.render.camera_roll = roll;
  const web = {
    version: 1, resolution: state.web.resolution, quality: state.web.quality,
    tonemap: state.web.tonemap, gamma: state.web.gamma, aov: state.web.aov,
    domainView: state.web.domainView, scene: state.web.scene !== false,
    bloom: state.web.bloom !== false, temporal: state.web.temporal !== false,
    selfShadow: state.web.selfShadow !== false, selfShadowSteps: state.web.selfShadowSteps,
    selfShadowHalf: state.web.selfShadowHalf === true,
    motionShutter: state.web.motionShutter,
    volumeLightsOff: { ...(state.web.volumeLightsOff || {}) },
    vdbUnitScale: Number.isFinite(Number(state.web.vdbUnitScale)) && Number(state.web.vdbUnitScale) > 0 ? Number(state.web.vdbUnitScale) : 1,
    vdbUpAxis: String(state.web.vdbUpAxis || "y").toLowerCase() === "z" ? "z" : "y",
    app: "openember-web", appVersion: state.build.version,
  };
  const canonical = state.engine.normalizeProject(JSON.stringify({ ...p, web }));
  const out = JSON.parse(canonical);
  out.render = { ...(out.render || {}), yaw: p.render.yaw, pitch: p.render.pitch, zoom: p.render.zoom };
  // Keep the optional lens settings the loader accepts; the canonical render
  // struct has no rows for them, so restore what the project carried.
  for (const key of ["camera_fov", "fov", "camera_roll", "roll", "lens_zoom"]) {
    if (p.render?.[key] !== undefined) out.render[key] = p.render[key];
  }
  out.web = web;
  const text = JSON.stringify(out, null, 2) + "\n";
  downloadBlob(new Blob([text], { type: "application/json" }), `${docName()}.ember`);
  return text;
}

// ---------- status dialog ----------
function renderStatus() {
  const body = $("#status-body");
  if (!body) return;
  const st = api.status();
  const mime = clipMime();
  body.innerHTML = `
    <div class="oe-status-head">
      <span class="spectrum-Badge spectrum-Badge--sizeS spectrum-Badge--accent">Web build</span>
      <span class="spectrum-Badge spectrum-Badge--sizeS spectrum-Badge--neutral">v${esc(state.build.version)}</span>
      <span class="spectrum-Badge spectrum-Badge--sizeS spectrum-Badge--neutral">WASM bridge ${esc(state.build.bridgeVersion || "unknown")}</span>
      <span class="spectrum-Badge spectrum-Badge--sizeS spectrum-Badge--neutral">${esc(state.build.commit || "local")}</span>
      <span class="spectrum-Badge spectrum-Badge--sizeS spectrum-Badge--neutral">${esc((state.build.builtAt || "").slice(0, 10))}</span>
      <span class="spectrum-Badge spectrum-Badge--sizeS ${st.software ? "spectrum-Badge--notice" : "spectrum-Badge--positive"}">${st.api === "webgl2" ? "WebGL 2" : "WebGL 1 fallback"}${st.software ? " · software GL" : ""}</span>
    </div>
    <dl class="oe-status-kv">
      <dt>Solver</dt><dd>${esc(state.build.bridgeVersion || "openember-web")}; openember-core ${esc(state.build.coreVersion)} CPU reference solver + openember-graph ${esc(state.build.coreVersion)} compiler, Rust → WebAssembly (${Math.round((state.build.wasmBytes || 0) / 1024)} KB); ${st.solver.mode === "worker" ? "playback, scrubbing and field packing run in a Web Worker" : "stepping runs on the page's main thread"}${st.solver.error ? ` (worker fallback: ${esc(st.solver.error)})` : ""}</dd>
      <dt>Renderer</dt><dd>${st.api === "webgl2" ? "WebGL 2, RGBA16F 3D textures, raymarch with a real Planckian-locus blackbody curve, fuel-reaction-weighted emission, a blue base band, soot absorption, self-shadow, a curl-noise detail warp and a checker ground plane with horizon sky, fog and shadows" : "WebGL 1 fallback, 8-bit slice atlases, fixed 44 steps, two shadow taps"}${st.gpu ? ` · ${esc(st.gpu)}` : ""}</dd>
      <dt>Grid now</dt><dd>${st.res}³ = ${(st.cells || 0).toLocaleString("en-US")} cells (${st.res} × ${st.res} × ${st.res}) · quality ${esc(st.quality)} · scene ${state.web.scene !== false ? "on" : "off"} · bloom ${state.web.bloom !== false ? "on" : "off"} · temporal ${state.web.temporal !== false ? "on" : "off"}</dd>
      <dt>Grid ceiling</dt><dd>${st.limits ? `${st.limits.memoryBytes.toLocaleString("en-US")} bytes (${esc(st.limits.memoryRule)}), max 3D texture ${st.limits.maxTexture} cells/axis${st.limits.deviceMemoryGb ? `, navigator.deviceMemory ${st.limits.deviceMemoryGb} GB` : ", navigator.deviceMemory not reported"}` : "default 1 GiB until the renderer reports limits"}</dd>
      <dt>Page</dt><dd>https://opencodepers.github.io/openember/</dd>
    </dl>
    <div class="oe-status-grid">
      <div class="oe-status-card"><h3>${icon("check-circle", 14)} What works here</h3><ul>
        <li>Real 3D grid fluid solver from this repo, compiled to WebAssembly: advection, buoyancy, gravity, wind, vorticity + confinement, turbulence, pressure projection, combustion, cooling, dissipation and open-top outflow.</li>
        <li>Emitters, all seven shape primitives, falloff, surface noise, masks and colliders from the project. Emitter rows include the flame sheet (Flame sheet, Sheet speed, Sheet height) and Soot, and an Emission curves editor per emitter: drag points, double-click to add, right-click a point to delete, Copy both curves / Paste both curves, per-row Copy, Paste, Mirror, Reverse, Reset to 1, Add point and the Linear, Ease in, Ease out and Pulse presets. Curves save in .ember and the Rust solver samples them.</li>
        <li>Force nodes on the Simulation node act on the smoke volume on the CPU fields: all nine kinds with the channel mask, box, sphere and cylinder falloff shapes, Shape/Mask region cut and mask-chain strength scale, applied in every substep after advection (the GPU force pass runs in the same place). The Force panel edits kind, mode, strength, position, size, falloff, falloff shape and the kind rows. Particle Sparks' wind Force also shapes its sprites. This CPU cost is measured in the check.</li>
        <li>Colliders from the project: the Collider panel edits kind, size or radius, position, rotation, open face, thickness, bounce, friction, one-way, kill-on-contact, preview colour and the other General rows. Every preview collider draws an outline over the viewport in the same orbit camera; the centre ring moves a collider on its ground plane and the round handles resize a box, sphere or cylinder. A drag is one undo step and saves in .ember.</li>
        <li>Advection: the Simulation panel chooses Semi-Lagrangian, MacCormack or RK4; all three run in the Rust CPU solver inside WebAssembly.</li>
        <li>Timeline: the scrub bar moves to any frame in the range. The Key menu groups Volume (Exposure, Emission, Buoyancy, Turbulence, Vorticity), every Emitter node (Fuel, Rate ×, Temperature, Blend weight) and every Shape node (x/y/z position, pitch/yaw/roll, scale, density, temperature, velocity); selecting an Emitter or Shape in the graph opens its parameters. Add key / Update key / Remove key, the Linear/Smooth/Bezier/Step menu, and the solver, injector and renderer read the keys every frame. Drag a key marker sideways to move its frame and up/down to change its value; click a key to select it, then Delete or Remove key deletes it, or type an exact frame in the Frame field. A tick rail above the lane shows one tick per key for every parameter in the selected group; click a tick to select that key. Emitter and Shape keys use the desktop's shared paths (one key drives that parameter on every Emitter or Shape node). Keys save and reopen with the project; playback stops at the range end and looping restarts at the loop-in frame when a loop area is set, or at frame 0 otherwise.</li>
        <li>Curve editor (button Curves or the backtick key): one curve panel under the timeline with one row per animated channel, the sampled curve from the real Rust timeline, frame grid, playhead and loop shading. Drag a key sideways for its frame and up or down for its value (snapped to the snap step), double-click a row to add a key there, and drag the round handles of Bezier keys on the selected parameter. Reset handles returns the selected Bezier key to automatic handles. The key list table edits the selected parameter's keys: frame, value, interpolation, Jump (Go) and Delete. Right-click a curve row (or a key) for Copy key, Paste at the playhead, Delete key and Linear, Smooth, Bezier or Step; the Copy and Paste buttons and Ctrl+C / Ctrl+V do the same, and Paste puts the copied key's value, interpolation and handles on the selected parameter at the playhead (replacing a key already there). Particle Emitter and Burst params are keyed too (Particle / Burst scope: particle.fuel, particle.rate, particle.heat, particle.weight; burst.fuel, burst.heat, burst.weight). Snap is on by default with an optional snap step in frames; Loop in, Loop out and Clear loop set the playback loop area. Every curve edit is one undo step and saves in .ember.</li>
        <li>Solver in a Web Worker: playback steps, timeline scrubs and field packing run the WebAssembly solver in a Web Worker, so the page stays responsive while it solves; grids above 64³ are offered (72³ to 256³) within the device ceiling. The ceiling is 192 bytes/cell capped at 12.5% of the memory the browser reports, and the grid must fit the WebGL max 3D texture size; a grid over it is refused before allocation with the bytes it would need. The page's WebGL upload and draw still run on the main thread. <code>?worker=0</code> forces the old main-thread stepping.</li>
        <li>Particle sprites: the CPU puff flight of <code>openember-graph</code> (emission, forces, colliders, bounds) places sprites each frame, and the WebGL 2 renderer draws them as camera-facing radial cards over the volume (blend modes translucent, additive and translucent additive). The <em>Particle Sparks</em> preset shows it; WebGL 1 does not draw the sprite pass.</li>
        <li>Dynamic simulation domains: every domain of the Simulation node (name, resolution, substeps, projection preset, blend mode, bounds) runs in its own grid, cheapest first, and blends into the composite. The Domain view picker in the Simulation node shows Composite, one domain alone or the Boxes; the choice saves in the project under <code>web.domainView</code>. The Twin Domain preset is a 32³ Main domain plus a 16³ Add Embers domain.</li>
        <li>Render look: the WebGL 2 viewport shades fire with a Planckian-locus blackbody colour from gas temperature, emission weighted by the fuel reaction rate (the flame front), a blue chemiluminescence band at the base, dark soot absorption that occludes flame and light, self-shadowing, and a render-time curl-noise detail pass driven by the velocity field. The Scene switch draws a lit floor with real volume shadows, a horizon sky gradient, fog and fire glow. Ground and sky rows on the Render node pick the Studio, Concrete or Charred ground material (colours, roughness and checker contrast from the desktop presets), the shadow-catcher floor (only the volume shadow darkens the sky) and a Radiance .hdr sky: bundled <code>sky_dusk.hdr</code> and <code>sky_ember.hdr</code> load from <code>hdr/</code>, the Radiance image is reduced to top, horizon and bottom bands with the same parser rules as the desktop, and a missing or wrong-format file shows a clear error with the gradient fallback. Grid size, Scene and Render quality (Auto/Low/Medium/High) are in the Render node panel and save under <code>web</code>; showcase presets open at 48³ on desktop (24³ on a phone).</li>\n        <li>Render settings and AOVs: tone map (ACES, Linear, Reinhard, Filmic) and Gamma in the Render tab; all thirteen desktop AOV passes (Beauty, Emission, Density, Temperature, Velocity, Motion Vector, Depth, Normal, Shadow, Scattering, Fuel, Pressure, Six Point) are drawn on WebGL 2 in the desktop order with the desktop names and values, selectable from the AOV picker or the AOV pass buttons, and written by the PNG, flipbook, ZIP and EXR exports. Fuel reads the packed fuel channel from the solver; Pressure reads the last projection pressure packed in the velocity alpha channel and divided by its peak absolute value; Six Point samples six density probes around each point. WebGL 1 draws the four base views plus Pressure (from the velocity atlas alpha) and Six Point (from the density atlas) and falls back to Render for the other extra passes. The settings save in the project under <code>web</code>.</li>
        <li>Nine sample scenes, the Particle Sparks CPU particle scene, the Twin Domain scene and the built-in new plume. Node graph: drag nodes, add a linked Shape + Emitter, draw a wire, select and delete. Parameter editing with undo and redo.</li>
        <li>Views: Render, Density, Temperature and Velocity, plus all AOV passes in the AOV panel. Orbit and zoom camera. WebGL 2 first, WebGL 1 fallback; the viewport draws in an OffscreenCanvas Web Worker when available and falls back to the main thread otherwise.</li>
        <li>No GPU (software GL): Auto lowers the raymarch to 24 steps, one shadow tap and a half-resolution buffer, and shows solver milliseconds, frame milliseconds and frames per second in the status line. The 3D view still runs on the CPU.</li>
        <li>PNG frame up to 1920 × 1080, 4 × 4 flipbook PNG, viewport clip (${mime ? esc(mime.split(";")[0]) : "not supported in this browser"}), and .ember project save and open checked by the repo's project reader.</li>
      </ul></div>
      <div class="oe-status-card"><h3>${icon("x-circle", 14)} Missing against the desktop app</h3><ul>
        <li>The wgpu GPU solver: desktop grids run 128³ to 768³; this page runs the CPU reference solver at 24³ to 256³ where the device ceiling allows it (24³ to 48³ are practical; above 64³ is slow, and the upload + draw still happen on the page's main thread). No multi-grid. Particle sprites are computed on the page's main thread from the project, not in the worker.</li>
        <li>The CPU force pass runs once per substep with the substep dt, like the GPU solver. The desktop CPU fallback does not run graph forces on the volume at all; this is a web-side CPU port.</li>
        <li>The sprite card shader is simpler than the desktop render pass (radial falloff, approximate tone map, no depth occlusion against the volume), and WebGL 1 skips sprites.</li>
        <li>Timeline curve copy and paste handle one key at a time and use an in-page clipboard (not the OS clipboard); Paste replaces a key already on the target frame. The key list shows the selected parameter's keys only. Emitter, Shape, Particle Emitter and Burst keys are shared paths, so one key drives that parameter on every node of that kind; for Particle Emitters only fuel, rate, heat and weight are keyed, and for Bursts only fuel, heat and weight (count, lifetime and burst time are not keyed). The timeline curve editor does zoom, pan and loop-handle drags; emission curves have their own session clipboard in the Emitter panel. Force region bounds are not drawn in the browser viewport; collider outlines are drawn from the saved primitive. OBJ files loaded with Import OBJ or the node's OBJ file picker are drawn in the browser viewport with the Rendering rows (wireframe and Lambert-shaded fill, Mesh colour, Opacity) and the mesh Offset/Rotation/Scale placement; mesh bytes stay runtime-only, so choose the file again after a page reload, and other mesh paths show that their bytes are not loaded.</li>
        <li>Render AOVs on WebGL 1 fall back to Render, and the browser renders one domain grid full-screen at 24³ to 64³ and steps the domains on the CPU; the desktop GPU solver runs 128³ to 768³. The viewport draws in an OffscreenCanvas Web Worker by default; browsers without OffscreenCanvas (or <code>?offscreen=0</code>) draw on the main thread.</li>
        <li>MP4 through ffmpeg (use the Frame sequence PNG ZIP with ffmpeg, or the desktop Render queue), full mesh flow/solver render, Blender bridge, render farm, MCP server, keymap editor, project manager or the other 30-plus node kinds.</li>
      </ul></div>
      <div class="oe-status-card"><h3>${icon("alert", 14)} Not tested yet</h3><ul>
        <li>A physical phone, iOS Safari, Firefox and a hardware GPU. Checks run in headless Chromium at 1440 px and 390 px, dark and light, WebGL 2 and the WebGL 1 fallback; the Web Worker uses module worker syntax (covered in Chromium; the main-thread fallback is covered with <code>?worker=0</code>).</li>
        <li>Speed on a mid-range phone is not measured. The step cost shown in the viewport is measured live on your device.</li>
      </ul></div>
      <div class="oe-status-card"><h3>${icon("info", 14)} How it is checked</h3><ul>
        <li><code>node web/scripts/check-web.mjs</code> serves the built page and drives headless Chromium: loads all nine scenes, the Particle Sparks CPU particle scene, the Twin Domain scene and the new plume, edits solver and look parameters, switches render settings, AOV passes and domain views and checks the fields and pixels change, adds and deletes a node, undoes and redoes, plays and steps, saves and reopens a .ember project, exports a PNG frame, a flipbook and a clip, and checks layout at 1440 and 390 px, dark and light, console errors and the WebGL 1 fallback.</li>
        <li>GitHub Actions runs the same check on every push and pull request, and the browser app is deployed to GitHub Pages from the same repo, with a PR preview channel under <code>/preview/pr-&lt;number&gt;/</code>.</li>
        <li id="status-guard-line">${esc(guardLineText())}</li>
      </ul></div>
      <div class="oe-status-card" id="status-solver-facts"><h3>${icon("info", 14)} Solver facts and benchmark (0.48.0)</h3><ul>
        <li><strong>Desktop, measured ${esc(SOLVER_FACTS.measuredAt)} on ${esc(SOLVER_FACTS.host)}</strong> (${esc(SOLVER_FACTS.machine)}; source <code>${esc(SOLVER_FACTS.source)}</code>): GPU solver memory accounting <strong>${SOLVER_FACTS.gpuBytesPerCell.now.toFixed(1)} bytes a cell</strong> at ${SOLVER_FACTS.gpuBytesPerCell.grid}³ (was ${SOLVER_FACTS.gpuBytesPerCell.before.toFixed(1)} on v0.47.0); 512³ solver memory <strong>${SOLVER_FACTS.gpuSolverMemory["512"].deviceGb.toFixed(2)} GB</strong> device (${SOLVER_FACTS.gpuSolverMemory["512"].deviceBytes.toLocaleString("en-US")} bytes) plus ${SOLVER_FACTS.gpuSolverMemory["512"].hostGb.toFixed(2)} GB host volume = <strong>${SOLVER_FACTS.gpuSolverMemory["512"].totalGb.toFixed(2)} GB</strong>; 768³ <strong>${SOLVER_FACTS.gpuSolverMemory["768"].deviceGb.toFixed(2)} GB</strong> (${SOLVER_FACTS.gpuSolverMemory["768"].deviceBytes.toLocaleString("en-US")} bytes); CPU reference solver at 128³, ${SOLVER_FACTS.cpu128.steps} steps, ${SOLVER_FACTS.cpu128.substeps} substep, ${SOLVER_FACTS.cpu128.runs} runs: 1 thread <strong>${SOLVER_FACTS.cpu128.threads["1"].median.toFixed(2)} ms/step</strong> (${SOLVER_FACTS.cpu128.threads["1"].min.toFixed(2)}–${SOLVER_FACTS.cpu128.threads["1"].max.toFixed(2)}), 2 threads <strong>${SOLVER_FACTS.cpu128.threads["2"].median.toFixed(2)} ms</strong> (${SOLVER_FACTS.cpu128.threads["2"].min.toFixed(2)}–${SOLVER_FACTS.cpu128.threads["2"].max.toFixed(2)}), 4 threads <strong>${SOLVER_FACTS.cpu128.threads["4"].median.toFixed(2)} ms</strong> (${SOLVER_FACTS.cpu128.threads["4"].min.toFixed(2)}–${SOLVER_FACTS.cpu128.threads["4"].max.toFixed(2)}) = ${SOLVER_FACTS.cpu128.speedup["2"].toFixed(2)}× and ${SOLVER_FACTS.cpu128.speedup["4"].toFixed(2)}×. The 2- and 4-thread ranges overlap on that host, so only 4 vs 1 is a clean step there.</li>
        <li><strong>This page:</strong> the WebAssembly CPU solver runs on one thread here (wasm32 without threads). <button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" id="status-bench-run" type="button">Benchmark solver here</button> runs ${SOLVER_FACTS.cpu128.runs} runs × ${SOLVER_FACTS.cpu128.steps} steps at the current grid and reports median, min and max ms per step; the result stays in this page until reload and is included in the hardware report.</li>
        <li><strong>Hardware GPU data needed:</strong> <button class="spectrum-Button spectrum-Button--secondary spectrum-Button--sizeS oe-btn" id="status-hw-copy" type="button">Copy hardware report</button> copies this page's build, WebGL renderer string and last benchmark as JSON. On the desktop, <code>openember benchmark --backend gpu --grid 256 --runs 8 --steps 1 --substeps 1 --allow-large --json</code> prints machine, adapter, driver and range. The 30 fps at 256³, 60 fps viewport and real GPU items stay open until a real GPU run is sent.</li>
        <li id="status-bench-result">${esc(benchLineText())}</li>
        <li id="status-hw-note"></li>
      </ul></div>
    </div>`;
}

function benchStatsOf(samples, grid, steps) {
  const sorted = samples.slice().sort((a, b) => a - b);
  const mid = sorted.length >> 1;
  const median = sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
  const mean = samples.reduce((a, b) => a + b, 0) / samples.length;
  return {
    ok: true, grid, runs: samples.length, steps, backend: "wasm-cpu",
    device: "openember-core CPU reference solver (wasm32, one worker thread)",
    threads: 1, hardware_gpu: false,
    median_ms_per_step: +median.toFixed(3), min_ms_per_step: +sorted[0].toFixed(3),
    max_ms_per_step: +sorted[sorted.length - 1].toFixed(3), mean_ms_per_step: +mean.toFixed(3),
    run_ms_per_step: samples.map((v) => +v.toFixed(3)),
  };
}
function benchLineText() {
  const b = state.bench;
  if (!b) return "No benchmark in this page yet.";
  return `Benchmark here: ${b.grid}³, ${b.runs} runs × ${b.steps} steps, 1 wasm worker thread: median ${b.median_ms_per_step} ms/step, min ${b.min_ms_per_step}, max ${b.max_ms_per_step}, mean ${b.mean_ms_per_step}.`;
}
// Runs the page's own solver for `runs` × `steps` frames and returns the same
// fields as `openember benchmark --runs N --json` on the desktop CPU backend.
async function benchmarkSolver({ runs = 8, steps = 3 } = {}) {
  pause();
  runs = clamp(Math.round(Number(runs) || 8), 1, 100);
  steps = clamp(Math.round(Number(steps) || 3), 1, 20);
  let result;
  if (state.solver.enabled) {
    const r = await state.solver.client.call("benchmark", { runs, steps });
    adoptSolverReply(r);
    result = r.benchmark;
  } else {
    const samples = [];
    for (let i = 0; i < runs; i++) {
      const t0 = performance.now();
      state.engine.step(steps);
      if (state.secondActive && state.secondEngine) state.secondEngine.step(steps);
      samples.push((performance.now() - t0) / steps);
    }
    result = benchStatsOf(samples, state.engine.res(), steps);
    state.frame = state.engine.frame();
    state.fieldsDirty = true;
  }
  state.bench = result;
  state.lastRenderAt = 0;
  updateReadout();
  return result;
}
// JSON a reporter can paste into an issue: the web build, the WebGL adapter
// string, this page's grid and last benchmark, plus the desktop facts above.
function hardwareReport() {
  const st = api.status();
  return {
    name: "openember-web-hardware-report", version: 1,
    measuredAt: new Date().toISOString(), page: location.href,
    build: { ...state.build },
    renderer: { api: st.api, gpu: st.gpu || "", software: Boolean(st.software), floatFormat: st.floatFormat || "" },
    solver: { mode: st.solver.mode, threads: 1, backend: "wasm-cpu" },
    grid: { res: st.res, cells: st.cells },
    benchmark: state.bench,
    desktop: SOLVER_FACTS,
  };
}

// ---------- input events for the details panel ----------
function onDetailsInput(e) {
  const fileEl = e.target.closest("[data-node-file]");
  if (fileEl) {
    if (e.type !== "change") return;
    const file = fileEl.files && fileEl.files[0];
    const node = nodeById(Number(fileEl.dataset.nodeFile));
    fileEl.value = "";
    if (file && node) loadNodeImportFile(node, file);
    return;
  }
  const el = e.target.closest("[data-bind]");
  if (!el) return;
  if (el.dataset.gen !== String(state.detailsGen)) return; // event from a previous panel
  const spec = state.bindings[Number(String(el.dataset.bind).slice(1))];
  if (!spec) return;
  if (spec.kind === "range") {
    let raw = Number(el.value);
    if (!Number.isFinite(raw)) {
      if (e.type === "change") { el.value = String(+spec.get().toFixed(spec.decimals)); }
      return;
    }
    const value = +clamp(raw, spec.min, spec.max).toFixed(spec.decimals);
    const row = el.closest(".oe-row");
    row?.querySelectorAll("[data-bind]").forEach((other) => {
      if (other === el) return;
      if (other.type === "range") { other.value = String(value); syncSliderFill(other); }
      else if (document.activeElement !== other || e.type === "change") other.value = String(value);
    });
    if (spec.get() === value) return;
    // Coalesce rapid changes to the same row of the same node, never across nodes
    // (binding ids restart at b0 in every details panel).
    applyEdit(() => spec.set(value), { coalesce: `ctl:${state.selected?.kind}:${state.selected?.id ?? state.selected?.index}:${spec.label}` });
  } else if (spec.kind === "select") {
    if (e.type !== "change") return;
    const value = el.value;
    if (spec.get() === value) return;
    applyEdit(() => spec.set(value), { rerender: Boolean(spec.rerender) });
  } else if (spec.kind === "toggle") {
    if (e.type !== "change") return;
    const value = Boolean(el.checked);
    if (spec.get() === value) return;
    applyEdit(() => spec.set(value), { rerender: Boolean(spec.rerender) });
  } else if (spec.kind === "text") {
    if (e.type !== "change") return;
    const value = el.value;
    if (spec.get() === value) return;
    applyEdit(() => spec.set(value), {});
    refreshHdrStatus();
  } else if (spec.kind === "color") {
    if (e.type !== "input") return;
    const rgb = hexToRgb01(el.value);
    const cur = spec.get();
    if (cur.every((v, i) => Math.abs(v - rgb[i]) < 0.002)) return;
    applyEdit(() => spec.set(rgb), { coalesce: `col:${state.selected?.kind}:${state.selected?.id ?? state.selected?.index}:${spec.label}` });
  }
}
function onDetailsClick(e) {
  const ebtn = e.target.closest("[data-ecurve-action]");
  if (ebtn) {
    emitterCurveAction(ebtn.dataset.ecurveAction, ebtn.dataset.ecurveKind, ebtn.dataset.preset);
    return;
  }
  const btn = e.target.closest("[data-action]");
  if (!btn) return;
  const action = btn.dataset.action;
  if (action === "reset-camera") resetCamera();
  else if (action === "set-aov") setAov(btn.dataset.aov || "beauty");
  else if (action === "reset-node-defaults") {
    const node = state.selected?.kind === "node" ? nodeById(state.selected.id) : null;
    const schema = node ? NODE_SCHEMAS[node.type] : null;
    if (node && schema) {
      const ok = applyEdit(() => {
        for (const [k, v] of Object.entries(schema.defaults || {})) node[k] = clone(v);
      }, { rerender: true });
      if (ok) showToast(`${schema.label} reset to defaults.`);
    }
  }
  else if (action === "delete-selection") deleteSelection();
  else if (action === "select-node") { const id = Number(btn.dataset.nodeId); if (nodeById(id)) selectNode(id); }
}

// ---------- theme ----------
function applyTheme(mode) {
  const m = THEMES.includes(mode) ? mode : "dark";
  state.theme = m;
  document.documentElement.setAttribute("data-color-mode", m);
  try { localStorage.setItem("openember-web-theme", m); } catch (err) { /* ignore */ }
  const btn = $("#theme-toggle");
  if (btn) { btn.dataset.mode = m; btn.title = `Colour mode: ${m}. Click to change.`; }
  const ic = $("#theme-icon");
  if (ic) ic.innerHTML = icon(m === "dark" ? "moon" : m === "light" ? "sun" : "circle", 16);
}
function cycleTheme() {
  const i = THEMES.indexOf(state.theme);
  applyTheme(THEMES[(i + 1) % THEMES.length]);
}

// ---------- debug API for the check script ----------
function probeCanvas() {
  const c = $("#viewport");
  const t = document.createElement("canvas");
  t.width = 48; t.height = 32;
  const ctx = t.getContext("2d", { willReadFrequently: true });
  ctx.drawImage(c, 0, 0, 48, 32);
  const d = ctx.getImageData(0, 0, 48, 32).data;
  let sum = 0, max = 0, warm = 0, bright = 0, hash = 2166136261;
  const n = 48 * 32;
  for (let i = 0; i < d.length; i += 4) {
    const r = d[i], g = d[i + 1], b = d[i + 2];
    const l = (r + g + b) / 3;
    sum += l; if (l > max) max = l;
    if (l > 40) bright++;
    if (r > 60 && r > g * 1.22 && r > b * 1.45) warm++;
    hash = Math.imul(hash ^ r, 16777619);
    hash = Math.imul(hash ^ g, 16777619);
    hash = Math.imul(hash ^ b, 16777619);
  }
  return { w: 48, h: 32, mean: +(sum / n).toFixed(2), meanRaw: +(sum / n).toFixed(4), hash: hash >>> 0, max, brightPixels: bright, warmPixels: warm, total: n, canvasWidth: c.width, canvasHeight: c.height };
}
function fieldStats() {
  if (state.solver.enabled) return state.solver.stats || zeroStats();
  if (!state.engine || !state.engine.res()) return null;
  const f = state.engine.fields();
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
const api = {
  ready: null,
  version: () => state.build.version,
  status: () => ({
    ready: state.ready, loading: state.loading, preset: state.presetId, docName: state.project?.document?.name || "",
    frame: state.frame, playing: state.playing, view: state.view,
    res: state.engine?.res?.() || 0, cells: state.engine?.cells?.() || 0,
    api: state.renderer?.api || "none", software: Boolean(state.renderer?.software), gpu: state.renderer?.gpuName || "",
    floatFormat: state.renderer?.floatFormat || "", undo: state.undo.length, redo: state.redo.length,
    selected: state.selected ? { ...state.selected } : null,
    nodes: graph()?.nodes.length || 0, links: graph()?.links.length || 0, emitters: emitterNodes().length,
    substeps: state.substeps || 0, stepMs: +(state.stepMs || 0).toFixed(2), renderMs: +(state.renderMs || 0).toFixed(1), frameMs: +(state.frameMs || 0).toFixed(1), quality: state.web.quality,
    web: { ...state.web }, aov: state.web.aov, tonemap: state.web.tonemap,
    limits: state.limits || null, renderPost: state.renderer?.lastPost || null, rendererHdr: state.renderer?.postFormat || null, renderer: { mode: state.renderer?.mode || "main", fallbackError: state.rendererFallback || null, shadowBuildMs: +(state.renderer?.lastShadowBuildMs || 0).toFixed(2) },
    domains: (() => {
      const engine = state.engine;
      const worker = state.solver.enabled ? state.solver.domains : null;
      return {
        count: engine?.domainCount?.() || 0,
        view: worker?.view ?? engine?.domainView?.() ?? 0,
        stepped: worker?.stepped ?? engine?.domainsStepped?.() ?? 0,
        order: worker?.order ?? engine?.domainOrder?.() ?? [],
        stats: worker?.stats ?? engine?.domainStats?.() ?? [],
      };
    })(),
    theme: state.theme, camera: { ...effectiveFrameCamera() }, build: state.build, sprites: state.spriteCount || 0, volumeForces: state.engine?.volumeForces?.() || 0, forceCalls: state.solver.enabled ? (state.forceCalls || 0) : (state.engine?.forceCalls?.() || 0),
    solver: { mode: state.solver.enabled ? "worker" : "main", error: state.solver.error || null, lastSolveMs: state.solver.lastSolveMs ? +state.solver.lastSolveMs.toFixed(2) : null, busy: Boolean(state.busy || state.solver.stepPending || state.solver.wrapPending), second: Boolean(state.solver.enabled ? state.solver.second : state.secondActive) },
    guardLine: guardLineText(), checkReport: state.checkReport, solverFacts: SOLVER_FACTS, benchmark: state.bench,
    sim: (() => { const s = simNode(); return s ? { buoyancy: s.buoyancy, turbulence: s.turbulence, vorticity: s.vorticity_confinement, gravity: s.gravity, wind: s.wind, pressure_iterations: s.pressure_iterations, substeps: s.substeps, adaptive_substeps: s.adaptive_substeps, rk4: Boolean(s.rk4), mac_cormack: Boolean(s.mac_cormack) } : null; })(),
    scene: (() => { const r = renderNode() || {}; const gm = GROUND_PRESETS[String(r.ground_material)] ? String(r.ground_material) : "studio"; return { groundMaterial: gm, shadowCatcher: r.shadow_catcher === true, skyHdr: String(r.sky_hdr ?? ""), hdrOn: Boolean(state.hdrSlot.bands), hdrError: state.hdrSlot.error || "", hdrBands: state.hdrSlot.bands ? clone(state.hdrSlot.bands) : null }; })(),
  }),
  probe: probeCanvas,
  bridgeVersion: () => state.build.bridgeVersion,
  node: (id) => { const n = nodeById(Number(id)); return n ? clone(n) : null; },
  hdr: () => ({
    path: state.hdrSlot.path, loading: state.hdrSlot.loading, error: state.hdrSlot.error,
    bands: state.hdrSlot.bands ? clone(state.hdrSlot.bands) : null, status: hdrStatusText(),
    url: hdrUrlFor(state.hdrSlot.path),
  }),
  emitterCurves: () => {
    const node = selectedEmitterNode();
    const clip = state.emitterCurveClip || {};
    return {
      nodeId: node?.id ?? null,
      density: node ? ecCurve(node, "density") : null,
      temperature: node ? ecCurve(node, "temperature") : null,
      clip: { density: clip.density ? clone(clip.density) : null, temperature: clip.temperature ? clone(clip.temperature) : null },
      presets: clone(EMITTER_CURVE_PRESETS),
    };
  },
  gizmo: () => ({
    handles: (state.gizmoLayout?.handles || []).map((h) => ({ nodeId: h.nodeId, axis: h.axis, x: h.x, y: h.y })),
    colliders: (graph()?.nodes || []).filter((n) => n.type === "collider" || n.type === "cylinder_collider").map((n) => {
      const p = colliderParamsOf(n);
      return { id: n.id, kind: p.kind, position: p.position, size: p.size, radius: p.radius, preview: p.preview };
    }),
  }),
  fields: fieldStats,
  spritesAt: (time = 0) => { const s = state.engine.sprites(time); return { count: s.count, first: Array.from(s.data.slice(0, 11)) }; },
  timeline: () => {
    const tl = timelineOf();
    const value = buildTimelineParams();
    const path = timelinePathOf(value);
    const frame = tl ? clamp(Math.round(state.frame || 0), tl.start, tl.end) : (state.frame || 0);
    return { start: tl?.start ?? 0, end: tl?.end ?? 0, fps: tl?.fps ?? 60, looping: Boolean(tl?.looping), snap: tl ? tl.snap !== false : true, snapStep: tl?.snap_step ?? 1, loopIn: tl?.loop_in ?? null, loopOut: tl?.loop_out ?? null, loopRange: timelineLoopRange(), frame, path, scope: timelineScopeOf(value), selected: state.tlSelected ? { ...state.tlSelected } : null, value: timelineShownValue(path, frame), keys: tl ? clone(tl.keys) : [] };
  },
  timelineValue: (path, frame) => { const v = state.engine.timelineValue(path, frame); return Number.isFinite(v) ? v : null; },
  timelineTicks: () => Array.from(document.querySelectorAll("#tl-ticks .oe-tl-tick")).map((el) => ({ path: el.dataset.path, frame: Number(el.dataset.frame), scope: el.dataset.scope, selected: /selected/.test(el.className) })),
  curves: () => {
    const L = state.curveLayout;
    return {
      open: Boolean(state.curvesOpen), view: L?.view ? { start: +L.view.start.toFixed(2), end: +L.view.end.toFixed(2), zoomed: Boolean(L.view.zoomed) } : null, drawMs: L?.drawMs ?? null, samples: L?.samples ?? 0, w: L?.w ?? 0, h: L?.h ?? 0, x0: L?.x0 ?? 0, x1: L?.x1 ?? 0, plotW: (L?.x1 ?? 0) - (L?.x0 ?? 0), rowH: L?.rowH ?? 0,
      rows: (L?.rows || []).map((r) => ({ path: r.path, label: r.param.label, top: +r.top.toFixed(1), height: r.height, yMin: +r.yMin.toFixed(3), yMax: +r.yMax.toFixed(3), keys: r.keys.map((k) => ({ frame: k.origFrame, value: Number(k.value), interpolation: k.interpolation })) })),
      hits: (L?.hits || []).map((h) => h.kind === "key" ? { kind: "key", path: h.path, frame: h.frame, value: h.value, x: +h.x.toFixed(1), y: +h.y.toFixed(1) } : { kind: "handle", path: h.path, frame: h.frame, which: h.which, x: +h.x.toFixed(1), y: +h.y.toFixed(1), hf: h.hf, hv: h.hv }),
      listRows: Array.from(document.querySelectorAll("#tl-key-rows tr[data-frame]")).map((tr) => Number(tr.dataset.frame)),
      listKeys: Array.from(document.querySelectorAll("#tl-key-rows tr[data-frame]")).map((tr) => ({ path: tr.dataset.path || "", frame: Number(tr.dataset.frame) })),
      listScope: timelineScopeOf($("#tl-path")?.value),
      listLabel: document.querySelector(".oe-curves-table")?.getAttribute("aria-label") || "",
      canvasHeight: Math.round(document.querySelector("#tl-curve-canvas")?.getBoundingClientRect().height || 0),
    };
  },
  setCurvesOpen: (on) => setCurvesOpen(on),
  curveMenu: () => {
    const m = $("#tl-curve-menu");
    if (!m || m.hidden) return null;
    return { state: state.curveMenu ? { ...state.curveMenu } : null, items: Array.from(m.querySelectorAll("[data-curve-action]")).map((b) => ({ action: b.dataset.curveAction, disabled: b.disabled, current: /is-current/.test(b.className), text: b.textContent })) };
  },
  keyClip: () => (state.keyClip ? clone(state.keyClip) : null),
  seek: (frame) => seekFrame(frame),
  addKey: (path, frame, value) => {
    const tl = timelineOf(); if (!tl) return false;
    const f = clamp(Math.round(Number(frame) || 0), tl.start, tl.end);
    const ok = applyEdit(() => { timelineSetKey(path, f, Number(value)); }, { rerender: true });
    return ok && timelineOf().keys.some((k) => k.path === path && Number(k.frame) === f);
  },
  removeKey: (path, frame) => {
    const tl = timelineOf(); if (!tl) return false;
    const f = Math.round(Number(frame) || 0);
    const had = tl.keys.some((k) => k.path === path && Number(k.frame) === f);
    if (!had) return false;
    return applyEdit(() => { timelineRemoveKey(path, f); }, { rerender: true });
  },
  moveKey: (path, from, to) => {
    const tl = timelineOf(); if (!tl) return false;
    const a = Math.round(Number(from) || 0), b = Math.round(Number(to) || 0);
    if (!tl.keys.some((k) => k.path === path && Number(k.frame) === a)) return false;
    return applyEdit(() => timelineMoveKey(path, a, b), { rerender: true });
  },
  moveKeyValue: (path, from, to, value) => {
    const tl = timelineOf(); if (!tl) return false;
    const a = Math.round(Number(from) || 0);
    if (!tl.keys.some((k) => k.path === path && Number(k.frame) === a)) return false;
    return applyEdit(() => timelineMoveKeyValue(path, a, Math.round(Number(to) || 0), Number(value)), { rerender: true });
  },
  deleteSelectedKey: () => deleteSelectedTimelineKey(),
  setInterpolation: (path, frame, kind) => {
    const tl = timelineOf(); if (!tl) return false;
    const f = Math.round(Number(frame) || 0);
    if (!tl.keys.some((k) => k.path === path && Number(k.frame) === f)) return false;
    return applyEdit(() => timelineSetInterpolation(path, f, kind), { rerender: true });
  },
  look: lookFromRender,
  webLights: () => {
    const plan = webLightPlan(graph(), state.web.volumeLightsOff || {});
    return {
      limit: plan.limit, totalOn: plan.totalOn, skipped: plan.skipped,
      packedCount: plan.packed.length, packed: clone(plan.packed), skippedReasons: clone(plan.skippedReasons),
      nodes: plan.lightNodes.map((n) => ({
        id: n.id, type: n.type, name: n.name || "", kind: n.type === "volume_light" ? String(n.kind || "point") : (LIGHT_TYPE_LABELS[n.type] || n.type),
        on: lightIsOn(n) && state.web.volumeLightsOff?.[n.id] !== true,
        packed: plan.packed.some((p) => p.id === n.id),
        reason: plan.skippedReasons.find((r) => r.id === n.id)?.message || "",
      })),
    };
  },
  renderNow: async (opts = {}) => {
    state.busy = true;
    try {
      if (state.resetPending) {
        try { await state.resetPending; } catch (err) { /* reported below */ }
      }
      if (state.renderPending) {
        try { await state.renderPending; } catch (err) { /* reported below */ }
      }
      const t0 = performance.now();
      if (!opts.keepHistory) await state.renderer?.resetHistory?.();
      await drawNow(opts.time || 0, opts);
      state.renderDirty = false;
      const p = probeCanvas();
      const total = performance.now() - t0;
      const upload = state.lastFrame?.uploadMs ?? 0;
      p.uploadMs = +upload.toFixed(2);
      p.drawMs = +(total - upload).toFixed(2);
      p.frameMs = +total.toFixed(2);
      p.shadowBuildMs = +(state.renderer?.shadowBuildMsThisFrame || 0).toFixed(2);
      state.lastFrame = { ...(state.lastFrame || {}), frameMs: p.frameMs, uploadMs: p.uploadMs, drawMs: p.drawMs };
      p.rendererMode = state.renderer?.mode || "main";
      return p;
    } finally {
      state.busy = false;
    }
  },
  stepFrames: async (n = 1) => {
    pause();
    if (state.solver.enabled) { await stepSim(n); state.lastRenderAt = 0; updateReadout(); return state.frame; }
    stepSim(n); state.lastRenderAt = 0; updateReadout(); return state.frame;
  },
  // One solver step timed by whoever runs the solver (worker solve time, or
  // the main-thread call when the worker is off). Used by the cost checks.
  stepTimed: async (n = 1) => {
    pause();
    if (state.solver.enabled) {
      await stepSim(n);
      state.lastStepMs = state.solver.lastSolveMs;
      return { frame: state.frame, solveMs: state.solver.lastSolveMs, steps: n, mode: "worker" };
    }
    const t0 = performance.now();
    stepSim(n);
    state.lastStepMs = (performance.now() - t0) / Math.max(1, n);
    return { frame: state.frame, solveMs: state.lastStepMs, steps: n, mode: "main" };
  },
  setResolution: (r) => { applyEdit(() => { state.web.resolution = normalizeResolution(r); syncWeb(); }); return state.engine?.res?.() || 0; },
  selectNode: (id) => selectNode(Number(id)),
  addNode: (type) => addNodeOfType(String(type)),
  linkNodes: (fromId, toId) => linkNodes(fromId, toId),
  unlinkNodes: (fromId, toId) => unlinkNodes(fromId, toId),
  nodeList: () => (graph()?.nodes || []).map((n) => ({ id: n.id, type: n.type, name: n.name || "" })),
  nodeValue: (id) => {
    const node = nodeById(Number(id));
    if (!node) return null;
    return { type: node.type, frame: state.frame || 0, fps: nodeValueFps(), value: nodeMathValue(node) };
  },
  nodeImport: (id) => nodeImportSummary(id),
  meshView: () => meshViewSummary(),
  // Real grid-mesh parse cost at runtime: n x n vertices, 2*(n-1)^2 triangles.
  meshGridCost: (n) => {
    const size = Math.max(2, Math.min(1024, Math.round(Number(n) || 2)));
    const parts = [];
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) parts.push(`v ${(x / (size - 1)).toFixed(5)} ${(y / (size - 1)).toFixed(5)} 0`);
    for (let y = 0; y < size - 1; y++) for (let x = 0; x < size - 1; x++) {
      const a = y * size + x + 1, b = a + 1, c = a + size, d = c + 1;
      parts.push(`f ${a} ${b} ${d}`, `f ${a} ${d} ${c}`);
    }
    const text = parts.join("\n") + "\n";
    const t0 = performance.now();
    const geometry = parseObjGeometry(text);
    const parseMs = performance.now() - t0;
    return { n: size, vertices: size * size, triangles: geometry.triangleCount, objBytes: text.length, parsedBytes: geometry.sourceBytes, runtimeBytes: geometry.bytes, parseMs: +parseMs.toFixed(2) };
  },
  loadNodeImportBytes: (id, bytes, name) => loadNodeImportBytes(id, bytes, name),
  cameraState: () => ({ yaw: state.camera.yaw, pitch: state.camera.pitch, zoom: state.camera.zoom, fov: state.camera.fov }),
  linkList: () => (graph()?.links || []).map((l) => ({ from: l.from?.node, kind: l.from?.pin?.kind || "", to: l.to?.node })),
  modulatorWrites: () => genericWrites(graph(), state.frame || 0, nodeValueFps()).map((w) => ({ node: w.node, param: w.param, value: w.value })),
  solverProject: () => JSON.parse(projectWithModulation()),
  colourValue: (id) => colourNodeValue(graph(), Number(id)),
  // v0.76.0 item 2: pure desktop colour_map::apply feed result for fixtures;
  // with no graph argument it evaluates the live graph and Render node.
  colourLook: (fixtureGraph = null, renderId = null) => {
    const g = fixtureGraph || graph();
    const rid = renderId ?? (g?.nodes || []).find((n) => n.type === "render")?.id;
    if (rid === undefined || rid === null) return null;
    return colourLook(g, rid, { background_top: [0.1, 0.13, 0.17], background_bottom: [0.03, 0.04, 0.055], shade_colour: [0.88, 0.92, 0.96], shade_colour_on: 0 });
  },
  // v0.76.0 item 2: patch node rows through the same applyEdit/applyProject
  // path the inspector uses, so the Render look updates from the colour graph.
  updateNode: (id, patch) => {
    const node = nodeById(Number(id));
    if (!node || !patch || typeof patch !== "object") return null;
    const ok = applyEdit(() => { Object.assign(node, clone(patch)); }, { structural: true });
    return ok ? clone(node) : null;
  },
  volumeChain: () => volumeProcessingChain(graph()).map((p) => ({ id: p.id, type: p.type, kind: p.kind })),
  volumeChainFastPath: async (fastPath = "") => {
    const evaluated = clone(state.project.document).graph;
    applyGenericWrites(evaluated, state.frame || 0, nodeValueFps());
    const chain = volumeProcessingChain(evaluated);
    const time = (state.frame || 0) / Math.max(1, nodeValueFps());
    const maxCells = Number(state.volumeMaxCells) || VOLUME_CPU_MAX_CELLS;
    if (!state.solver.enabled || !state.solver.client) throw new Error("volumeChainFastPath needs the solver worker");
    const r = await state.solver.client.call("volume-chain", { chain, time, raw: solverRaw(), maxCells, fastPath: String(fastPath || "") });
    const stats = payloadFieldStats(r.payload);
    const hashes = payloadFieldHashes(r.payload);
    return { fastPath: String(fastPath || ""), processMs: +Number(r.processMs || 0).toFixed(2), cells: r.cells, applied: r.applied !== false, stats, hashes };
  },
  // v0.76.0 item 3: the pre-optimization kernels, for hash and time comparison.
  volumeChainReference: async () => {
    const evaluated = clone(state.project.document).graph;
    applyGenericWrites(evaluated, state.frame || 0, nodeValueFps());
    const chain = volumeProcessingChain(evaluated);
    const time = (state.frame || 0) / Math.max(1, nodeValueFps());
    const maxCells = Number(state.volumeMaxCells) || VOLUME_CPU_MAX_CELLS;
    if (!state.solver.enabled || !state.solver.client) throw new Error("volumeChainReference needs the solver worker");
    const r = await state.solver.client.call("volume-chain", { chain, time, raw: solverRaw(), maxCells, reference: true });
    const stats = payloadFieldStats(r.payload);
    const hashes = payloadFieldHashes(r.payload);
    return { reference: true, processMs: +Number(r.processMs || 0).toFixed(2), cells: r.cells, applied: r.applied !== false, stats, hashes };
  },
  volumeProcessing: () => ({ maxCells: Number(state.volumeMaxCells) || VOLUME_CPU_MAX_CELLS, defaultMaxCells: VOLUME_CPU_MAX_CELLS, chain: volumeProcessingChain(graph()).map((p) => ({ id: p.id, type: p.type, kind: p.kind })), last: state.volumePass || null, solverWorker: Boolean(state.solver.enabled), second: Boolean(state.solver.enabled ? state.solver.second : state.secondActive) }),
  sixPointTerms: (ray, lookOverride) => sixPointTerms(lookOverride ? { ...lookFromRender(), ...lookOverride } : lookFromRender(), ray || [0, 0, -1]),
  aovFallback: () => {
    const mode = aovView();
    const gl1 = state.renderer && state.renderer.api !== "webgl2";
    const supported = mode <= 3 || mode === 12 || mode === 13;
    return {
      aov: state.web.aov, mode,
      effectiveMode: gl1 ? (supported ? mode : 0) : mode,
      fallback: Boolean(gl1 && !supported),
      notice: aovNoteText(state.renderer && state.renderer.api, state.web.aov),
      fallbackAovs: GL1_FALLBACK_AOVS.slice(),
      fallbackNames: GL1_FALLBACK_NAMES,
    };
  },
  setVolumeLimit: (cells) => { state.volumeMaxCells = cells === null || cells === undefined ? VOLUME_CPU_MAX_CELLS : Math.min(128 * 128 * 128, Math.max(1, Math.trunc(Number(cells) || 0))); return state.volumeMaxCells; },
  benchmarkSolver,
  hardwareReport,
  loadPreset,
  saveProject,
  exportPngFrame,
  mp4Refusal: () => ({ available: false, message: MP4_EXPORT_REFUSAL }),
  exportMp4: () => { throw new Error(MP4_EXPORT_REFUSAL); },
  exportFlipbook,
  exportPngSequenceZip,
  exportExrFrame,
  exportExrLayersFrame,
  exportGif,
  exportGifFolder,
  exportExrLayersFolder,
  exportVdb,
  importVdbBytes,
  importVdbFile,
  importMeshBytes,
  importMeshFile,
  domainStats: () => state.solver.enabled ? (state.solver.domains?.stats || []) : (state.engine?.domainStats?.() || []),
  importSeedDomain,
  vdbTransform: () => ({ unitScale: state.web.vdbUnitScale, upAxis: state.web.vdbUpAxis }),
  exportParticles,
  exportParticlesRange,
  exportParticlesRangeZip,
  savedParticleZip: () => particleZipSummary(state.savedParticleZip),
  particleZipStorageError: () => state.particleZipStorageError || null,
  forgetSavedParticleZip,
};
window.__openember = api;

// ---------- events ----------
function bindEvents() {
  $("#btn-play").addEventListener("click", togglePlay);
  $("#btn-step").addEventListener("click", stepButton);
  $("#btn-reset").addEventListener("click", resetSim);
  $("#btn-undo").addEventListener("click", undo);
  $("#btn-redo").addEventListener("click", redo);
  $$(".oe-view-tab").forEach((b) => b.addEventListener("click", () => setView(Number(b.dataset.view))));
  $("#theme-toggle").addEventListener("click", cycleTheme);
  $("#btn-status").addEventListener("click", () => openModal("status"));
  $("#banner-status-link").addEventListener("click", () => openModal("status"));
  $("#status-body")?.addEventListener("click", async (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    if (btn.id === "status-bench-run") {
      btn.disabled = true;
      const line = $("#status-bench-result");
      if (line) line.textContent = "Measuring…";
      try {
        await benchmarkSolver({ runs: 8, steps: 3 });
        if (line) line.textContent = benchLineText();
      } catch (err) {
        if (line) line.textContent = "Benchmark failed: " + shortError(String((err && err.message) || err));
      }
      btn.disabled = false;
    } else if (btn.id === "status-hw-copy") {
      const text = JSON.stringify(hardwareReport(), null, 2) + "\n";
      let copied = false;
      try {
        if (navigator.clipboard && navigator.clipboard.writeText) { await navigator.clipboard.writeText(text); copied = true; }
      } catch (err) { copied = false; }
      if (!copied) {
        try {
          const ta = document.createElement("textarea"); ta.value = text; ta.style.position = "fixed"; ta.style.opacity = "0";
          document.body.appendChild(ta); ta.select(); copied = document.execCommand("copy"); ta.remove();
        } catch (err) { copied = false; }
      }
      const note = $("#status-hw-note");
      if (note) note.textContent = copied ? `Hardware report copied to the clipboard (${text.length} bytes).` : "Clipboard is not available here; the report is in window.__openember.hardwareReport().";
    }
  });
  $("#btn-export").addEventListener("click", () => { setFlash(""); openModal("export"); });
  $$("[data-close]").forEach((el) => el.addEventListener("click", closeModals));
  $("#btn-open").addEventListener("click", () => $("#file-open").click());
  $("#file-open").addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    if (file) openProjectFromFile(file).finally(() => { e.target.value = ""; });
  });
  $("#preset-select").addEventListener("change", (e) => { loadPreset(e.target.value); });

  $("#btn-add-emitter").addEventListener("click", addEmitter);
  $("#btn-add-node").addEventListener("click", () => { renderAddMenu(); openModal("add"); });
  $("#node-add-body").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-add-kind]");
    if (!btn) return;
    closeModals();
    addNodeOfType(btn.dataset.addKind);
  });
  $("#node-add-search")?.addEventListener("input", (e) => {
    const q = String(e.target.value || "").trim().toLowerCase();
    $$("#node-add-body .oe-add-card").forEach((card) => {
      const text = String(card.textContent || "").toLowerCase();
      card.hidden = Boolean(q) && !text.includes(q) && !String(card.dataset.addKind || "").replace(/_/g, " ").includes(q);
    });
    $$("#node-add-body .oe-add-group").forEach((group) => {
      const any = Array.from(group.querySelectorAll(".oe-add-card")).some((c) => !c.hidden);
      group.hidden = !any;
    });
  });
  $("#tl-scrub").addEventListener("input", () => {
    pause();
    const tl = timelineOf(); if (!tl) return;
    const frame = clamp(Math.round(Number($("#tl-scrub").value) || 0), tl.start, tl.end);
    const set = (id, text) => { const el = document.getElementById(id); if (el) el.textContent = text; };
    set("tl-frame", String(frame));
    const path = timelinePathOf($("#tl-path")?.value);
    const valEl = $("#tl-value");
    if (valEl && document.activeElement !== valEl) valEl.value = String(+timelineShownValue(path, frame).toFixed(3));
    const has = tl.keys.some((k) => k.path === path && Number(k.frame) === frame);
    set("tl-note", has ? `key on frame ${frame}` : "release to move the playhead");
    const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
    const rm = $("#tl-remove"); if (rm) rm.disabled = !(has || selected);
    const add = $("#tl-add"); if (add) add.textContent = has ? "Update key" : "Add key";
  });
  $("#tl-scrub").addEventListener("change", () => {
    const tl = timelineOf(); if (!tl) return;
    seekFrame(Number($("#tl-scrub").value) || 0);
  });
  $("#tl-path").addEventListener("change", () => {
    state.tlScope = timelineScopeOf($("#tl-path")?.value);
    state.tlSelected = null;
    updateTimelineUi(true);
  });
  $("#tl-add").addEventListener("click", () => timelineEditKey(true));
  $("#tl-remove").addEventListener("click", () => timelineEditKey(false));
  const keyFrameEl = $("#tl-key-frame");
  if (keyFrameEl) {
    keyFrameEl.addEventListener("keydown", (e) => {
      if (e.key === "Enter") { e.preventDefault(); moveSelectedTimelineKeyToFrame(keyFrameEl.value); keyFrameEl.blur(); }
      else if (e.key === "Escape") { e.preventDefault(); updateTimelineUi(true); keyFrameEl.blur(); }
    });
    keyFrameEl.addEventListener("change", () => { moveSelectedTimelineKeyToFrame(keyFrameEl.value); });
  }
  $("#tl-interp").addEventListener("change", () => {
    const tl = timelineOf();
    if (!tl) return;
    const path = timelinePathOf($("#tl-path")?.value);
    const selected = state.tlSelected && state.tlSelected.path === path ? state.tlSelected : null;
    const frame = selected ? selected.frame : clamp(Math.round(state.frame || 0), tl.start, tl.end);
    const kind = $("#tl-interp").value;
    if (!tl.keys.some((k) => k.path === path && Number(k.frame) === frame)) return;
    const ok = applyEdit(() => timelineSetInterpolation(path, frame, kind), { rerender: true });
    if (ok) showToast(`${timelineParam(path).label} key on frame ${frame}: ${kind}.`);
  });
  const curvesToggle = $("#tl-curves-toggle");
  if (curvesToggle) curvesToggle.addEventListener("click", () => setCurvesOpen(!state.curvesOpen));
  const copyBtn = $("#tl-copy-key");
  if (copyBtn) copyBtn.addEventListener("click", () => { copySelectedTimelineKey(); updateTimelineUi(true); });
  const pasteBtn = $("#tl-paste-key");
  if (pasteBtn) pasteBtn.addEventListener("click", () => { pasteTimelineKeyAtPlayhead(); updateTimelineUi(true); });
  const curveMenu = $("#tl-curve-menu");
  if (curveMenu) {
    curveMenu.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-curve-action]");
      if (!btn || btn.disabled) return;
      const action = btn.dataset.curveAction;
      const menuState = state.curveMenu;
      closeCurveMenu();
      const tl2 = timelineOf();
      if (!menuState || !tl2) return;
      const key = menuState.frame != null ? tl2.keys.find((k) => k.path === menuState.path && Number(k.frame) === Number(menuState.frame)) : null;
      if (action === "copy") {
        if (key) copyTimelineKey(menuState.path, key.frame);
      } else if (action === "paste") {
        pasteTimelineKey(menuState.path, state.frame || 0);
        return;
      } else if (action === "delete") {
        if (key) { focusCurveKey(menuState.path, key.frame); deleteSelectedTimelineKey(); }
      } else if (action.startsWith("interp:") && key) {
        const kind = action.slice(7);
        const param = curveParamInfo(menuState.path);
        const ok = applyEdit(() => timelineSetInterpolation(menuState.path, Number(key.frame), kind), { rerender: true });
        if (ok) { focusCurveKey(menuState.path, key.frame); showToast(`${param.label} key on frame ${key.frame}: ${kind}.`); }
      }
      updateTimelineUi(true);
    });
  }
  window.addEventListener("pointerdown", (e) => { const m = $("#tl-curve-menu"); if (m && !m.hidden && !e.target.closest("#tl-curve-menu") && !e.target.closest("#tl-curve-canvas")) closeCurveMenu(); }, true);
  window.addEventListener("blur", closeCurveMenu);
  const snapEl = $("#tl-snap");
  if (snapEl) snapEl.addEventListener("change", () => {
    const tl2 = timelineOf();
    if (!tl2 || Boolean(tl2.snap) === Boolean(snapEl.checked)) { updateTimelineUi(true); return; }
    const ok = applyEdit(() => { timelineOf().snap = Boolean(snapEl.checked); }, {});
    if (ok) showToast(`Snap ${snapEl.checked ? "on" : "off"}.`);
    updateTimelineUi(true);
  });
  const snapStepEl = $("#tl-snap-step");
  if (snapStepEl) snapStepEl.addEventListener("change", () => {
    const n = Math.round(Number(snapStepEl.value));
    const tl2 = timelineOf();
    if (!Number.isFinite(n) || n < 1 || !tl2) { updateTimelineUi(true); return; }
    const step = Math.max(1, n);
    if (tl2.snap_step === step) { updateTimelineUi(true); return; }
    const ok = applyEdit(() => { timelineOf().snap_step = step; }, {});
    if (ok) showToast(`Snap step: ${step} frame${step === 1 ? "" : "s"}.`);
    updateTimelineUi(true);
  });
  const bindLoopButton = (id, which) => {
    const el = $(id);
    if (!el) return;
    el.addEventListener("click", () => {
      const ok = applyEdit(() => timelineSetLoopMark(which), {});
      if (ok) {
        const loop = timelineLoopRange();
        showToast(loop ? `Loop area ${loop[0]}–${loop[1]}.` : "No loop area; playback uses the whole range.");
      }
      updateTimelineUi(true);
    });
  };
  bindLoopButton("#tl-loop-in", "in");
  bindLoopButton("#tl-loop-out", "out");
  bindLoopButton("#tl-loop-clear", "clear");
  $$(".oe-tl-loop-handle").forEach((handle) => {
    const which = handle.classList.contains("in") ? "in" : "out";
    let drag = null;
    handle.addEventListener("pointerdown", (ev) => {
      if (ev.button !== 0 || state.busy) return;
      const tl2 = timelineOf(), track = $("#tl-track");
      if (!tl2 || !track) return;
      ev.preventDefault(); ev.stopPropagation();
      const r = track.getBoundingClientRect();
      drag = { which, left: r.left, width: Math.max(1, r.width), start: tl2.start, end: tl2.end };
      state.loopDrag = drag;
      try { handle.setPointerCapture(ev.pointerId); } catch (err) { /* pointer capture is optional */ }
    });
    handle.addEventListener("pointermove", (ev) => {
      if (!drag || !state.loopDrag) return;
      const tl2 = timelineOf();
      if (!tl2) return;
      const f = timelineSnapFrame(drag.start + ((ev.clientX - drag.left) / drag.width) * (drag.end - drag.start));
      const a0 = tl2.loop_in ?? tl2.start, b0 = tl2.loop_out ?? tl2.end;
      if ((which === "in" && f === a0) || (which === "out" && f === b0)) return;
      const ok = applyEdit(() => timelineSetLoopRange(which, f), { coalesce: `loop-${which}`, rerender: false });
      if (ok) updateTimelineUi(true);
    });
    const endLoopDrag = (ev, commit) => {
      if (!drag) return;
      drag = null; state.loopDrag = null;
      if (commit) {
        const loop = timelineLoopRange();
        showToast(loop ? `Loop area ${loop[0]}–${loop[1]}.` : "No loop area; playback uses the whole range.");
      }
      updateTimelineUi(true);
    };
    handle.addEventListener("pointerup", (ev) => endLoopDrag(ev, true));
    handle.addEventListener("pointercancel", (ev) => endLoopDrag(ev, false));
  });
  const zoomResetBtn = $("#tl-curve-reset-zoom");
  if (zoomResetBtn) zoomResetBtn.addEventListener("click", () => { state.curveView = null; renderCurveEditor(); });
  const resetHandlesBtn = $("#tl-reset-handles");
  if (resetHandlesBtn) resetHandlesBtn.addEventListener("click", () => {
    const tl2 = timelineOf();
    const sel = state.tlSelected;
    if (!tl2 || !sel) return;
    const ok = applyEdit(() => timelineResetHandles(sel.path, sel.frame), { rerender: true });
    if (ok) { showToast(`Reset ${curveParamInfo(sel.path).label} key on frame ${sel.frame} to automatic handles.`); updateTimelineUi(true); }
  });
  const keyRows = $("#tl-key-rows");
  if (keyRows) {
    keyRows.addEventListener("change", (e) => {
      const el = e.target.closest("[data-field]");
      const tr = e.target.closest("tr[data-frame]");
      if (!el || !tr) return;
      const tl = timelineOf();
      const path = tr.dataset.path || timelinePathOf($("#tl-path")?.value);
      if (!tl) return;
      const frame = Number(tr.dataset.frame);
      const param = curveParamInfo(path);
      const key = tl.keys.find((k) => k.path === path && Number(k.frame) === frame);
      if (!key) return;
      const field = el.dataset.field;
      if (field === "frame") {
        const n = Number(el.value);
        if (!Number.isFinite(n)) { updateTimelineUi(true); return; }
        const to = clamp(Math.round(n), tl.start, tl.end);
        if (to === frame) { updateTimelineUi(true); return; }
        if (tl.keys.some((k) => k !== key && k.path === path && Number(k.frame) === to)) {
          showToast(`Frame ${to} already has a ${param.label} key.`, "error");
          updateTimelineUi(true);
          return;
        }
        const ok = applyEdit(() => timelineMoveKey(path, frame, to), { rerender: true });
        if (ok) {
          state.tlSelected = { path, frame: to };
          showToast(`Moved ${param.label} key from frame ${frame} to frame ${to}.`);
          updateTimelineUi(true);
        }
      } else if (field === "value") {
        const v = Number(el.value);
        if (!Number.isFinite(v)) { updateTimelineUi(true); return; }
        if (Math.abs(Number(key.value) - v) < 1e-9) { updateTimelineUi(true); return; }
        const ok = applyEdit(() => timelineMoveKeyValue(path, frame, frame, v), { rerender: true });
        if (ok) {
          state.tlSelected = { path, frame };
          showToast(`Set ${param.label} key on frame ${frame} to ${+v.toFixed(3)}.`);
          updateTimelineUi(true);
        }
      } else if (field === "interp") {
        if (key.interpolation === el.value) { updateTimelineUi(true); return; }
        const ok = applyEdit(() => timelineSetInterpolation(path, frame, el.value), { rerender: true });
        if (ok) {
          state.tlSelected = { path, frame };
          showToast(`${param.label} key on frame ${frame}: ${el.value}.`);
          updateTimelineUi(true);
        }
      }
    });
    keyRows.addEventListener("click", (e) => {
      const tr = e.target.closest("tr[data-frame]");
      if (!tr) return;
      const path = tr.dataset.path || timelinePathOf($("#tl-path")?.value);
      const frame = Number(tr.dataset.frame);
      const btn = e.target.closest("[data-action]");
      if (btn) {
        if (btn.dataset.action === "jump") { selectTimelineKey(path, frame); seekFrame(frame); updateTimelineUi(true); }
        else if (btn.dataset.action === "delete") { state.tlSelected = { path, frame }; deleteSelectedTimelineKey(); }
        return;
      }
      if (e.target.closest("input, select, button")) return;
      // Pointer click on a row selects its key and focuses the row for keyboard use.
      selectTimelineKey(path, frame);
      const again = Array.from(keyRows.querySelectorAll("tr[data-frame]")).find((row) => row.dataset.path === path && Number(row.dataset.frame) === frame);
      if (again) again.focus();
    });
    keyRows.addEventListener("keydown", (e) => {
      const tr = e.target.closest("tr[data-frame]");
      if (!tr || e.target !== tr) return;
      const path = tr.dataset.path || timelinePathOf($("#tl-path")?.value);
      const frame = Number(tr.dataset.frame);
      if (e.key === "Enter") {
        e.preventDefault(); e.stopPropagation();
        selectTimelineKey(path, frame);
        seekFrame(frame);
        updateTimelineUi(true);
        const again = Array.from(keyRows.querySelectorAll("tr[data-frame]")).find((row) => row.dataset.path === path && Number(row.dataset.frame) === frame);
        if (again) again.focus();
      } else if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault(); e.stopPropagation();
        state.tlSelected = { path, frame };
        deleteSelectedTimelineKey();
      } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault(); e.stopPropagation();
        const all = Array.from(keyRows.querySelectorAll("tr[data-frame]"));
        const idx = all.indexOf(tr);
        const next = all[idx + (e.key === "ArrowDown" ? 1 : -1)];
        if (next) {
          selectTimelineKey(next.dataset.path || path, Number(next.dataset.frame));
          const again = Array.from(keyRows.querySelectorAll("tr[data-frame]")).find((row) => row.dataset.path === next.dataset.path && Number(row.dataset.frame) === Number(next.dataset.frame));
          if (again) again.focus();
        }
      }
    });
  }
  const curveCanvas = $("#tl-curve-canvas");
  if (curveCanvas) {
    const pointOf = (ev) => {
      const r = curveCanvas.getBoundingClientRect();
      const L = state.curveLayout;
      return { x: ((ev.clientX - r.left) / Math.max(1, r.width)) * (L?.w || r.width), y: ((ev.clientY - r.top) / Math.max(1, r.height)) * (L?.h || r.height) };
    };
    curveCanvas.addEventListener("pointerdown", (ev) => {
      if (ev.button !== 0 || state.busy) return;
      const L = state.curveLayout;
      if (!L) return;
      const p = pointOf(ev);
      let hit = (L.hits || []).find((h) => h.kind === "handle" && Math.hypot(h.x - p.x, h.y - p.y) <= 9);
      if (!hit) {
        const near = (L.hits || []).filter((h) => h.kind === "key").sort((a, b) => Math.hypot(a.x - p.x, a.y - p.y) - Math.hypot(b.x - p.x, b.y - p.y));
        if (near.length && Math.hypot(near[0].x - p.x, near[0].y - p.y) <= 9) hit = near[0];
      }
      if (!hit) {
        if (p.x >= L.x0 && p.x <= L.x1 && p.y >= 4 && p.y <= L.h - 4) {
          ev.preventDefault();
          try { curveCanvas.setPointerCapture(ev.pointerId); } catch (err) { /* pointer capture is optional */ }
          const view = L.view || { start: 0, end: 0 };
          state.curvePan = { startX: p.x, plotW: Math.max(1, L.x1 - L.x0), viewStart: view.start, viewEnd: view.end, moved: false };
        }
        return;
      }
      ev.preventDefault();
      try { curveCanvas.setPointerCapture(ev.pointerId); } catch (err) { /* pointer capture is optional */ }
      if (hit.kind === "key") {
        selectTimelineKey(hit.path, hit.frame);
        const row = state.curveLayout?.rows.find((r) => r.path === hit.path) || L.rows.find((r) => r.path === hit.path);
        if (!row) return;
        state.curveDrag = { kind: "key", path: hit.path, fromFrame: hit.frame, frame: hit.frame, value: hit.value, startX: p.x, startY: p.y, row, moved: false };
      } else {
        state.tlSelected = { path: hit.path, frame: hit.frame };
        updateTimelineUi(true);
        const k = hit.row.keys.find((o) => Number(o.origFrame) === Number(hit.frame));
        state.curveDrag = { kind: "handle", path: hit.path, fromFrame: hit.frame, which: hit.which, dx: 0, dy: 0, minDx: hit.minDx, maxDx: hit.maxDx, startX: p.x, startY: p.y, row: hit.row, moved: false, keyFrame: k ? Number(k.frame) : Number(hit.frame), keyValue: k ? Number(k.value) : 0 };
      }
    });
    const onCurveMove = (ev) => {
      const drag = state.curveDrag;
      if (!drag) {
        const pan = state.curvePan;
        if (!pan || state.busy) return;
        const p = pointOf(ev);
        const dx = p.x - pan.startX;
        if (!pan.moved && Math.abs(dx) < 3) return;
        pan.moved = true;
        const tl2 = timelineOf();
        if (!tl2) return;
        const vSpan = pan.viewEnd - pan.viewStart;
        const s = clamp(pan.viewStart - (dx / pan.plotW) * vSpan, tl2.start, tl2.end - vSpan);
        const e = s + vSpan;
        state.curveView = (s <= tl2.start + 1e-6 && e >= tl2.end - 1e-6) ? null : { start: s, end: e };
        renderCurveEditor();
        return;
      }
      const p = pointOf(ev);
      if (!drag.moved && Math.hypot(p.x - drag.startX, p.y - drag.startY) > 3) drag.moved = true;
      if (!drag.moved) return;
      const param = drag.row.param;
      const read = $("#tl-curve-read");
      if (drag.kind === "key") {
        const f = timelineSnapFrame(drag.row.frameAt(p.x));
        const lo = param.fallback ? -1000 : param.min;
        const hi = param.fallback ? 1000 : param.max;
        const v = clamp(quantizeValue(drag.row.valueAt(p.y), param), Math.max(lo, drag.row.yMin), Math.min(hi, drag.row.yMax));
        drag.frame = f;
        drag.value = v;
        if (read) read.textContent = `${param.label}: frame ${f} = ${+v.toFixed(3)}`;
      } else {
        const f = drag.row.frameAt(p.x);
        const v = drag.row.valueAt(p.y);
        let dx = clamp(f - drag.keyFrame, drag.minDx, drag.maxDx);
        let dy = v - drag.keyValue;
        dx = Math.round(dx * 100) / 100;
        dy = Math.round(dy * 1000) / 1000;
        drag.dx = dx;
        drag.dy = dy;
        if (read) read.textContent = `${drag.which === "out" ? "Out" : "In"} handle: ${dx} frames, ${dy} value`;
      }
      renderCurveEditor();
    };
    const endCurveDrag = (commit) => {
      const drag = state.curveDrag;
      if (!drag) return;
      state.curveDrag = null;
      if (commit && drag.moved) {
        const tl2 = timelineOf();
        if (tl2) {
          const param = drag.row.param;
          if (drag.kind === "key") {
            const ok = applyEdit(() => timelineMoveKeyValue(drag.path, drag.fromFrame, drag.frame, drag.value), { rerender: true });
            if (ok) {
              state.tlSelected = { path: drag.path, frame: drag.frame };
              showToast(`Moved ${param.label} key to frame ${drag.frame} = ${+drag.value.toFixed(3)}.`);
            } else {
              showToast(`Frame ${drag.frame} already has a ${param.label} key.`, "error");
            }
          } else {
            const ok = applyEdit(() => timelineSetHandle(drag.path, drag.fromFrame, drag.which === "out", [drag.dx, drag.dy]), { rerender: true });
            if (ok) {
              state.tlSelected = { path: drag.path, frame: drag.fromFrame };
              showToast(`${param.label} ${drag.which === "out" ? "out" : "in"} handle: ${drag.dx} frames, ${drag.dy} value.`);
            }
          }
        }
      }
      updateTimelineUi(true);
    };
    curveCanvas.addEventListener("pointermove", onCurveMove);
    curveCanvas.addEventListener("pointerup", () => { state.curvePan = null; endCurveDrag(true); });
    curveCanvas.addEventListener("pointercancel", () => { state.curvePan = null; endCurveDrag(false); });
    curveCanvas.addEventListener("wheel", (ev) => {
      const L = state.curveLayout, tl2 = timelineOf();
      if (!L || !tl2 || state.busy) return;
      const p = pointOf(ev);
      if (p.x < L.x0 || p.x > L.x1) return;
      ev.preventDefault();
      const v = L.view || { start: tl2.start, end: tl2.end };
      const vSpan = Math.max(1, v.end - v.start), full = Math.max(1, tl2.end - tl2.start);
      const frac = clamp((p.x - L.x0) / Math.max(1, L.x1 - L.x0), 0, 1);
      const dir = Math.sign(ev.deltaY || ev.deltaX) || 1;
      let s, e;
      if (ev.shiftKey) {
        s = clamp(v.start + dir * vSpan * 0.1, tl2.start, tl2.end - vSpan); e = s + vSpan;
      } else {
        const newSpan = clamp(vSpan * (dir < 0 ? 0.8 : 1.25), Math.min(4, full), full);
        const anchor = v.start + frac * vSpan;
        s = clamp(anchor - frac * newSpan, tl2.start, tl2.end - newSpan); e = s + newSpan;
      }
      state.curveView = (s <= tl2.start + 1e-6 && e >= tl2.end - 1e-6) ? null : { start: s, end: e };
      renderCurveEditor();
    }, { passive: false });
    curveCanvas.addEventListener("contextmenu", (ev) => {
      ev.preventDefault();
      const L = state.curveLayout;
      if (!L || state.busy) return;
      const p = pointOf(ev);
      const nearKey = (L.hits || []).find((h) => h.kind === "key" && Math.hypot(h.x - p.x, h.y - p.y) <= 10) || null;
      if (nearKey) selectTimelineKey(nearKey.path, nearKey.frame);
      openCurveMenu(ev.clientX, ev.clientY, nearKey, p);
    });
    curveCanvas.addEventListener("dblclick", (ev) => {
      const L = state.curveLayout, tl2 = timelineOf();
      if (!L || !tl2 || state.busy) return;
      const p = pointOf(ev);
      const row = L.rows.find((r) => p.y >= r.top && p.y <= r.top + r.height);
      if (!row) return;
      const frame = timelineSnapFrame(row.frameAt(p.x));
      const param = row.param;
      const lo = param.fallback ? -1000 : param.min;
      const hi = param.fallback ? 1000 : param.max;
      const value = clamp(quantizeValue(row.valueAt(p.y), param), lo, hi);
      const interpSel = $("#tl-interp");
      const interp = TIMELINE_INTERPS.includes(interpSel?.value) ? interpSel.value : "linear";
      const ok = applyEdit(() => timelineSetKey(row.path, frame, value, interp), { rerender: true });
      if (ok) {
        state.tlSelected = { path: row.path, frame };
        showToast(`Keyed ${param.label} = ${+value.toFixed(3)} on frame ${frame}.`);
        selectTimelineKey(row.path, frame);
      }
    });
  }
  $("#btn-delete").addEventListener("click", deleteSelection);
  $("#btn-fit").addEventListener("click", fitGraph);

  const details = $("#details");
  details.addEventListener("input", onDetailsInput);
  details.addEventListener("change", onDetailsInput);
  details.addEventListener("click", onDetailsClick);
  details.addEventListener("pointerdown", onEmitterCurvePointerDown);
  details.addEventListener("pointermove", onEmitterCurvePointerMove);
  details.addEventListener("pointerup", onEmitterCurvePointerUp);
  details.addEventListener("pointercancel", onEmitterCurvePointerUp);
  details.addEventListener("dblclick", onEmitterCurveDblClick);
  details.addEventListener("contextmenu", onEmitterCurveContextMenu);

  $$(".oe-mobile-tab").forEach((b) => b.addEventListener("click", () => {
    state.mobilePanel = b.dataset.mobilePanel;
    const main = $("#main");
    main.dataset.mobilePanel = state.mobilePanel;
    // On a wide screen both panels stay visible; the tab picks the taller one.
    main.dataset.panelFocus = state.mobilePanel;
    $$(".oe-mobile-tab").forEach((t) => { t.classList.toggle("is-active", t === b); t.setAttribute("aria-selected", t === b ? "true" : "false"); });
    requestAnimationFrame(() => { fitGraph(); resizeCanvas(); state.renderDirty = true; });
  }));

  // Graph pointer handling.
  const svg = $("#graph");
  svg.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" && e.button !== 0) return;
    const portEl = e.target.closest("[data-port]");
    const nodeEl = e.target.closest("[data-node]");
    const linkEl = e.target.closest("[data-link]");
    const pt = svgPoint(e);
    if (portEl && portEl.dataset.port === "out") {
      e.preventDefault();
      const srcId = Number(portEl.dataset.node);
      const src = nodeById(srcId);
      if (!src) return;
      try { svg.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
      state.wire = { srcId, x2: pt.gx, y2: pt.gy };
      state.graphDrag = null;
      renderGraph();
      return;
    }
    if (nodeEl) {
      e.preventDefault();
      const id = Number(nodeEl.dataset.node);
      const node = nodeById(id);
      if (!node) return;
      try { svg.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
      selectNode(id);
      state.graphDrag = { mode: "node", id, start: pt, orig: [...node.canvas], moved: false };
      return;
    }
    if (linkEl) {
      e.preventDefault();
      selectLink(Number(linkEl.dataset.link));
      return;
    }
    try { svg.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
    svg.classList.add("is-panning");
    state.graphDrag = { mode: "pan", start: pt, orig: { ...state.graphView } };
  });
  svg.addEventListener("pointermove", (e) => {
    const pt = svgPoint(e);
    if (state.wire) {
      updateWire(pt.gx, pt.gy);
      return;
    }
    const drag = state.graphDrag;
    if (!drag) return;
    if (drag.mode === "pan") {
      state.graphView.tx = drag.orig.tx + (pt.sx - drag.start.sx);
      state.graphView.ty = drag.orig.ty + (pt.sy - drag.start.sy);
      applyGraphTransform();
    } else if (drag.mode === "node") {
      const node = nodeById(drag.id);
      if (!node) return;
      node.canvas = [round2(drag.orig[0] + (pt.gx - drag.start.gx)), round2(drag.orig[1] + (pt.gy - drag.start.gy))];
      if (Math.abs(pt.sx - drag.start.sx) + Math.abs(pt.sy - drag.start.sy) > 3) drag.moved = true;
      renderGraph();
    }
  });
  const endGraphDrag = (e) => {
    if (state.wire) {
      const wire = state.wire;
      state.wire = null;
      const under = document.elementFromPoint(e.clientX, e.clientY);
      const inPort = under && under.closest ? under.closest('[data-port="in"]') : null;
      state.graphDrag = null;
      if (inPort && e.type !== "pointercancel") tryConnect(wire.srcId, Number(inPort.dataset.node));
      else renderGraph();
      return;
    }
    if (state.graphDrag) { state.graphDrag = null; svg.classList.remove("is-panning"); }
  };
  svg.addEventListener("pointerup", endGraphDrag);
  svg.addEventListener("pointercancel", endGraphDrag);
  svg.addEventListener("wheel", (e) => {
    e.preventDefault();
    const pt = svgPoint(e);
    const factor = Math.exp(-e.deltaY * 0.0012);
    const k = clamp(state.graphView.k * factor, 0.25, 2.5);
    const tx = pt.sx - (pt.sx - state.graphView.tx) * (k / state.graphView.k);
    const ty = pt.sy - (pt.sy - state.graphView.ty) * (k / state.graphView.k);
    state.graphView = { tx, ty, k };
    applyGraphTransform();
  }, { passive: false });

  // Export dialog.
  $("#btn-export-png").addEventListener("click", async () => {
    const btn = $("#btn-export-png");
    const [w, h] = String($("#export-size").value).split("x").map(Number);
    btn.disabled = true; setFlash("Rendering the frame…", "warn");
    try {
      const blob = await exportPngFrame(w, h);
      setFlash(`Saved a ${w} × ${h} PNG (${Math.round(blob.size / 1024)} KB) at frame ${state.frame}.`, "ok");
    } catch (err) { setFlash("PNG export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-flipbook").addEventListener("click", async () => {
    const btn = $("#btn-export-flipbook");
    const stride = Number($("#flip-stride").value) || 4;
    btn.disabled = true; setFlash("Rendering 16 tiles…", "warn");
    try {
      const blob = await exportFlipbook(stride);
      setFlash(`Saved a 4 × 4 flipbook (1920 × 1080, ${Math.round(blob.size / 1024)} KB). The simulation advanced ${15 * stride} frames.`, "ok");
    } catch (err) { setFlash("Flipbook export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-zip").addEventListener("click", async () => {
    const btn = $("#btn-export-zip");
    const [w, h] = String($("#export-zip-size").value).split("x").map(Number);
    const count = Number($("#export-zip-frames").value) || 4;
    btn.disabled = true; setFlash(`Rendering ${count} PNG frames…`, "warn");
    try {
      const out = await exportPngSequenceZip(w, h, count);
      setFlash(`Saved a ${count}-frame ZIP (${w} × ${h}, ${Math.round(out.blob.size / 1024)} KB) with manifest.json, frames ${out.manifest.startFrame}–${out.manifest.endFrame}.`, "ok");
    } catch (err) { setFlash("ZIP export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-seq-folder").addEventListener("click", async () => {
    const [w, h] = String($("#export-seq-size").value).split("x").map(Number);
    const count = Number($("#export-seq-frames").value) || 3;
    const enc = sequenceEncoding();
    setSequenceBusy(true);
    setSequenceProgress("Wait for the folder choice…");
    setFlash(`Rendering ${count} ${enc.label} frames to a folder…`, "warn");
    try {
      const out = await exportSequenceFolder(w, h, count, enc);
      setFlash(`Saved ${out.frameCount} ${enc.label} frame(s) (${w} × ${h}) to the chosen folder with manifest.json${out.resumed ? `, resumed after ${out.resumed} kept frame(s)` : ""}${out.cancelled ? ", cancelled" : ""}.`, out.cancelled ? "warn" : "ok");
      setSequenceProgress(out.cancelled ? "Cancelled; manifest.json written" : `Done: ${out.frameCount} frame(s)`);
    } catch (err) {
      setFlash("Sequence export failed: " + shortError(err.message), "error");
      setSequenceProgress("Failed");
    } finally { setSequenceBusy(false); }
  });
  $("#btn-export-seq-zip").addEventListener("click", async () => {
    const [w, h] = String($("#export-seq-size").value).split("x").map(Number);
    const count = Number($("#export-seq-frames").value) || 3;
    const enc = sequenceEncoding();
    setSequenceBusy(true);
    setFlash(`Rendering ${count} ${enc.label} frames…`, "warn");
    try {
      const out = await exportSequenceZip(w, h, count, enc);
      setFlash(`Saved a ${out.frameCount}-frame ${enc.label} ZIP (${w} × ${h}, ${Math.round(out.blob.size / 1024)} KB) with manifest.json, frames ${out.manifest.start}–${out.manifest.end}${out.cancelled ? ", cancelled" : ""}.`, out.cancelled ? "warn" : "ok");
      setSequenceProgress(out.cancelled ? "Cancelled; manifest.json written" : `Done: ${out.frameCount} frame(s)`);
    } catch (err) {
      setFlash("Sequence export failed: " + shortError(err.message), "error");
      setSequenceProgress("Failed");
    } finally { setSequenceBusy(false); }
  });
  $("#btn-export-seq-cancel").addEventListener("click", () => {
    state.sequenceCancel = true;
    setSequenceProgress("Cancelling after the current frame…");
  });
  if (!sequenceFolderSupported()) {
    const folderBtn = $("#btn-export-seq-folder");
    if (folderBtn) {
      folderBtn.disabled = true;
      folderBtn.title = "This browser has no folder picker; use Download ZIP or a browser with the File System Access API";
    }
  }
  $("#btn-export-exr").addEventListener("click", async () => {
    const btn = $("#btn-export-exr");
    const [w, h] = String($("#export-exr-size").value).split("x").map(Number);
    const bitDepth = Number($("#export-exr-depth").value) === 16 ? 16 : 32;
    btn.disabled = true; setFlash("Encoding the EXR frame…", "warn");
    try {
      const out = await exportExrFrame(w, h, bitDepth);
      setFlash(`Saved a ${w} × ${h} EXR (${Math.round(out.blob.size / 1024)} KB, ${h * 4} scanlines, A/B/G/R ${out.bitDepth === 16 ? "half-float 16-bit" : "float32"}).`, "ok");
    } catch (err) { setFlash("EXR export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-exr-layers").addEventListener("click", async () => {
    const btn = $("#btn-export-exr-layers");
    const [w, h] = String($("#export-exr-layers-size").value).split("x").map(Number);
    btn.disabled = true; setFlash("Encoding the multi-layer EXR…", "warn");
    try {
      const out = await exportExrLayersFrame(w, h);
      setFlash(`Saved a ${w} × ${h} multi-layer EXR (${Math.round(out.blob.size / 1024)} KB, ${out.layers.length} AOV layers, A/B/G/R float32).`, "ok");
    } catch (err) { setFlash("Layer EXR export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-gif").addEventListener("click", async () => {
    const btn = $("#btn-export-gif");
    const [w, h] = String($("#export-gif-size").value).split("x").map(Number);
    const count = Number($("#export-gif-frames").value) || 6;
    const fps = Number($("#export-gif-fps").value) || 12;
    btn.disabled = true; setFlash(`Rendering a ${count}-frame GIF…`, "warn");
    try {
      const out = await exportGif(w, h, count, fps);
      setFlash(`Saved a ${w} × ${h} animated GIF (${Math.round(out.blob.size / 1024)} KB, ${out.frames} frames at ${out.fps} fps).`, "ok");
    } catch (err) { setFlash("GIF export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-exr-layers-folder")?.addEventListener("click", async () => {
    const btn = $("#btn-export-exr-layers-folder");
    btn.disabled = true; setFlash("Rendering multi-layer EXR frames into the chosen folder…", "warn");
    try {
      const out = await exportExrLayersFolder();
      setFlash(`Saved ${out.frameCount} multi-layer EXR frame(s) to the chosen folder with ${rangeManifestPath(out.spec.name)}${out.resumed ? `, resumed after ${out.resumed} kept frame(s)` : ""}.`, "ok");
    } catch (err) { setFlash("Layer EXR folder export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-gif-folder")?.addEventListener("click", async () => {
    const btn = $("#btn-export-gif-folder");
    btn.disabled = true; setFlash("Encoding the GIF into the chosen folder…", "warn");
    try {
      const out = await exportGifFolder();
      setFlash(`Saved ${out.spec.file} (${Math.round(out.bytes / 1024)} KB) to the chosen folder with ${rangeManifestPath(out.spec.name)}${out.resumed ? ", resumed from the kept GIF" : ""}.`, "ok");
    } catch (err) { setFlash("GIF folder export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  if (!sequenceFolderSupported()) {
    for (const id of ["#btn-export-exr-layers-folder", "#btn-export-gif-folder"]) {
      const button = $(id);
      if (button) {
        button.disabled = true;
        button.title = "This browser has no folder picker; use Download or a browser with the File System Access API";
      }
    }
  }
  $("#export-vdb-unit-scale")?.addEventListener("change", (e) => {
    const value = Number(e.target.value);
    if (Number.isFinite(value) && value > 0) state.web.vdbUnitScale = value;
  });
  $("#export-vdb-up-axis")?.addEventListener("change", (e) => {
    state.web.vdbUpAxis = String(e.target.value).toLowerCase() === "z" ? "z" : "y";
  });
  $("#btn-export-vdb").addEventListener("click", async () => {
    const btn = $("#btn-export-vdb");
    btn.disabled = true; setFlash("Encoding the OpenVDB volume…", "warn");
    try {
      const out = await exportVdb();
      const r = out.report;
      setFlash(`Saved ${docName()}.vdb (${Math.round(out.blob.size / 1024)} KB): ${r.ok ? "valid OpenVDB" : "header check failed"} — ${r.note}; unit scale ${out.unitScale}, ${out.upAxis.toUpperCase()} up.`, r.ok ? "ok" : "error");
    } catch (err) { setFlash("VDB export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-import-vdb")?.addEventListener("click", () => $("#file-vdb-import")?.click());
  $("#file-vdb-import")?.addEventListener("change", async (e) => {
    const file = e.target.files && e.target.files[0];
    if (!file) return;
    const btn = $("#btn-import-vdb");
    if (btn) btn.disabled = true;
    setFlash(`Importing ${file.name}…`, "warn");
    try {
      const out = await importVdbFile(file);
      const i = out.info;
      const sum = Number(i.density?.sum ?? 0);
      const into = i.seeded_domain ? ` into domain ${Number(i.domain) + 1} (${i.domain_name})` : "";
      setFlash(`Imported ${file.name}${into}: ${i.grids.join(", ")}; density sum ${sum.toFixed(2)}; unit scale ${Number(Number(i.unit_scale).toPrecision(6))}, ${String(i.up_axis).toUpperCase()} up, source cell ${Number(i.source.cell_size).toFixed(4)} m.`, "ok");
    } catch (err) { setFlash("VDB import failed: " + shortError(err.message), "error"); }
    finally { if (btn) btn.disabled = false; e.target.value = ""; }
  });
  $("#btn-import-mesh")?.addEventListener("click", () => $("#file-mesh-import")?.click());
  $("#file-mesh-import")?.addEventListener("change", async (e) => {
    const file = e.target.files && e.target.files[0];
    if (!file) return;
    const btn = $("#btn-import-mesh");
    if (btn) btn.disabled = true;
    setFlash(`Importing ${file.name}…`, "warn");
    try {
      const out = await importMeshFile(file);
      const i = out.info;
      const into = i.seeded_domain ? ` into domain ${Number(i.domain) + 1} (${i.domain_name})` : "";
      setFlash(`Imported ${file.name}${into}: ${i.triangles} triangles, ${i.cells_seeded} cells seeded, density sum ${Number(i.density_sum).toFixed(2)}.`, "ok");
    } catch (err) { setFlash("Mesh import failed: " + shortError(err.message), "error"); }
    finally { if (btn) btn.disabled = false; e.target.value = ""; }
  });
  for (const id of ["#export-particle-format", "#export-particle-stream", "#export-particle-one-file", "#export-particle-spawn", "#export-particle-start", "#export-particle-end", "#export-particle-step", "#export-particle-name", "#export-particle-spawn-start", "#export-particle-spawn-end"]) {
    $(id)?.addEventListener("change", () => { writeParticleExportNodeFromControls(); });
  }
  $("#btn-export-particles").addEventListener("click", async () => {
    const btn = $("#btn-export-particles");
    const format = String($("#export-particle-format").value) === "csv" ? "csv" : "json";
    const stream = String($("#export-particle-stream").value) === "points" ? "points" : "full";
    writeParticleExportNodeFromControls();
    btn.disabled = true; setFlash("Sampling particles…", "warn");
    try {
      const out = exportParticles(format, stream);
      setFlash(`Saved a ${format.toUpperCase()} particle stream (${Math.round(out.text.length / 1024)} KB, ${stream}) at frame ${state.frame}.`, "ok");
    } catch (err) { setFlash("Particle export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-particles-zip").addEventListener("click", async () => {
    const btn = $("#btn-export-particles-zip");
    writeParticleExportNodeFromControls();
    btn.disabled = true; setFlash("Sampling the particle range…", "warn");
    try {
      const out = await exportParticlesRangeZip();
      downloadBlob(out.blob, out.zipName);
      const savedNote = out.saved ? " Saved ZIP kept in IndexedDB for resume after reload." : ` Saved-ZIP resume after reload is off: ${out.saveError || "IndexedDB is not available"}.`;
      setFlash(`Saved a ${out.frameCount}-file ${out.spec.format.toUpperCase()} particle range ZIP (${Math.round(out.zip.length / 1024)} KB, ${out.spec.stream}) with ${particleManifestPath(out.spec.name)}, frames ${out.spec.start}–${out.spec.end}${out.resumed ? `, resumed after ${out.resumed} kept frame(s)` : ""}.${savedNote}`, "ok");
    } catch (err) { setFlash("Particle range export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-export-particles-zip-use").addEventListener("click", () => {
    if (!state.savedParticleZip) return;
    state.useSavedParticleZip = true;
    updateParticleZipOffer();
    const summary = particleZipSummary(state.savedParticleZip);
    setFlash(`Using saved ZIP ${summary.zipName} (${summary.byteLength} bytes, manifest resumed ${summary.resumed}); Download range ZIP will keep matching frames.`, "ok");
  });
  $("#btn-export-particles-zip-forget").addEventListener("click", async () => {
    const btn = $("#btn-export-particles-zip-forget");
    btn.disabled = true;
    try {
      const ok = await forgetSavedParticleZip();
      setFlash(ok ? "Forgot the saved particle ZIP; the next range ZIP writes fresh frames." : `Could not forget the saved particle ZIP: ${state.particleZipStorageError}`, ok ? "ok" : "warn");
    } finally { btn.disabled = false; }
  });
  $("#btn-export-particles-folder").addEventListener("click", async () => {
    const btn = $("#btn-export-particles-folder");
    writeParticleExportNodeFromControls();
    btn.disabled = true; setFlash("Writing the particle range to the chosen folder…", "warn");
    try {
      const out = await exportParticlesRangeFolder();
      setFlash(`Saved ${out.frameCount} particle file(s) (${out.spec.format.toUpperCase()}, ${out.spec.stream}) to the chosen folder with ${particleManifestPath(out.spec.name)}${out.resumed ? `, resumed after ${out.resumed} kept file(s)` : ""}.`, "ok");
    } catch (err) { setFlash("Particle range export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  if (!sequenceFolderSupported()) {
    const particleFolder = $("#btn-export-particles-folder");
    if (particleFolder) {
      particleFolder.disabled = true;
      particleFolder.title = "This browser has no folder picker; use Download range ZIP or a browser with the File System Access API";
    }
  }
  $("#btn-export-clip").addEventListener("click", async () => {
    const btn = $("#btn-export-clip");
    const seconds = Number($("#clip-length").value) || 4;
    btn.disabled = true; setFlash("Recording…", "warn");
    try {
      const blob = await exportClip(seconds);
      setFlash(`Saved a ${seconds} s clip (${Math.round(blob.size / 1024)} KB).`, "ok");
    } catch (err) { setFlash("Clip export failed: " + shortError(err.message), "error"); }
    finally { btn.disabled = false; }
  });
  $("#btn-save-project").addEventListener("click", async () => {
    try {
      const text = await saveProject();
      setFlash(`Saved ${docName()}.ember (${Math.round(text.length / 1024)} KB), checked by the project reader.`, "ok");
    } catch (err) { setFlash("Project save failed: " + shortError(err.message), "error"); }
  });

  // Keyboard shortcuts.
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") { closeCurveMenu(); closeModals(); return; }
    const lower = e.key.toLowerCase();
    const tag = (e.target.tagName || "").toLowerCase();
    const typing = tag === "input" || tag === "select" || tag === "textarea";
    if ((e.ctrlKey || e.metaKey) && lower === "z") { e.preventDefault(); if (e.shiftKey) redo(); else undo(); return; }
    if ((e.ctrlKey || e.metaKey) && lower === "y") { e.preventDefault(); redo(); return; }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && lower === "c" && state.curvesOpen && !typing) { if (copySelectedTimelineKey()) { e.preventDefault(); return; } }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && lower === "v" && state.curvesOpen && !typing) { e.preventDefault(); pasteTimelineKeyAtPlayhead(); return; }
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    // A selected timeline key is deleted by Delete or Backspace, even when the
    // click focused the key marker button. Typing in a field is never caught.
    if ((e.key === "Delete" || e.key === "Backspace") && state.tlSelected && tag !== "input" && tag !== "select" && tag !== "textarea") {
      e.preventDefault();
      deleteSelectedTimelineKey();
      return;
    }
    if (tag === "input" || tag === "select" || tag === "textarea" || tag === "button") return;
    if (e.code === "Space") { e.preventDefault(); togglePlay(); }
    else if (lower === "z") { stepButton(); }
    else if (lower === "r") { resetSim(); }
    else if (e.key === "Delete" || e.key === "Backspace") { deleteSelection(); }
    else if (lower === "f") { fitGraph(); }
    else if (e.key === "`") { e.preventDefault(); setCurvesOpen(!state.curvesOpen); }
    else if (["1", "2", "3", "4"].includes(e.key)) setView(Number(e.key) - 1);
  });

  window.addEventListener("resize", () => { resizeCanvas(); state.renderDirty = true; renderColliderGizmo(); drawEmitterCurves(); if (state.curvesOpen) renderCurveEditor(); });
  if (window.ResizeObserver) new ResizeObserver(() => { resizeCanvas(); }).observe($("#canvas-wrap"));
  document.addEventListener("visibilitychange", () => { state.lastTick = performance.now(); state.fpsAccum = { frames: 0, ms: 0 }; });
}

// ---------- start ----------
async function init() {
  // Icons.
  buildTimelineParams();
  const brand = $("#brand-icon");
  if (brand) brand.innerHTML = icon("flame", 18);
  $$("[data-icon]").forEach((el) => { el.innerHTML = icon(el.dataset.icon, 16); });
  let savedTheme = "dark";
  try { const t = localStorage.getItem("openember-web-theme"); if (THEMES.includes(t)) savedTheme = t; } catch (err) { /* ignore */ }
  applyTheme(savedTheme);
  const params = new URLSearchParams(location.search);
  // ?res=32 forces a grid for every scene load (tests and slow machines).
  state.forcedRes = window.innerWidth > 760 && ACCEPTED_RES.includes(Number(params.get("res"))) ? Number(params.get("res")) : null;
  const forceGL1 = params.get("gl") === "1";
  state.autoplay = params.get("autoplay") !== "0" && !window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  api.ready = (async () => {
    // Build info, presets and the engine load together.
    const [buildRes, presetsRes, checkRes, engine, secondEngine] = await Promise.all([
      fetch("build.json", { cache: "no-cache" }).then((r) => (r.ok ? r.json() : null)).catch(() => null),
      fetch("presets/index.json", { cache: "no-cache" }).then((r) => (r.ok ? r.json() : [])).catch(() => []),
      fetch("check-report.json", { cache: "no-cache" }).then((r) => (r.ok ? r.json() : null)).catch(() => null),
      loadEngine("openember_web.wasm"),
      loadEngine("openember_web.wasm"),
    ]);
    if (buildRes) state.build = { ...state.build, ...buildRes };
    state.build.bridgeVersion = typeof engine.bridgeVersion === "function" ? engine.bridgeVersion() : "";
    state.checkReport = checkRes;
    state.presets = Array.isArray(presetsRes) ? presetsRes : [];
    state.engine = engine;
    state.secondEngine = secondEngine;
    populatePresets();
    // Solver Web Worker: stepping, scrubbing and packing run off the main
    // thread. ?worker=0 keeps the synchronous main-thread path (the check uses
    // it to measure the before/after difference).
    if (params.get("worker") !== "0" && typeof Worker !== "undefined") {
      try {
        const client = createSolverClient();
        const info = await client.call("init", { url: new URL("openember_web.wasm", location.href).href });
        state.solver = { ...state.solver, enabled: true, client, workerWasmBytes: info.wasmBytes };
      } catch (err) {
        state.solver = { ...state.solver, enabled: false, error: String((err && err.message) || err) };
      }
    } else if (typeof Worker === "undefined") {
      state.solver.error = "this browser has no Web Workers";
    }

    // Renderer (WebGL 2 first, WebGL 1 fallback). The WebGL draw runs in a
    // Web Worker through an OffscreenCanvas so the page's main thread stays
    // free while a frame uploads and raymarches. Browsers without
    // OffscreenCanvas, or ?offscreen=0, fall back to the main-thread renderer.
    const offscreenAllowed = params.get("offscreen") !== "0";
    if (offscreenAllowed && typeof Worker !== "undefined" && typeof OffscreenCanvas !== "undefined") {
      let candidate = null;
      try {
        candidate = new WorkerRenderer($("#viewport"));
        await candidate.init({ forceGL1 });
        state.renderer = candidate;
        state.rendererFallback = "";
      } catch (err) {
        if (candidate) candidate.close();
        state.rendererFallback = "OffscreenCanvas worker: " + String((err && err.message) || err);
      }
    } else if (!offscreenAllowed) {
      state.rendererFallback = "disabled by ?offscreen=0";
    } else {
      state.rendererFallback = "OffscreenCanvas or Web Worker is not available";
    }
    if (!state.renderer) {
      try {
        state.renderer = new VolumeRenderer($("#viewport"), { forceGL1 });
        state.renderer.mode = "main";
      } catch (err) {
        state.renderer = null;
        const msg = $("#canvas-msg");
        if (msg) { msg.hidden = false; msg.textContent = "WebGL is not available in this browser, so the viewport cannot draw. " + (err.message || ""); }
        $("#banner-text").textContent = "WebGL is not available in this browser";
        $("#banner-dot")?.classList.add("is-error");
      }
    }
    applyDeviceLimits();
    bindEvents();
    await refreshSavedParticleZip();
    bindCanvas();
    resizeCanvas();

    // Initial scene.
    const wanted = params.get("preset");
    const ids = state.presets.map((p) => p.id);
    const initial = wanted && (wanted === "__new__" || ids.includes(wanted)) ? wanted : (ids.includes("campfire-night") ? "campfire-night" : (ids[0] || "__new__"));
    try {
      await loadPreset(initial);
      if (initial === "campfire-night") {
        // loadPreset shows a toast; clear it for a quiet first load.
        const toast = $("#toast"); if (toast) toast.hidden = true;
      }
    } catch (err) {
      showToast("Start failed: " + shortError(err.message), "error");
    }
    state.ready = true;
    state.lastTick = performance.now();
    updateChrome();
    requestAnimationFrame(tick);
    // The clip note depends on browser support.
    if (!clipMime()) {
      const note = $("#clip-note"); const btn = $("#btn-export-clip");
      if (note) note.textContent = "This browser has no MediaRecorder canvas recording, so clips are not available here.";
      if (btn) btn.disabled = true;
    }
    return true;
  })();
  return api.ready;
}

init().catch((err) => {
  console.error(err);
  const msg = $("#canvas-msg");
  if (msg) { msg.hidden = false; msg.textContent = "OpenEmber Web could not start: " + (err.message || err); }
  const banner = $("#banner-text");
  if (banner) banner.textContent = "OpenEmber Web could not start: " + (err.message || err);
});
