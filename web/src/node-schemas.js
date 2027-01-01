// Node parameter schemas for the web node inspector.
//
// The field lists come from the Rust parameter structs in
// crates/openember-graph/src/params/. Defaults are the struct defaults (the
// same values the desktop app writes for a fresh node). Nested objects use
// dot paths into the node JSON, for example "shape.radius" or "volume.path".
// Numeric select options carry numeric values and `numeric: true`; the panel
// writes them back as numbers because the Rust fields are u32, not booleans.
//
// Complex list editors (ramp stops, tone curve points, MIDI routes, the
// emission ramp array and the remap curve) are kept by the project and are not
// flattened into scalar rows here.

const opt = (values) => values.map((v) => (Array.isArray(v) ? { value: v[0], label: v[1] } : { value: v, label: v.charAt(0).toUpperCase() + v.slice(1).replace(/_/g, " ") }));

const r = (path, label, min, max, step = 0.01, decimals = 2, hint = "") => ({ path, label, kind: "range", min, max, step, decimals, hint });
const num = (path, label, step = 1, decimals = 0, hint = "") => ({ path, label, kind: "number", step, decimals, hint });
const t = (path, label, hint = "") => ({ path, label, kind: "toggle", hint });
const s = (path, label, options, hint = "", numeric = false) => ({ path, label, kind: "select", options: opt(options), hint, ...(numeric ? { numeric: true } : {}) });
const col = (path, label, hint = "") => ({ path, label, kind: "color", hint });
const txt = (path, label, hint = "") => ({ path, label, kind: "text", hint });

const v3 = (prefix, label, min, max, step = 0.01, decimals = 2, hint = "") => [
  r(`${prefix}.0`, `${label} X`, min, max, step, decimals, hint),
  r(`${prefix}.1`, `${label} Y`, min, max, step, decimals, ""),
  r(`${prefix}.2`, `${label} Z`, min, max, step, decimals, ""),
];

const SHAPE_KINDS = ["box", "sphere", "cylinder", "torus", "cone", "plane", "capsule", "ring"];
const MASK_CHANNELS = ["density", "heat", "both", "velocity", "force"];
const BLEND_MODES = ["union", "intersect", "subtract"];
const WAVE_SHAPES = ["sine", "triangle", "saw", "square", "noise", "constant"];
const MESH_PLAYBACK = ["loop", "once", "ping_pong"];
const MOD_SOURCES = ["none", "smoke", "temperature", "fuel", "flames", "velocity", "vorticity", "height", "post_processed_smoke", "pre_processed_smoke", "masking_shapes_sdf", "noise", "constant"];
const MOD_TARGETS = ["smoke", "temperature", "fuel", "flames", "all"];
const CHANNEL_STYLES = ["none", "box", "gaussian"];
const ON_OFF = [[0, "Off"], [1, "On"]];

const shapeSourceDefaults = (kind = "sphere") => ({ kind, size: [0.3, 0.3, 0.3], radius: 0.2, height: 0.4, position: [0, 0, 0] });

const shapeSourceFields = (prefix, label) => [
  s(`${prefix}.kind`, `${label} kind`, SHAPE_KINDS, "Primitive used when no Shape node is wired in."),
  r(`${prefix}.radius`, `${label} radius`, 0.005, 2.16, 0.001, 3, "Radius in metres for a sphere, cylinder, cone or capsule."),
  r(`${prefix}.height`, `${label} height`, 0.005, 2.16, 0.001, 3, "Height in metres for a cylinder, cone or capsule."),
  ...v3(`${prefix}.size`, `${label} size`, 0.01, 2.16, 0.001, 3, "Box extents in metres (the plate size for a plane)."),
  ...v3(`${prefix}.position`, `${label} position`, -1.08, 1.08, 0.001, 3, "Centre in metres from the middle of the box."),
];

const flowDefaults = () => ({
  animation_frames: 0, first_frame: 0, frame_padding: 4, animation_fps: 24.0, playback_enabled: true,
  playback_rate: 1.0, playback_mode: "loop", playback_offset: 0.0, preview_time: 0.0,
  mask: { density: true, temperature: true, velocity: [true, true, true] },
  mask_velocity: true, show_in_viewport: true, shaded: true, wireframe: true,
  mesh_color: [0.95, 0.47, 0.16], opacity: 0.32,
});

// `MeshFlowParams` is flattened into the node JSON, so its fields sit at the
// top level for Import and Mesh Import.
const flowSections = () => [
  {
    title: "Playback",
    fields: [
      num("animation_frames", "Animation frames", 1, 0, "OBJ frames in the sequence; 0 or 1 is one static mesh."),
      num("first_frame", "First frame", 1, 0, "File number of the first OBJ in the sequence."),
      num("frame_padding", "Frame padding", 1, 0, "Digits in a frame number; pulse_0000.obj uses 4."),
      r("animation_fps", "Animation FPS", 1, 240, 0.1, 1, "Frame rate of the sequence before the playback rate."),
      t("playback_enabled", "Playback enabled", "Advance the sequence with scene time."),
      r("playback_rate", "Playback rate", -8, 8, 0.01, 2, "Speed multiplier; negative plays backwards."),
      s("playback_mode", "Playback mode", MESH_PLAYBACK, "What happens at the last frame."),
      r("playback_offset", "Playback offset", -60, 60, 0.01, 2, "Seconds before playback starts."),
      r("preview_time", "Preview time", 0, 60, 0.01, 2, "Scene time used while the timeline is paused, in seconds."),
    ],
  },
  {
    title: "Mask",
    fields: [
      t("mask.density", "Mask density", "Let the mesh write smoke density."),
      t("mask.temperature", "Mask temperature", "Let the mesh write temperature."),
      t("mask.velocity.0", "Mask velocity X", "Gate the injected velocity along X."),
      t("mask.velocity.1", "Mask velocity Y", "Gate the injected velocity along Y."),
      t("mask.velocity.2", "Mask velocity Z", "Gate the injected velocity along Z."),
      t("mask_velocity", "Velocity gate", "Apply the velocity mask on emitter injection."),
    ],
  },
  {
    title: "Viewport",
    fields: [
      t("show_in_viewport", "Show in viewport", "Draw the mesh in the viewport."),
      t("shaded", "Shaded", "Fill the triangles with Lambert shading."),
      t("wireframe", "Wireframe", "Draw triangle edges over the fill."),
      col("mesh_color", "Mesh colour", "Fill colour of the mesh."),
      r("opacity", "Opacity", 0, 1, 0.01, 2, "Fill opacity."),
    ],
  },
];

const meshShapeSection = (title = "Asset") => ({
  title,
  fields: [
    s("mesh.mode", "Mesh mode", ["emit", "collide"], "Emit from the surface or act as a solid."),
    txt("mesh.path", "OBJ file", "Path relative to the project folder."),
    num("mesh.samples", "Surface samples", 1, 0, "Surface points sampled when emitting."),
    ...v3("mesh.offset", "Offset", -2.16, 2.16, 0.001, 3, "Placement offset in metres."),
    ...v3("mesh.rotation", "Rotation", -180, 180, 1, 1, "Euler rotation in degrees about X, then Y, then Z, applied before the offset."),
    r("mesh.scale", "Scale", 0.01, 10, 0.01, 2),
    r("mesh.density", "Mesh fuel", 0, 4, 0.01, 2, "Fuel of every emitted sample."),
    r("mesh.temperature", "Mesh temperature", 0, 8, 0.01, 2, "Temperature of every emitted sample."),
    num("mesh.seed", "Sample seed", 1, 0, "Same seed gives the same sample points."),
  ],
});

