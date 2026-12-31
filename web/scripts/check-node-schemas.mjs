#!/usr/bin/env node
// Static check for web/src/node-schemas.js.
// Every catalogue type has a label and an add-menu row; every schema field
// path resolves in its defaults; field kinds and options are well formed.
import { NODE_SCHEMAS, NODE_TYPE_LABELS, ADD_MENU_GROUPS } from "../src/node-schemas.js";

const CATALOGUE = [
  "simulation", "emitter", "particle_emitter", "burst", "export_particles", "shape",
  "shape_transform", "shape_blend", "shape_modifier", "shape_noise", "force", "collider",
  "cylinder_collider", "volume_mask", "colour_ramp", "gradient_map", "colour_adjust", "colour",
  "colour_selector", "point_light", "spot_light", "directional_light", "ambient", "volume_light",
  "camera", "camera_look_at", "modulator", "mod_constant", "mod_cycle", "mod_combine", "mod_adsr",
  "tone_curve", "skybox", "ground", "volume_shade", "blur", "remap", "transform", "blend",
  "volume_blur", "volume_remap", "volume_transform", "volume_blend", "import", "mesh_import",
  "vdb_import", "camera_import", "midi_import", "render", "oscillator",
];
const HANDLED = ["simulation", "emitter", "particle_emitter", "burst", "shape", "render", "force", "collider", "cylinder_collider"];
const KINDS = ["range", "number", "toggle", "select", "color", "text"];
const CATEGORIES = ["Shape", "Force", "Collider", "Mask", "Export", "Light", "Scene", "Render", "Volume", "Modulator", "Import", "Utility"];

let failed = 0;
const bad = (msg) => { failed++; console.log("FAIL " + msg); };
const getPath = (obj, path) => path.split(".").reduce((o, k) => (o == null ? undefined : o[k]), obj);
const walk = (node, prefix) => {
  if (Array.isArray(node)) node.forEach((v, i) => walk(v, `${prefix}.${i}`));
  else if (node && typeof node === "object") for (const [k, v] of Object.entries(node)) walk(v, `${prefix}.${k}`);
  else if (node === undefined) bad(`undefined at ${prefix}`);
};

if (CATALOGUE.length !== 50) bad(`catalogue count ${CATALOGUE.length}`);
for (const type of CATALOGUE) {
  if (!NODE_TYPE_LABELS[type]) bad(`no label for ${type}`);
  if (!HANDLED.includes(type) && !NODE_SCHEMAS[type]) bad(`no schema for ${type}`);
}
for (const type of Object.keys(NODE_SCHEMAS)) {
  if (!CATALOGUE.includes(type)) bad(`schema for unknown kind ${type}`);
  if (!HANDLED.includes(type) && NODE_TYPE_LABELS[type] !== NODE_SCHEMAS[type].label) bad(`label mismatch ${type}`);
}
const schemaKinds = Object.keys(NODE_SCHEMAS);
let fields = 0;
for (const [type, schema] of Object.entries(NODE_SCHEMAS)) {
  if (!CATEGORIES.includes(schema.category)) bad(`${type}: category ${schema.category}`);
  if (!Array.isArray(schema.accepts)) bad(`${type}: accepts`);
  if (!Array.isArray(schema.sections) || !schema.sections.length) bad(`${type}: no sections`);
  if (!schema.description) bad(`${type}: no description`);
  const seen = new Set();
  for (const [i, section] of schema.sections.entries()) {
    if (!section.title) bad(`${type}: section ${i} has no title`);
    for (const field of section.fields) {
      fields++;
      if (!field.path || !field.label) bad(`${type}: field missing path or label`);
      if (seen.has(field.path)) bad(`${type}: duplicate path ${field.path}`);
      seen.add(field.path);
      if (!KINDS.includes(field.kind)) bad(`${type}.${field.path}: kind ${field.kind}`);
      if (getPath(schema.defaults, field.path) === undefined) bad(`${type}.${field.path}: no default value`);
      if (field.kind === "select") {
        if (!Array.isArray(field.options) || field.options.length < 2) bad(`${type}.${field.path}: select options`);
        if (field.numeric && !field.options.every((o) => typeof o.value === "number")) bad(`${type}.${field.path}: numeric option not a number`);
      }
      if (field.kind === "range") {
        if (!(field.min < field.max) || !(field.step > 0)) bad(`${type}.${field.path}: range bounds`);
      }
      if (field.kind === "color") {
        const v = getPath(schema.defaults, field.path);
        if (!Array.isArray(v) || v.length !== 3 || v.some((x) => typeof x !== "number" || x < 0 || x > 1)) bad(`${type}.${field.path}: colour default ${JSON.stringify(v)}`);
      }
    }
  }
  walk(schema.defaults, `${type}.defaults`);
}
// VDB Import and Import share the VDB transform rows the desktop VDB Import
// panel shows: unit scale and up axis edit and save with the project.
for (const [type, paths] of [["vdb_import", ["unit_scale", "up_axis"]], ["import", ["volume.unit_scale", "volume.up_axis"]]]) {
  const schema = NODE_SCHEMAS[type];
  const fieldPaths = schema ? schema.sections.flatMap((sec) => sec.fields.map((f) => f.path)) : [];
  for (const path of paths) {
    if (!fieldPaths.includes(path)) bad(`${type}: missing VDB transform field ${path}`);
    if (getPath(schema?.defaults || {}, path) === undefined) bad(`${type}: missing default for ${path}`);
  }
  if (getPath(schema?.defaults || {}, `${paths[0]}`) !== 1) bad(`${type}: unit scale default is not 1`);
  if (getPath(schema?.defaults || {}, `${paths[1]}`) !== "y") bad(`${type}: up axis default is not y`);
}

const menuTypes = ADD_MENU_GROUPS.flatMap((g) => g.kinds.map((k) => k.type));
if (menuTypes.length !== 50 || new Set(menuTypes).size !== 50) bad(`menu count ${menuTypes.length}/${new Set(menuTypes).size}`);
for (const type of CATALOGUE) if (!menuTypes.includes(type)) bad(`menu missing ${type}`);
for (const group of ADD_MENU_GROUPS) for (const k of group.kinds) {
  if (!k.label || !k.description) bad(`menu entry ${k.type} incomplete`);
}
if (failed) { console.log(`node schema check failed: ${failed}`); process.exit(1); }
console.log(`node schema check passed: ${schemaKinds.length} schemas, ${menuTypes.length} menu kinds, ${fields} fields, ${CATALOGUE.length - schemaKinds.length} handled elsewhere`);
const perKind = schemaKinds.map((t) => `${t}:${NODE_SCHEMAS[t].sections.reduce((n, s) => n + s.fields.length, 0)}`).join(" ");
console.log(perKind);
