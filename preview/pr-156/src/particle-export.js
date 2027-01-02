// Pure mapping between the saved Export: Particles node and the browser
// Particle stream export controls (v0.70.0 item 3).
//
// The desktop node stores a filename/base path, frame_range, frame_step,
// spawn_range, format, stream_type, one_file_per_frame and spawn_per_frame.
// The web Export dialog edits the same fields. The browser downloads to the
// browser's Downloads folder, so the directory part of the desktop filename is
// preserved in the node but is not editable in the dialog.

export const PARTICLE_EXPORT_DEFAULTS = Object.freeze({
  active: true,
  filename: "particles",
  format: "json",
  spawn_range: [0, 60],
  frame_step: 1,
  frame_range: [0, 10],
  one_file_per_frame: true,
  spawn_per_frame: false,
  stream_type: "full",
});

function u32(value, fallback) {
  const n = Number(value);
  if (!Number.isFinite(n)) return fallback;
  return Math.max(0, Math.min(0xffffffff, Math.trunc(n)));
}

/** Splits a desktop filename into its directory prefix and base name. */
export function splitParticleFilename(filename) {
  const raw = String(filename ?? "").replace(/\\/g, "/").trim() || PARTICLE_EXPORT_DEFAULTS.filename;
  const cut = raw.lastIndexOf("/");
  if (cut < 0) return { directory: "", base: raw };
  return { directory: raw.slice(0, cut), base: raw.slice(cut + 1) || PARTICLE_EXPORT_DEFAULTS.filename };
}

/** Sanitized manifest/archive base name; keeps [A-Za-z0-9._-] only. */
export function sanitizeParticleName(name) {
  return String(name ?? "").trim().replace(/[^A-Za-z0-9._-]+/g, "-").replace(/^[.-]+/, "") || "particles";
}

/** Dialog control values from a saved export_particles node (or defaults). */
export function particleControlsFromNode(node) {
  const base = node && typeof node === "object" ? node : PARTICLE_EXPORT_DEFAULTS;
  const defaults = PARTICLE_EXPORT_DEFAULTS;
  const parts = splitParticleFilename(base.filename ?? defaults.filename);
  const range = Array.isArray(base.frame_range) ? base.frame_range : defaults.frame_range;
  const spawn = Array.isArray(base.spawn_range) ? base.spawn_range : defaults.spawn_range;
  return {
    filename: parts.base,
    directory: parts.directory,
    format: base.format === "csv" ? "csv" : "json",
    stream: base.stream_type === "points" ? "points" : "full",
    oneFilePerFrame: base.one_file_per_frame !== false,
    spawnPerFrame: base.spawn_per_frame === true,
    start: u32(range[0], defaults.frame_range[0]),
    end: u32(range[1], defaults.frame_range[1]),
    step: Math.max(1, u32(base.frame_step, defaults.frame_step)),
    spawnStart: u32(spawn[0], defaults.spawn_range[0]),
    spawnEnd: u32(spawn[1], defaults.spawn_range[1]),
  };
}

/**
 * Fields written back to the saved export_particles node. The existing node's
 * directory prefix and active flag are kept; every dialog control maps to its
 * desktop field name and range is stored as a two-element integer array.
 */
export function particleNodePatchFromControls(controls = {}, existingNode = null) {
  const existing = existingNode && typeof existingNode === "object" ? existingNode : {};
  const defaults = PARTICLE_EXPORT_DEFAULTS;
  const parts = splitParticleFilename(existing.filename ?? defaults.filename);
  const rawName = controls.filename ?? controls.name;
  const base = String(rawName ?? "").trim() || parts.base || defaults.filename;
  const format = controls.format === "csv" ? "csv" : "json";
  const stream = controls.stream === "points" ? "points" : "full";
  const one = controls.oneFilePerFrame ?? controls.one_file_per_frame;
  const spawnPerFrame = controls.spawnPerFrame ?? controls.spawn_per_frame;
  const range = Array.isArray(controls.frame_range) ? controls.frame_range : [controls.start, controls.end];
  const spawn = Array.isArray(controls.spawn_range) ? controls.spawn_range : [controls.spawnStart ?? controls.spawn_start, controls.spawnEnd ?? controls.spawn_end];
  return {
    active: existing.active !== undefined ? Boolean(existing.active) : true,
    filename: parts.directory ? `${parts.directory}/${base}` : base,
    format,
    spawn_range: [u32(spawn[0], defaults.spawn_range[0]), u32(spawn[1], defaults.spawn_range[1])],
    frame_step: Math.max(1, u32(controls.frame_step ?? controls.step, defaults.frame_step)),
    frame_range: [u32(range[0], defaults.frame_range[0]), u32(range[1], defaults.frame_range[1])],
    one_file_per_frame: one === undefined ? true : Boolean(typeof one === "string" ? one !== "0" && one !== "false" : one),
    spawn_per_frame: Boolean(typeof spawnPerFrame === "string" ? spawnPerFrame === "1" || spawnPerFrame === "true" : spawnPerFrame),
    stream_type: stream,
  };
}