const vdbFields = (prefix) => [
  txt(`${prefix}.path`, "VDB file", "OpenVDB file or numbered sequence; {frame} is accepted."),
  s(`${prefix}.source`, "Source field", ["density", "temperature", "fuel"], "Simulation field the imported scalar grid feeds."),
  txt(`${prefix}.field_map.density`, "Density grid", "File grid name for density; empty uses the same name."),
  txt(`${prefix}.field_map.temperature`, "Temperature grid", "File grid name for temperature; empty uses the same name."),
  txt(`${prefix}.field_map.fuel`, "Fuel grid", "File grid name for fuel; empty uses the same name."),
  r(`${prefix}.unit_scale`, "Unit scale (m per VDB unit)", 0.001, 100, 0.01, 3, "Metres per VDB unit: reading multiplies the stored voxel size by this value; use 0.01 for a centimetre file."),
  s(`${prefix}.up_axis`, "Up axis", [["y", "Y up"], ["z", "Z up"]], "Up axis stored in the file; Z up swaps Y and Z back into the scene grid."),
  s(`${prefix}.resample`, "Resample", ["nearest", "trilinear"], "How a foreign voxel size is sampled onto the scene grid."),
  s(`${prefix}.composite`, "Composite", ["union", "add", "max"], "How the imported volume combines with the live simulation."),
  t(`${prefix}.sequence`, "Sequence", "Read a numbered VDB sequence instead of one file."),
  num(`${prefix}.first_frame`, "First frame", 1, 0, "Absolute frame number of the first file."),
  num(`${prefix}.last_frame`, "Last frame", 1, 0, "Absolute frame number of the last file."),
  num(`${prefix}.frame_padding`, "Frame padding", 1, 0, "Digits in the frame number."),
  s(`${prefix}.playback`, "Playback", MESH_PLAYBACK, "What happens outside the frame range."),
  r(`${prefix}.scale`, "Volume scale", 0.01, 4, 0.01, 2, "How much of the file grid goes into the box."),
  r(`${prefix}.threshold`, "Threshold", 0, 4, 0.001, 3, "Density below this is left out."),
  ...v3(`${prefix}.offset`, "Offset", -2.16, 2.16, 0.001, 3, "Placement in metres from the box centre."),
  num(`${prefix}.seed_domain`, "Seed domain", 1, 0, "Domain that owns this import: 0 seeds the first domain, 1 the second, and so on."),
];

const vdbDefaults = () => ({
  path: "", source: "density", field_map: { density: "", temperature: "", fuel: "" }, resample: "nearest",
  composite: "union", sequence: false, first_frame: 0, last_frame: 0, frame_padding: 4,
  playback: "loop", scale: 1.0, threshold: 0.0, offset: [0, 0, 0], unit_scale: 1.0, up_axis: "y", seed_domain: 0,
});

const modDefaults = () => ({
  kind: "oscillator", value: 1.0, amount: 1.0, shape: "sine", rate: 0.5, phase: 0.0, period: 60.0,
  operation: "add", offset: 0.0, blend: "mix", weight: 0.5, attack: 20.0, decay: 30.0, sustain: 0.4,
  release: 40.0, cycle_modes: [1, 0, 0], frequency: 0.0, range_min: -100.0, range_max: 100.0,
  input_min: 0.0, input_max: 1.0, output_min: 0.0, output_max: 1.0, response: 1.0,
});

const modCommon = (withKind = false) => [
  ...(withKind ? [s("kind", "Kind", ["constant", "oscillator", "cycle", "math", "time_shift", "combine", "adsr"], "What the modulator computes.")] : []),
  r("value", "Value / depth", -100, 100, 0.01, 2, "Constant value, wave depth, cycle depth or fallback input."),
  r("amount", "Amount", -100, 100, 0.01, 2, "Final write is base + output × amount."),
  r("offset", "Offset", -10000, 10000, 0.1, 1, "Time shift in frames, or output offset."),
];
const modRemap = () => [
  r("input_min", "Input min", -10000, 10000, 0.01, 2, "Low end of the source input range."),
  r("input_max", "Input max", -10000, 10000, 0.01, 2, "High end of the source input range."),
  r("output_min", "Output min", -10000, 10000, 0.01, 2),
  r("output_max", "Output max", -10000, 10000, 0.01, 2),
  r("response", "Response curve", 0.01, 8, 0.01, 2, "Exponent on the normalized input; 1 is linear."),
  r("range_min", "Clamp min", -10000, 10000, 0.1, 1),
  r("range_max", "Clamp max", -10000, 10000, 0.1, 1),
];
const modWave = () => [
  s("shape", "Wave shape", WAVE_SHAPES, "Wave repeated by the oscillator."),
  r("rate", "Rate (Hz)", 0, 20, 0.01, 2, "Cycles per second."),
  r("phase", "Phase", -4, 4, 0.01, 2, "Start of the wave in cycles."),
];
const modCycle = () => [
  s("cycle_modes.0", "Cycle mode", [[0, "Off"], [1, "Up"], [2, "Down"]], "Cycle shape along the frame clock.", true),
  r("period", "Period (frames)", 1, 600, 1, 0, "Frames for one cycle when frequency is zero."),
  r("frequency", "Frequency (Hz)", 0, 20, 0.01, 2, "Cycles per second; 0 uses the frame period."),
];
const modCombine = () => [
  s("blend", "Blend", ["mix", "add", "multiply", "max"], "How the two inputs combine."),
  r("weight", "Weight", 0, 1, 0.01, 2),
];
const modAdsr = () => [
  r("attack", "Attack (frames)", 0, 600, 1, 0),
  r("decay", "Decay (frames)", 0, 600, 1, 0),
  r("sustain", "Sustain", 0, 1, 0.01, 2),
  r("release", "Release (frames)", 0, 600, 1, 0),
];

const colourRampDefaults = () => ({
  stops: [{ at: 0.0, color: [0.02, 0.02, 0.03] }, { at: 1.0, color: [0.98, 0.95, 0.90] }],
  channel: "age", age_field: false, strength: 1.0,
});

const shadeDefaults = () => ({
  albedo: [0.66, 0.68, 0.72], scatter: 1.0, shadow_density: 1.0, emission_scale: 1.0, steps: 0, jitter: true,
  volumetric_shadow_intensity: 1.0, shapes_shadow_intensity: 1.0, shadow_density_clamp: 0.8,
  smoke_shadow_density: 1.0, smoke_shadow_intensity: 1.0, depth_min: 0.0, depth_max: 100.0,
  multiple_scattering: 0.45, flames_contribution: 0.0, scattering_radius: 0.0, scattering_occlusion: 0.0,
  shadow_softness: 0.0, cloud_powder: 0.0, ao_active: 0, ao_intensity: 0.0, ao_radius: 1.5,
  ao_direct_scale: 1.0, ao_direct_max: 0.0, ao_emissive_scale: 1.0, ao_emissive_max: 0.0,
  ao_tint: [0.0, 0.0, 0.0], emission_ramp_on: false, emission_source: "temperature",
  render_flames: 1, flames_remap_min: 0.0, flames_remap_max: 1.0, flames_remap_ramp: 1.0,
  flames_remap_clamp: 0, shaping_flames: 1.0, shaping_density: 1.0, flames_coloring: 0,
  flames_colour: [1.0, 0.5, 0.1], flames_translucent: 0, flames_translucent_level: 1.0,
  flames_translucent_width: 0.5, flames_min_limit: 0.0, flames_density_scale: 1.0,
  flames_opacity: 1.0, flames_range_min: 0.0, flames_range_max: 1.0, temperature_range_min: 0.0,
  temperature_range_max: 1.0, render_smoke: 1, smoke_remap_temperature: 0, smoke_remap_min: 0.0,
  smoke_remap_max: 1.0, smoke_remap_ramp: 1.0, smoke_coloring: 0, smoke_colour: [0.66, 0.68, 0.72],
  smoke_min_limit: 0.0, smoke_density_clamp: 0.0, smoke_density_scale: 1.0, smoke_range_min: 0.0,
  smoke_range_max: 1.0, render_fuel: 0, fuel_min_limit: 0.0, fuel_density_scale: 1.0,
  fuel_range_min: 0.0, fuel_range_max: 1.0, fuel_color: [1.0, 0.55, 0.15], render_volume: 1,
  render_particles: 1, alpha_blend: 0, emissive_alpha: 0, invert_alpha: 0, shapes_rendering: 1,
  shapes_masking: 1.0, invert_shapes_alpha: 0, volume_occlude_particles: 0,
  particles_occlude_volume: 0, motion_blur: 0.0, mv_outer_blur: 0.0, mv_inner_blur: 0.0,
});

export const NODE_SCHEMAS = {
  export_particles: {
    label: "Export: Particles",
    category: "Export",
    description: "Writes the particle stream of Burst and Particle Emitter nodes to JSON or CSV frames.",
    accepts: [],
    out: null,
    defaults: {
      active: true, filename: "particles", format: "json", spawn_range: [0, 60], frame_step: 1,
      frame_range: [0, 10], one_file_per_frame: true, spawn_per_frame: false, stream_type: "full",
    },
    sections: [
      { title: "Export", fields: [
        t("active", "Active", "Write the stream when the scene exports."),
        txt("filename", "File name", "Base path and name of the export."),
        s("format", "Format", ["json", "csv"], "File format."),
        s("stream_type", "Stream", ["points", "full"], "Points carries position, size and life; Full adds velocity."),
        t("one_file_per_frame", "One file per frame", "Write a separate file for every exported frame."),
        t("spawn_per_frame", "Spawn frame per particle", "Record the frame each particle was born on."),
      ] },
      { title: "Frame range", fields: [
        num("spawn_range.0", "First spawn frame", 1, 0, "First frame particles may spawn on."),
        num("spawn_range.1", "Last spawn frame", 1, 0, "Last frame particles may spawn on."),
        num("frame_range.0", "Start frame", 1, 0),
        num("frame_range.1", "End frame", 1, 0),
        num("frame_step", "Frame step", 1, 0, "Frames between exported frames."),
      ] },
    ],
  },

  modulator: {
    label: "Modulator",
    category: "Modulator",
    description: "Generic modulator node: a constant, wave, cycle, math operation, time shift, blend or ADSR envelope.",
    accepts: ["modulator"],
    out: "modulator",
    defaults: modDefaults(),
    sections: [
      { title: "Modulator", fields: [
        s("kind", "Kind", ["constant", "oscillator", "cycle", "math", "time_shift", "combine", "adsr"], "What the modulator computes."),
        ...modCommon(false),
      ] },
      { title: "Waveform", fields: modWave() },
      { title: "Cycle", fields: modCycle() },
      { title: "Math", fields: [s("operation", "Operation", ["add", "subtract", "multiply", "divide", "min", "max", "power"], "Operation applied to the two wired modulator inputs.")] },
      { title: "Combine", fields: modCombine() },
      { title: "ADSR", fields: modAdsr() },
      { title: "Source remap", fields: modRemap() },
    ],
  },

  mod_constant: {
    label: "Modulator: Constant",
    category: "Modulator",
    description: "Holds one constant value that another node or a write target reads.",
    accepts: [],
    out: "modulator",
    defaults: (() => { const d = modDefaults(); d.kind = "constant"; d.value = 0.5; return d; })(),
    sections: [
      { title: "Constant", fields: [r("value", "Value", -100, 100, 0.01, 2), r("amount", "Amount", -100, 100, 0.01, 2), r("offset", "Offset", -10000, 10000, 0.1, 1)] },
      { title: "Source remap", fields: modRemap() },
    ],
  },

  mod_cycle: {
    label: "Modulator: Cycle",
    category: "Modulator",
    description: "Repeats a ramp up or down on a frame period or a frequency.",
    accepts: ["modulator"],
    out: "modulator",
    defaults: (() => { const d = modDefaults(); d.kind = "cycle"; return d; })(),
    sections: [
      { title: "Cycle", fields: [...modCommon(false), ...modCycle()] },
      { title: "Source remap", fields: modRemap() },
    ],
  },

  mod_combine: {
    label: "Modulator: Combine",
    category: "Modulator",
    description: "Blends two wired modulator inputs with mix, add, multiply or max.",
    accepts: ["modulator"],
    out: "modulator",
    defaults: (() => { const d = modDefaults(); d.kind = "combine"; return d; })(),
    sections: [
      { title: "Combine", fields: [...modCommon(false), ...modCombine()] },
      { title: "Source remap", fields: modRemap() },
    ],
  },

  mod_adsr: {
    label: "Modulator: ADSR",
    category: "Modulator",
    description: "Attack, decay, sustain and release envelope on the frame clock.",
    accepts: [],
    out: "modulator",
    defaults: (() => { const d = modDefaults(); d.kind = "adsr"; return d; })(),
    sections: [
      { title: "ADSR", fields: [...modCommon(false), ...modAdsr()] },
      { title: "Source remap", fields: modRemap() },
    ],
  },

  oscillator: {
    label: "Oscillator",
    category: "Modulator",
    description: "One wave that drives any numeric parameter of any node through a target.",
    accepts: ["modulator"],
    out: "modulator",
    defaults: { shape: "sine", rate: 0.5, amplitude: 1.0, phase: 0.0, offset: 0.0 },
    sections: [
      { title: "Oscillator", fields: [
        s("shape", "Wave shape", WAVE_SHAPES, "Wave the oscillator repeats."),
        r("rate", "Rate (Hz)", 0, 20, 0.01, 2, "Cycles per second."),
        r("amplitude", "Amplitude", 0, 100, 0.01, 2, "Height of the wave above and below its middle."),
        r("phase", "Phase", -4, 4, 0.01, 2, "Start of the wave in cycles."),
        r("offset", "Offset", -100, 100, 0.01, 2, "Number the wave swings around."),
      ] },
    ],
  },

  import: {
    label: "Import",
    category: "Import",
    description: "An OBJ mesh and a VDB volume read from files: a shape, a solid or a density source.",
    accepts: [],
    out: "shape",
    defaults: (() => ({
      mesh: { mode: "emit", path: "assets/meshes/sphere.obj", samples: 2000, offset: [0, 0, 0], scale: 1.0, rotation: [0, 0, 0], density: 0.6, temperature: 0.0, seed: 1 },
      ...flowDefaults(), volume: vdbDefaults(), use_mesh: true, use_volume: false,
    }))(),
    sections: [
      { title: "Asset", fields: [
        t("use_mesh", "Use mesh", "Read the OBJ mesh."),
        t("use_volume", "Use volume", "Read the VDB volume."),
      ] },
      meshShapeSection("Mesh"),
      ...flowSections(),
      { title: "Volume", fields: vdbFields("volume") },
    ],
  },

  shape_transform: {
    label: "Shape: Transform",
    category: "Shape",
    description: "Moves, turns and scales the shape wired into it.",
    accepts: ["shape"],
    out: "shape",
    defaults: { offset: [0, 0, 0], rotation: [0, 0, 0], scale: 1.0, shape: shapeSourceDefaults() },
    sections: [
      { title: "Transform", fields: [
        ...v3("offset", "Offset", -2.16, 2.16, 0.001, 3, "Metres added to the shape's own position."),
        ...v3("rotation", "Rotation", -360, 360, 0.1, 1, "Degrees added to the shape's own rotation."),
        r("scale", "Scale", 0, 10, 0.01, 2, "Multiplier on the shape's own scale."),
      ] },
      { title: "Fallback shape", fields: shapeSourceFields("shape", "Fallback shape") },
    ],
  },

  shape_blend: {
    label: "Shape: Blend",
    category: "Shape",
    description: "Combines two shapes with union, intersect or subtract.",
    accepts: ["shape"],
    out: "shape",
    defaults: { mode: "union", weight: 1.0, second: shapeSourceDefaults() },
    sections: [
      { title: "Blend", fields: [
        s("mode", "Mode", BLEND_MODES, "How the two shapes combine."),
        r("weight", "Weight", 0, 1, 0.01, 2, "Weight of the second shape."),
      ] },
      { title: "Second shape", fields: shapeSourceFields("second", "Second shape") },
    ],
  },

  shape_modifier: {
    label: "Shape: Modifier",
    category: "Shape",
    description: "Inflates, sharpens or clips the shape wired into it.",
    accepts: ["shape"],
    out: "shape",
    defaults: { inflate: 0.0, sharpen: 1.0, clip_on: false, clip: shapeSourceDefaults("box"), shape: shapeSourceDefaults() },
    sections: [
      { title: "Modifier", fields: [
        r("inflate", "Inflate (m)", -0.5, 0.5, 0.001, 3, "Metres added to the surface; negative shrinks it."),
        r("sharpen", "Edge sharpen", 0.1, 8, 0.01, 2, "Power on the falloff curve; 1 keeps it."),
        t("clip_on", "Clip on", "Cut a region out of the shape."),
      ] },
      { title: "Clip region", fields: shapeSourceFields("clip", "Clip") },
      { title: "Fallback shape", fields: shapeSourceFields("shape", "Fallback shape") },
    ],
  },

  shape_noise: {
    label: "Shape: Noise",
    category: "Shape",
    description: "Roughens the surface of the shape wired into it with seeded noise.",
    accepts: ["shape"],
    out: "shape",
    defaults: { amplitude: 0.06, frequency: 12.0, seed: 1, shape: shapeSourceDefaults() },
    sections: [
      { title: "Noise", fields: [
        r("amplitude", "Amplitude (m)", -0.5, 0.5, 0.001, 3, "How far the surface moves in or out."),
        r("frequency", "Frequency (1/m)", 0.1, 64, 0.1, 1, "How tight the bumps are."),
        num("seed", "Seed", 1, 0, "Same seed gives the same surface."),
      ] },
      { title: "Fallback shape", fields: shapeSourceFields("shape", "Fallback shape") },
    ],
  },

  volume_mask: {
    label: "Mask",
    category: "Mask",
    description: "Scales one channel inside a shape, or outside it when inverted.",
    accepts: ["shape", "mask"],
    out: "mask",
    defaults: {
      channel: "density", strength: 0.0, invert: false,
      shape: {
        kind: "sphere", size: [0.4, 0.4, 0.4], radius: 0.1, height: 0.4, position: [0, 0, 0],
        rotation: [0, 0, 0], scale: 1.0, density: 1.0, temperature: 1.0, emit_velocity: 1.0,
        falloff: { mode: "none", distance: 0.0 }, inflate: 0.0, falloff_power: 1.0,
        noise: { amplitude: 0.0, frequency: 12.0, seed: 1 },
      },
    },
    sections: [
      { title: "Mask", fields: [
        s("channel", "Channel", MASK_CHANNELS, "Channel this mask multiplies."),
        r("strength", "Strength", -4, 4, 0.01, 2, "Multiplier inside the shape; 0 wipes the channel out."),
        t("invert", "Invert", "Multiply outside the shape instead."),
      ] },
      { title: "Fallback shape", fields: [
        s("shape.kind", "Shape", SHAPE_KINDS, "Primitive used when no Shape node is wired in."),
        r("shape.radius", "Radius", 0.005, 2.16, 0.001, 3),
        r("shape.height", "Height", 0.005, 2.16, 0.001, 3),
        ...v3("shape.size", "Size", 0.01, 2.16, 0.001, 3),
        ...v3("shape.position", "Position", -1.08, 1.08, 0.001, 3),
        ...v3("shape.rotation", "Rotation", -360, 360, 0.1, 1),
        r("shape.scale", "Scale", 0, 10, 0.01, 2),
        r("shape.density", "Shape density", 0, 4, 0.01, 2),
        r("shape.temperature", "Shape temperature", 0, 8, 0.01, 2),
        r("shape.emit_velocity", "Emit velocity", -8, 8, 0.01, 2),
        s("shape.falloff.mode", "Falloff mode", ["none", "radial"], "Whole shape injects at full strength, or fades from the centre."),
        r("shape.falloff.distance", "Falloff distance (m)", 0, 2.16, 0.001, 3),
        r("shape.inflate", "Inflate (m)", -0.5, 0.5, 0.001, 3),
        r("shape.falloff_power", "Falloff power", 0.1, 8, 0.01, 2),
        r("shape.noise.amplitude", "Noise amplitude (m)", -0.5, 0.5, 0.001, 3),
        r("shape.noise.frequency", "Noise frequency (1/m)", 0.1, 64, 0.1, 1),
        num("shape.noise.seed", "Noise seed", 1, 0),
      ] },
    ],
  },

  colour_ramp: {
    label: "Colour Ramp",
    category: "Scene",
    description: "A ramp of colour stops read along age, density, temperature or speed.",
    accepts: ["colour"],
    out: "colour",
    defaults: colourRampDefaults(),
    sections: [
      { title: "Colour Ramp", fields: [
        s("channel", "Channel", ["age", "density", "temperature", "speed"], "What the ramp reads along."),
        t("age_field", "Use smoke age field", "Age reads the solver's smoke age instead of height in the box."),
        r("strength", "Strength", 0, 4, 0.01, 2, "How much ramp colour is added to the look; 0 turns it off."),
      ] },
    ],
  },

  gradient_map: {
    label: "Gradient Map",
    category: "Scene",
    description: "Maps a colour ramp onto the render.",
    accepts: ["colour"],
    out: "colour",
    defaults: { strength: 1.0, invert: false },
    sections: [
      { title: "Gradient Map", fields: [
        r("strength", "Strength", 0, 4, 0.01, 2),
        t("invert", "Invert", "Flip the ramp before mapping."),
      ] },
    ],
  },

  colour_adjust: {
    label: "Colour Adjust",
    category: "Scene",
    description: "Turns the hue and changes saturation, brightness and contrast of the look.",
    accepts: ["colour"],
    out: "colour",
    defaults: { hue: 0.0, saturation: 1.0, brightness: 1.0, contrast: 1.0, strength: 1.0 },
    sections: [
      { title: "Colour Adjust", fields: [
        r("hue", "Hue (degrees)", -360, 360, 0.1, 1),
        r("saturation", "Saturation", 0, 4, 0.01, 2),
        r("brightness", "Brightness", 0, 4, 0.01, 2),
        r("contrast", "Contrast", 0, 4, 0.01, 2),
        r("strength", "Strength", 0, 4, 0.01, 2),
      ] },
    ],
  },

  colour: {
    label: "Color",
    category: "Scene",
    description: "A flat colour for the shading of the smoke.",
    accepts: [],
    out: "colour",
    defaults: { color: [0.90, 0.36, 0.12], enabled: true },
    sections: [
      { title: "Color", fields: [
        col("color", "Color", "Flat colour used by the look."),
        t("enabled", "Enabled", "Use this colour."),
      ] },
    ],
  },

  colour_selector: {
    label: "Color: Selector",
    category: "Scene",
    description: "One colour read from a gradient at a selector position.",
    accepts: ["colour", "gradient"],
    out: "colour",
    defaults: { position: 0.5, enabled: true },
    sections: [
      { title: "Color: Selector", fields: [
        r("position", "Position", 0, 1, 0.01, 2, "Where to read the colour along the wired gradient."),
        t("enabled", "Enabled", "Use the selected colour."),
      ] },
    ],
  },

  point_light: {
    label: "Point Light",
    category: "Light",
    description: "A light inside the volume that shines in every direction.",
    accepts: [],
    out: "scene",
    defaults: { color: [1.0, 0.78, 0.52], intensity: 1.2, radius: 0.55, falloff: 2.0, position: [0.45, -0.30, 0.35] },
    sections: [
      { title: "Point Light", fields: [
        col("color", "Light colour"),
        r("intensity", "Light intensity", 0, 20, 0.01, 2),
        r("radius", "Radius (m)", 0.01, 5, 0.01, 2),
        r("falloff", "Falloff", 0.2, 8, 0.01, 2),
        ...v3("position", "Position", -2.16, 2.16, 0.01, 2, "Metres from the box centre."),
      ] },
    ],
  },

  spot_light: {
    label: "Spot Light",
    category: "Light",
    description: "A cone of light from one point toward another point or direction.",
    accepts: [],
    out: "scene",
    defaults: {
      active: true, color: [1.0, 0.82, 0.58], intensity: 2.0, position: [0.9, 0.9, 0.9],
      direction_mode: 0, azimuth: -45.0, elevation: 45.0, target: [0, 0, 0],
      cone_angle: 28.0, penumbra_angle: 0.0, bulb_size: 0.0,
    },
    sections: [
      { title: "Spot Light", fields: [
        t("active", "Active", "Shine the spot light."),
        col("color", "Light colour"),
        r("intensity", "Light intensity", 0, 20, 0.01, 2),
        ...v3("position", "Position", -2.16, 2.16, 0.01, 2, "Metres from the box centre."),
        s("direction_mode", "Direction mode", [[0, "Aim at target"], [1, "Azimuth and elevation"]], "Aim at a target point or along angles.", true),
        ...v3("target", "Target", -2.16, 2.16, 0.01, 2, "Aim point when direction mode is Aim at target."),
        r("azimuth", "Azimuth", -180, 180, 0.5, 1, "Degrees around the up axis in azimuth mode."),
        r("elevation", "Elevation", -89, 89, 0.5, 1, "Degrees above the ground in azimuth mode."),
        r("cone_angle", "Cone angle", 1, 89, 0.5, 1),
        r("penumbra_angle", "Penumbra angle", 0, 60, 0.5, 1),
        r("bulb_size", "Bulb size", 0, 1, 0.01, 2),
      ] },
    ],
  },

  directional_light: {
    label: "Directional Light",
    category: "Light",
    description: "A key light from one direction across the whole volume.",
    accepts: [],
    out: "scene",
    defaults: { color: [1.0, 0.96, 0.90], intensity: 1.05, azimuth: -52.0, elevation: 55.0 },
    sections: [
      { title: "Directional Light", fields: [
        col("color", "Light colour"),
        r("intensity", "Light intensity", 0, 20, 0.01, 2),
        r("azimuth", "Azimuth", -180, 180, 1, 0),
        r("elevation", "Elevation", -90, 90, 1, 0),
      ] },
    ],
  },

  ambient: {
    label: "Ambient",
    category: "Light",
    description: "Soft light from every side of the volume.",
    accepts: [],
    out: "scene",
    defaults: { color: [0.66, 0.70, 0.78], intensity: 0.14 },
    sections: [
      { title: "Ambient", fields: [
        col("color", "Ambient colour"),
        r("intensity", "Ambient intensity", 0, 4, 0.01, 2),
      ] },
    ],
  },

  volume_light: {
    label: "Volumetric Light",
    category: "Light",
    description: "A point or directional light that shines through the smoke.",
    accepts: [],
    out: "scene",
    defaults: {
      enabled: true, kind: "point", color: [1.0, 0.72, 0.42], intensity: 2.5,
      position: [0.0, 0.1, 0.0], direction: [0.35, -1.0, 0.2], falloff: 2.0, angle: 0.0, shadow_density: 1.0,
    },
    sections: [
      { title: "Volumetric Light", fields: [
        t("enabled", "Enabled", "Shine the volumetric light."),
        s("kind", "Kind", ["point", "directional"], "Point shines from a position; directional shines from one direction."),
        col("color", "Light colour"),
        r("intensity", "Intensity", 0, 20, 0.01, 2),
        ...v3("position", "Position", -2.16, 2.16, 0.01, 2, "Point light position in metres."),
        ...v3("direction", "Direction", -10, 10, 0.01, 2, "Directional light travel direction."),
        r("falloff", "Falloff", 0, 8, 0.01, 2),
        r("angle", "Angle", 0, 180, 0.5, 1),
        r("shadow_density", "Shadow density", 0, 4, 0.01, 2),
      ] },
    ],
  },

  camera: {
    label: "Camera",
    category: "Scene",
    description: "The lens the viewport and the export look through, with transform and backplate rows.",
    accepts: [],
    out: "scene",
    defaults: {
      focal_length: 50.0, sensor: 36.0, aperture: 2.8, focus_distance: 4.0, exposure: 0.0, enabled: true,
      position: [0, 0, 0], target: [0, 0, 0], backplate: false,
      backplate_top: [0.02, 0.03, 0.05], backplate_bottom: [0.08, 0.09, 0.12], backplate_gradient: true,
    },
    sections: [
      { title: "Lens", fields: [
        t("enabled", "Activate", "Use this camera for the viewport and export."),
        r("focal_length", "Focal length (mm)", 1, 500, 0.1, 1),
        r("sensor", "Sensor (mm)", 1, 100, 0.1, 1),
        r("aperture", "Aperture (f-stop)", 0.7, 32, 0.1, 1),
        r("focus_distance", "Focus distance (m)", 0.01, 100, 0.01, 2),
        r("exposure", "Exposure (stops)", -10, 10, 0.01, 2),
      ] },
      { title: "Transform", fields: [
        ...v3("position", "Position", -100, 100, 0.01, 2, "Metres from the box centre."),
        ...v3("target", "Target", -100, 100, 0.01, 2, "Look-at point in metres."),
      ] },
      { title: "Backplate", fields: [
        t("backplate", "Backplate", "Draw a background plate behind the volume."),
        col("backplate_top", "Backplate top"),
        col("backplate_bottom", "Backplate bottom"),
        t("backplate_gradient", "Backplate gradient", "Blend the top and bottom colours."),
      ] },
    ],
  },

  camera_look_at: {
    label: "Camera: Look At",
    category: "Scene",
    description: "Turns the camera to a point, or orbits it around that point.",
    accepts: [],
    out: "scene",
    defaults: {
      active: true, position: [0, 0, 0], fov: 0.0, coordinate_space: 0, camera_position: [0, 0, 0],
      camera_radius: 3.0, yaw: 0.0, pitch: 0.0,
    },
    sections: [
      { title: "Camera: Look At", fields: [
        t("active", "Active", "Aim the camera at the focus point."),
        ...v3("position", "Focus position", -10, 10, 0.01, 2, "Look-at point in metres from the box centre."),
        r("fov", "Field of view", 0, 150, 0.5, 1, "Degrees; 0 keeps the lens field of view."),
        s("coordinate_space", "Coordinate space", [[0, "Fixed position"], [1, "Fixed orientation"]], "Keep the camera position fixed, or orbit around the focus point.", true),
        ...v3("camera_position", "Camera position", -10, 10, 0.01, 2, "Fixed position mode."),
        r("camera_radius", "Camera radius", 0.05, 20, 0.05, 2, "Distance from the focus point in fixed orientation mode."),
        r("yaw", "Yaw angle", -180, 180, 1, 1, "Turn around the focus point in fixed orientation mode."),
        r("pitch", "Pitch angle", -89, 89, 1, 1, "Degrees above the focus point in fixed orientation mode."),
      ] },
    ],
  },

  tone_curve: {
    label: "Tone Curve",
    category: "Scene",
    description: "The tone curve applied to the image: preset, exposure, contrast and gamma.",
    accepts: [],
    out: "scene",
    defaults: { preset: "filmic", points: [[0, 0], [0.25, 0.34], [0.6, 0.78], [1, 1]], exposure: 0.0, contrast: 1.0, gamma: 2.2, strength: 1.0 },
    sections: [
      { title: "Tone Curve", fields: [
        s("preset", "Preset", ["linear", "filmic", "aces"], "Starting curve shape."),
        r("exposure", "Exposure (stops)", -10, 10, 0.01, 2, "Applied before the curve."),
        r("contrast", "Contrast", 0, 4, 0.01, 2, "Around middle grey; 1 keeps it."),
        r("gamma", "Gamma", 0.1, 4, 0.01, 2, "Applied after the curve."),
        r("strength", "Strength", 0, 1, 0.01, 2, "How much of the curve is applied; 0 turns it off."),
      ] },
    ],
  },

  skybox: {
    label: "Skybox",
    category: "Scene",
    description: "A vertical gradient sky with optional grain and stars.",
    accepts: [],
    out: "scene",
    defaults: { top: [0.05, 0.09, 0.20], horizon: [0.42, 0.30, 0.32], bottom: [0.03, 0.03, 0.05], strength: 1.0, noise: 0.0, stars: 0.0 },
    sections: [
      { title: "Skybox", fields: [
        col("top", "Top colour", "Colour at the top of the sky."),
        col("horizon", "Horizon colour", "Colour at the horizon."),
        col("bottom", "Bottom colour", "Colour below the horizon."),
        r("strength", "Strength", 0, 4, 0.01, 2, "How much sky colour is added; 0 turns the sky off."),
        r("noise", "Grain", 0, 1, 0.01, 2, "Seamless grain mixed into the sky."),
        r("stars", "Stars", 0, 1, 0.01, 2, "How many stars show."),
      ] },
    ],
  },

  ground: {
    label: "Ground",
    category: "Scene",
    description: "A floor under the volume so the plume has something to cast on.",
    accepts: [],
    out: "scene",
    defaults: { height: -1.0, color: [0.16, 0.15, 0.15], roughness: 0.85, receive_shadows: true, soft_edge: 1.6 },
    sections: [
      { title: "Ground", fields: [
        r("height", "Height (m)", -5, 5, 0.01, 2, "Plane height in metres from the box centre."),
        col("color", "Colour"),
        r("roughness", "Roughness", 0, 1, 0.01, 2, "0 is a mirror, 1 is fully matte."),
        t("receive_shadows", "Receive shadows", "Let the plume darken the floor under it."),
        r("soft_edge", "Soft edge (m)", 0, 10, 0.01, 2, "Distance over which the floor fades into the sky."),
      ] },
    ],
  },

  volume_shade: {
    label: "Volume Shade",
    category: "Render",
    description: "The colour, lighting, scattering, AO, flames, smoke and fuel settings of the volume.",
    accepts: [],
    out: "scene",
    defaults: shadeDefaults(),
    sections: [
      { title: "Surface", fields: [
        col("albedo", "Albedo", "Colour the smoke scatters."),
        r("scatter", "Scatter", 0, 4, 0.01, 2, "How much light the smoke scatters back."),
        r("shadow_density", "Shadow density", 0, 4, 0.01, 2, "How dark the shadow side goes; 1 keeps the full shadow."),
        r("emission_scale", "Emission scale", 0, 8, 0.01, 2, "Multiplier on the fire the volume gives off."),
        num("steps", "March steps", 1, 0, "Steps per ray; 0 picks them from the quality setting."),
        t("jitter", "Jitter", "Trade banding for grain."),
      ] },
      { title: "Lighting", fields: [
        r("volumetric_shadow_intensity", "Volumetric shadow intensity", 0, 1, 0.01, 2),
        r("shapes_shadow_intensity", "Shapes shadow intensity", 0, 1, 0.01, 2),
        r("shadow_density_clamp", "Shadow density clamp", 0, 1, 0.01, 2),
        r("smoke_shadow_density", "Smoke shadow density", 0, 8, 0.01, 2),
        r("smoke_shadow_intensity", "Smoke shadow intensity", 0, 1, 0.01, 2),
        r("depth_min", "Depth range min (m)", 0, 100, 0.01, 2),
        r("depth_max", "Depth range max (m)", 0, 100, 0.01, 2),
      ] },
      { title: "Scattering", fields: [
        r("multiple_scattering", "Multiple scattering", 0, 1, 0.01, 2),
        r("flames_contribution", "Flames contribution", 0, 4, 0.01, 2),
        r("scattering_radius", "Scattering radius", 0, 4, 0.01, 2),
        r("scattering_occlusion", "Scattering occlusion", 0, 1, 0.01, 2),
        r("shadow_softness", "Shadow softness", 0, 1, 0.01, 2),
        r("cloud_powder", "Cloud powder", 0, 1, 0.01, 2),
      ] },
      { title: "Ambient occlusion", fields: [
        s("ao_active", "AO active", ON_OFF, "Turn ambient occlusion on.", true),
        r("ao_intensity", "AO intensity", 0, 4, 0.01, 2),
        r("ao_radius", "AO radius", 0, 10, 0.01, 2),
        r("ao_direct_scale", "AO direct scale", 0, 4, 0.01, 2),
        r("ao_direct_max", "AO direct max", 0, 4, 0.01, 2),
        r("ao_emissive_scale", "AO emissive scale", 0, 4, 0.01, 2),
        r("ao_emissive_max", "AO emissive max", 0, 4, 0.01, 2),
        col("ao_tint", "AO tint"),
      ] },
      { title: "Emission mask", fields: [
        t("emission_ramp_on", "Emission ramp on", "Colour the emission with the ramp."),
        s("emission_source", "Emission source", ["temperature", "density"], "Field the emission ramp reads."),
      ] },
      { title: "Flames", fields: [
        s("render_flames", "Render flames", ON_OFF, "Draw the flames.", true),
        r("flames_remap_min", "Flames remap min", 0, 8, 0.01, 2),
        r("flames_remap_max", "Flames remap max", 0, 8, 0.01, 2),
        r("flames_remap_ramp", "Flames remap ramp", 0, 4, 0.01, 2),
        s("flames_remap_clamp", "Flames remap clamp", ON_OFF, "", true),
        r("shaping_flames", "Flames shaping", 0, 4, 0.01, 2),
        r("shaping_density", "Density shaping", 0, 4, 0.01, 2),
        s("flames_coloring", "Flames colouring", ON_OFF, "Colour flames by the flame colour.", true),
        col("flames_colour", "Flame colour"),
        s("flames_translucent", "Translucent flames", ON_OFF, "", true),
        r("flames_translucent_level", "Translucent level", 0, 4, 0.01, 2),
        r("flames_translucent_width", "Translucent width", 0, 4, 0.01, 2),
        r("flames_min_limit", "Flames minimum limit", 0, 4, 0.01, 2),
        r("flames_density_scale", "Flames density scale", 0, 8, 0.01, 2),
        r("flames_opacity", "Flames opacity", 0, 1, 0.01, 2),
        r("flames_range_min", "Flames range min", 0, 1, 0.01, 2),
        r("flames_range_max", "Flames range max", 0, 1, 0.01, 2),
        r("temperature_range_min", "Temperature range min", 0, 1, 0.01, 2),
        r("temperature_range_max", "Temperature range max", 0, 1, 0.01, 2),
      ] },
      { title: "Smoke", fields: [
        s("render_smoke", "Render smoke", ON_OFF, "Draw the smoke.", true),
        s("smoke_remap_temperature", "Remap from temperature", ON_OFF, "", true),
        r("smoke_remap_min", "Smoke remap min", 0, 8, 0.01, 2),
        r("smoke_remap_max", "Smoke remap max", 0, 8, 0.01, 2),
        r("smoke_remap_ramp", "Smoke remap ramp", 0, 4, 0.01, 2),
        s("smoke_coloring", "Smoke colouring", ON_OFF, "", true),
        col("smoke_colour", "Smoke colour"),
        r("smoke_min_limit", "Smoke minimum limit", 0, 4, 0.01, 2),
        r("smoke_density_clamp", "Smoke density clamp", 0, 8, 0.01, 2),
        r("smoke_density_scale", "Smoke density scale", 0, 8, 0.01, 2),
        r("smoke_range_min", "Smoke range min", 0, 1, 0.01, 2),
        r("smoke_range_max", "Smoke range max", 0, 1, 0.01, 2),
      ] },
      { title: "Fuel", fields: [
        s("render_fuel", "Render fuel", ON_OFF, "Draw the fuel pass.", true),
        r("fuel_min_limit", "Fuel minimum limit", 0, 4, 0.01, 2),
        r("fuel_density_scale", "Fuel density scale", 0, 8, 0.01, 2),
        r("fuel_range_min", "Fuel range min", 0, 1, 0.01, 2),
        r("fuel_range_max", "Fuel range max", 0, 1, 0.01, 2),
        col("fuel_color", "Fuel colour"),
      ] },
      { title: "Output", fields: [
        s("render_volume", "Render volume", ON_OFF, "", true),
        s("render_particles", "Render particles", ON_OFF, "", true),
        s("alpha_blend", "Alpha blend", [[0, "Premultiplied"], [1, "Straight"]], "", true),
        s("emissive_alpha", "Emissive alpha", [[0, "None"], [1, "Black to alpha"], [2, "Luminance"]], "", true),
        s("invert_alpha", "Invert alpha", ON_OFF, "", true),
        s("shapes_rendering", "Shapes rendering", [[0, "Ignore"], [1, "Lit"], [2, "Unlit"], [3, "Black"], [4, "Holdout"]], "", true),
        r("shapes_masking", "Shapes masking", 0, 1, 0.01, 2, "How much of the solids shows; 1 is all of it."),
        s("invert_shapes_alpha", "Invert shapes alpha", ON_OFF, "", true),
        s("volume_occlude_particles", "Volume occludes particles", ON_OFF, "", true),
        s("particles_occlude_volume", "Particles occlude volume", ON_OFF, "", true),
        r("motion_blur", "Motion blur", 0, 4, 0.01, 2),
        r("mv_outer_blur", "MV outer blur", 0, 32, 0.1, 1),
        r("mv_inner_blur", "MV inner blur", 0, 32, 0.1, 1),
      ] },
    ],
  },

  blur: {
    label: "Blur",
    category: "Volume",
    description: "A soft blur over the density and temperature.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: { radius: 2.0, passes: 2 },
    sections: [
      { title: "Blur", fields: [
        r("radius", "Radius", 0, 16, 0.1, 1, "Blur reach in cells."),
        num("passes", "Passes", 1, 0, "How many blur passes run."),
      ] },
    ],
  },

  remap: {
    label: "Remap",
    category: "Volume",
    description: "Stretches the density between two levels.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: { low: 0.02, high: 1.0, curve: 1.0, clamp: true },
    sections: [
      { title: "Remap", fields: [
        r("low", "Low", 0, 8, 0.01, 2, "Density below this maps to zero."),
        r("high", "High", 0, 8, 0.01, 2, "Density at or above this maps to one."),
        r("curve", "Curve", 0.1, 8, 0.01, 2, "Exponent on the remapped value."),
        t("clamp", "Clamp", "Hold the result in 0 to 1."),
      ] },
    ],
  },

  transform: {
    label: "Transform",
    category: "Volume",
    description: "Moves, turns and scales the whole volume.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: { position: [0, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1] },
    sections: [
      { title: "Transform", fields: [
        ...v3("position", "Position", -2.16, 2.16, 0.001, 3, "Offset in metres."),
        ...v3("rotation", "Rotation", -360, 360, 0.1, 1, "Rotation in degrees."),
        ...v3("scale", "Scale", 0.01, 10, 0.01, 2, "Per-axis scale."),
      ] },
    ],
  },

  blend: {
    label: "Blend",
    category: "Volume",
    description: "Blends two volumes into one.",
    accepts: ["volume", "simulation"],
    out: "volume",
    defaults: { on: true, mode: "mix", factor: 0.5 },
    sections: [
      { title: "Blend", fields: [
        t("on", "On", "Run the blend."),
        s("mode", "Mode", ["mix", "add", "max", "multiply"], "How the second volume combines with the first."),
        r("factor", "Factor", 0, 1, 0.01, 2),
      ] },
    ],
  },

  volume_blur: {
    label: "Volume Processing: Blur",
    category: "Volume",
    description: "EmberGen Volume Processing Blur: post-process mode, channel styles, sharpen and dilate.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: {
      on: true, post_process: "none", motion_blur_intensity: 0.5, smoke_style: "box", temperature_style: "box",
      fuel_style: "box", flames_style: "box", sharpen: [0, 0, 0, 0, 0], dilate: [0, 0, 0, 0, 0], dilate_softness: 0.0,
    },
    sections: [
      { title: "Post process", fields: [
        t("on", "On", "Run this volume processing node."),
        s("post_process", "Post process", ["none", "motion_blur", "sharpen", "dilate"], "What the node does to the volume."),
        r("motion_blur_intensity", "Motion blur intensity", 0, 4, 0.01, 2),
        s("smoke_style", "Smoke style", CHANNEL_STYLES, "Filter shape on the smoke channel."),
        s("temperature_style", "Temperature style", CHANNEL_STYLES),
        s("fuel_style", "Fuel style", CHANNEL_STYLES),
        s("flames_style", "Flames style", CHANNEL_STYLES),
        r("dilate_softness", "Dilate softness", 0, 1, 0.01, 2),
      ] },
      { title: "Sharpen", fields: [0, 1, 2, 3, 4].map((i) => r(`sharpen.${i}`, `Sharpen step ${i + 1}`, -2, 2, 0.01, 2, i === 0 ? "Per step of the filter; negative values blur." : "")) },
      { title: "Dilate", fields: [0, 1, 2, 3, 4].map((i) => r(`dilate.${i}`, `Dilate step ${i + 1}`, -1, 1, 0.01, 2, i === 0 ? "Grow or shrink the volume per step." : "")) },
    ],
  },

  volume_remap: {
    label: "Volume Processing: Remap",
    category: "Volume",
    description: "EmberGen Volume Processing Remap: noise source, target field, operator and range mapping.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: {
      on: true, active: false, source: "smoke", noise_seed: 1, noise_scale: 1.0, noise_position: [0, 0, 0],
      noise_speed: 0.0, noise_octaves: 3, noise_lacunarity: 2.0, noise_gain: 0.5, constant_amplitude: 1.0,
      target: "smoke", operator: "multiply", source_range: [0, 1], target_range: [0, 1],
      interpolation: "linear", remapping_curve: [0, 1 / 3, 2 / 3, 1], masking_source: "none", masking_range: [0, 1],
    },
    sections: [
      { title: "Modulation", fields: [
        t("on", "On", "Run this volume processing node."),
        t("active", "Active", "Apply the remap modulation."),
        s("source", "Source", MOD_SOURCES, "Field or noise the modulation reads."),
        s("target", "Target", MOD_TARGETS, "Field the modulation writes."),
        s("operator", "Operator", ["replace", "add_sub", "min", "max", "multiply"], "How the source changes the target."),
        r("source_range.0", "Source range min", -10, 10, 0.01, 2),
        r("source_range.1", "Source range max", -10, 10, 0.01, 2),
        r("target_range.0", "Target range min", -10, 10, 0.01, 2),
        r("target_range.1", "Target range max", -10, 10, 0.01, 2),
        s("interpolation", "Interpolation", ["linear", "smooth", "constant"], "Remap curve interpolation."),
        s("masking_source", "Masking source", MOD_SOURCES, "Optional field that limits where the modulation applies."),
        r("masking_range.0", "Mask range min", 0, 10, 0.01, 2),
        r("masking_range.1", "Mask range max", 0, 10, 0.01, 2),
      ] },
      { title: "Noise", fields: [
        num("noise_seed", "Noise seed", 1, 0),
        r("noise_scale", "Noise scale", 0.01, 32, 0.01, 2),
        ...v3("noise_position", "Noise position", -10, 10, 0.01, 2),
        r("noise_speed", "Noise speed", -10, 10, 0.01, 2),
        num("noise_octaves", "Noise octaves", 1, 0),
        r("noise_lacunarity", "Noise lacunarity", 1, 8, 0.01, 2),
        r("noise_gain", "Noise gain", 0, 1, 0.01, 2),
        r("constant_amplitude", "Constant amplitude", -10, 10, 0.01, 2),
      ] },
    ],
  },

  volume_transform: {
    label: "Volume Processing: Transform",
    category: "Volume",
    description: "EmberGen Volume Processing Transform: placement, scale and slice mask.",
    accepts: ["simulation", "volume"],
    out: "volume",
    defaults: {
      on: true, position: [0, 0, 0], rotation: [0, 0, 0], scale: [1, 1, 1],
      slice_on: false, slice_offset: 0.0, slice_width: 0.1, slice_ramp: 1.0, slice_axis: "x",
    },
    sections: [
      { title: "Transform", fields: [
        t("on", "On", "Run this volume processing node."),
        ...v3("position", "Position", -2.16, 2.16, 0.001, 3, "Offset in metres."),
        ...v3("rotation", "Rotation", -360, 360, 0.1, 1, "Rotation in degrees."),
        ...v3("scale", "Scale", 0.01, 10, 0.01, 2),
      ] },
      { title: "Slice mask", fields: [
        t("slice_on", "Slice on", "Cut the volume with a slice plane."),
        s("slice_axis", "Slice axis", ["x", "y", "z"], "Axis the slice plane is perpendicular to."),
        r("slice_offset", "Slice offset", -2.16, 2.16, 0.001, 3, "Plane position in metres."),
        r("slice_width", "Slice width", 0, 2.16, 0.001, 3),
        r("slice_ramp", "Slice ramp", 0, 4, 0.01, 2),
      ] },
    ],
  },

  volume_blend: {
    label: "Volume Processing: Blend",
    category: "Volume",
    description: "EmberGen Volume Processing Blend: mode, factor and which channels blend.",
    accepts: ["volume", "simulation"],
    out: "volume",
    defaults: { on: true, mode: "mix", factor: 0.5, blend_smoke: true, blend_temperature: true, blend_age: true },
    sections: [
      { title: "Blend", fields: [
        t("on", "On", "Run this volume processing node."),
        s("mode", "Mode", ["mix", "add", "max", "multiply"], "How the second volume combines with the first."),
        r("factor", "Factor", 0, 1, 0.01, 2),
        t("blend_smoke", "Blend smoke", "Blend the smoke channel."),
        t("blend_temperature", "Blend temperature", "Blend the temperature channel."),
        t("blend_age", "Blend age", "Blend the smoke age channel."),
      ] },
    ],
  },

  mesh_import: {
    label: "Mesh Import",
    category: "Import",
    description: "An OBJ mesh with frame sequence playback, rendering and channel mask rows.",
    accepts: [],
    out: "shape",
    defaults: {
      mesh: { mode: "collide", path: "assets/meshes/chalice.obj", samples: 2000, offset: [0, 0, 0], scale: 1.0, rotation: [0, 0, 0], density: 0.6, temperature: 0.0, seed: 1 },
      ...flowDefaults(), seed_domain: 0,
    },
    sections: [
      { ...meshShapeSection("Asset"), fields: [...meshShapeSection("Asset").fields, num("seed_domain", "Seed domain", 1, 0, "Domain that owns this mesh import: 0 seeds the first domain, 1 the second, and so on.")] },
      ...flowSections(),
    ],
  },

  vdb_import: {
    label: "VDB Import",
    category: "Import",
    description: "A VDB grid or numbered sequence placed into the box and used as a volume source.",
    accepts: [],
    out: "scene",
    defaults: vdbDefaults(),
    sections: [
      { title: "Asset", fields: vdbFields("").map((field) => ({ ...field, path: field.path.replace(/^\./, "") })) },
    ],
  },

  camera_import: {
    label: "Camera Import",
    category: "Import",
    description: "A camera read from a small JSON file, with its placement and field of view. The browser loads the chosen local file in the node panel.",
    accepts: [],
    out: "scene",
    defaults: { path: "", enabled: true, position: [2.0, 1.0, 2.0], target: [0, 0, 0], field_of_view: 45.0 },
    sections: [
      { title: "Asset", fields: [
        txt("path", "Camera file", "Path to a small camera JSON file on desktop; the browser loads the chosen local file. Loaded data is not saved."),
        t("enabled", "Enabled", "Use the imported camera."),
      ] },
      { title: "Transform", fields: [
        ...v3("position", "Position", -100, 100, 0.01, 2, "Metres from the box centre."),
        ...v3("target", "Target", -100, 100, 0.01, 2, "Look-at point in metres."),
        r("field_of_view", "Field of view", 1, 179, 0.5, 1, "Degrees."),
      ] },
    ],
  },

  midi_import: {
    label: "MIDI Import",
    category: "Import",
    description: "A MIDI file whose channels drive simulation values over the timeline. The browser loads the chosen local .mid or JSON note file in the node panel.",
    accepts: [],
    out: "scene",
    defaults: { path: "", tempo: 0.0 },
    sections: [
      { title: "MIDI Import", fields: [
        txt("path", "MIDI file", "Path to a .mid or JSON note file on desktop; the browser loads the chosen local file. Loaded data is not saved."),
        r("tempo", "Tempo (BPM)", 0, 300, 0.1, 1, "0 uses the tempo in the MIDI file."),
      ] },
    ],
  },
};

export const NODE_TYPE_LABELS = {
  simulation: "Simulation",
  emitter: "Emitter",
  particle_emitter: "Particle Emitter",
  burst: "Shapes: Burst",
  export_particles: "Export: Particles",
  modulator: "Modulator",
  mod_constant: "Modulator: Constant",
  mod_cycle: "Modulator: Cycle",
  mod_combine: "Modulator: Combine",
  mod_adsr: "Modulator: ADSR",
  oscillator: "Oscillator",
  import: "Import",
  shape: "Shape",
  shape_transform: "Shape: Transform",
  shape_blend: "Shape: Blend",
  shape_modifier: "Shape: Modifier",
  shape_noise: "Shape: Noise",
  force: "Force",
  collider: "Collider",
  cylinder_collider: "Cylinder Collider",
  volume_mask: "Mask",
  colour_ramp: "Colour Ramp",
  gradient_map: "Gradient Map",
  colour_adjust: "Colour Adjust",
  colour: "Color",
  colour_selector: "Color: Selector",
  point_light: "Point Light",
  spot_light: "Spot Light",
  directional_light: "Directional Light",
  ambient: "Ambient",
  volume_light: "Volumetric Light",
  camera: "Camera",
  camera_look_at: "Camera: Look At",
  tone_curve: "Tone Curve",
  skybox: "Skybox",
  ground: "Ground",
  volume_shade: "Volume Shade",
  blur: "Blur",
  remap: "Remap",
  transform: "Transform",
  blend: "Blend",
  volume_blur: "Volume Processing: Blur",
  volume_remap: "Volume Processing: Remap",
  volume_transform: "Volume Processing: Transform",
  volume_blend: "Volume Processing: Blend",
  mesh_import: "Mesh Import",
  vdb_import: "VDB Import",
  camera_import: "Camera Import",
  midi_import: "MIDI Import",
  render: "Render",
};

const HANDLED = {
  simulation: "The solver settings: domains, simulation, time, projection, combustion, dissipation, diffusion, vorticity and forces.",
  emitter: "A source of fuel and temperature linked to the Simulation node.",
  particle_emitter: "A cloud of small puffs that writes into the same fields.",
  burst: "A packet of particles injected into the volume.",
  shape: "A primitive shape sampled by an emitter or used as a collider.",
  render: "The look of the finished volume and the render passes.",
  force: "A volume force applied to the smoke or the particle sprites.",
  collider: "A solid that smoke cannot enter.",
  cylinder_collider: "A cylinder collider along any axis.",
};

const MENU_ORDER = [
  ["Simulation", ["simulation"]],
  ["Emit", ["emitter", "particle_emitter", "burst"]],
  ["Shape", ["shape", "shape_transform", "shape_blend", "shape_modifier", "shape_noise"]],
  ["Force", ["force"]],
  ["Collider", ["collider", "cylinder_collider"]],
  ["Mask", ["volume_mask"]],
  ["Modulator", ["modulator", "mod_constant", "mod_cycle", "mod_combine", "mod_adsr", "oscillator"]],
  ["Light", ["point_light", "spot_light", "directional_light", "ambient", "volume_light"]],
  ["Scene", ["camera", "camera_look_at", "tone_curve", "skybox", "ground", "colour_ramp", "gradient_map", "colour_adjust", "colour", "colour_selector"]],
  ["Render", ["render", "volume_shade"]],
  ["Volume", ["blur", "remap", "transform", "blend", "volume_blur", "volume_remap", "volume_transform", "volume_blend"]],
  ["Import", ["import", "mesh_import", "vdb_import", "camera_import", "midi_import"]],
  ["Export", ["export_particles"]],
];

export const ADD_MENU_GROUPS = MENU_ORDER.map(([category, types]) => ({
  category,
  kinds: types.map((type) => ({
    type,
    label: NODE_TYPE_LABELS[type],
    description: NODE_SCHEMAS[type]?.description ?? HANDLED[type] ?? "",
  })),
}));
