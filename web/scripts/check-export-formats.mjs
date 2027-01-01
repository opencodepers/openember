#!/usr/bin/env node
// Self-test for web/src/export-formats.js: ZIP, EXR and the VDB header check.
// Writes only into a temp folder under /tmp and removes it at the end.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { crc32, makeZip, readZip, encodeExrRgba, encodeExrLayers, encodeGif, toHalf, srgbChannelToLinear, validateVdbHeader, fnv1a64Hex, particleFrameList, particleFileName, particleManifestPath, particleExpectedFiles, particleManifestCompatible, particleResumePlan, buildParticleRangeZip, particleZipResumePlan, combineParticleFrames, rangeManifestPath, rangeFrameFileName, rangeExpectedFiles, rangeResumePlan, rangeManifest } from "../src/export-formats.js";
import { PARTICLE_EXPORT_DEFAULTS, particleControlsFromNode, particleNodePatchFromControls, splitParticleFilename, sanitizeParticleName } from "../src/particle-export.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..");
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "openember-export-check-"));
let failed = 0;

// Real wasm engine and the shared Rust particle manifest builder. The page
// build leaves web/dist/openember_web.wasm; CI builds it before this script.
const wasmPath = path.join(repo, "web", "dist", "openember_web.wasm");
let particleEngine = null;
async function loadParticleEngine() {
  if (particleEngine) return particleEngine;
  if (!fs.existsSync(wasmPath)) throw new Error(`missing ${wasmPath}; run node web/scripts/build-web.mjs first`);
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), {});
  const ex = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const put = (text) => {
    const data = encoder.encode(text);
    const ptr = ex.oe_input_ptr(data.length);
    new Uint8Array(ex.memory.buffer, ptr, data.length).set(data);
    return data.length;
  };
  const putBytes = (data) => {
    const ptr = ex.oe_input_ptr(data.length);
    new Uint8Array(ex.memory.buffer, ptr, data.length).set(data);
    return data.length;
  };
  const output = () => decoder.decode(new Uint8Array(ex.memory.buffer, ex.oe_output_ptr(), ex.oe_output_len()));
  const message = () => decoder.decode(new Uint8Array(ex.memory.buffer, ex.oe_message_ptr(), ex.oe_message_len()));
  const call = (code, what) => { if (code !== 0) throw new Error(`${what}: ${message() || code}`); };
  call(ex.oe_load_project(put(fs.readFileSync(path.join(repo, "assets", "examples", "particle-sparks.ember"), "utf8")), 16), "load particle project");
  particleEngine = { ex, put, putBytes, output, call };
  return particleEngine;
}
function buildParticleManifest(spec) {
  const { ex, put, output, call } = particleEngine;
  const len = put(JSON.stringify(spec));
  call(ex.oe_particle_manifest(len), "particle manifest");
  return output();
}
function particleFrameText(frame, spec) {
  const { ex, put, output, call } = particleEngine;
  put("");
  const fmt = spec.format === "csv" ? 1 : 0;
  const full = spec.stream === "full" ? 1 : 0;
  const range = Array.isArray(spec.spawn_range) ? spec.spawn_range : [0, 60];
  if (typeof ex.oe_particles_export_range === "function") {
    call(ex.oe_particles_export_range(frame >>> 0, fmt, full, spec.spawn_per_frame ? 1 : 0, range[0] >>> 0, range[1] >>> 0), `particle export frame ${frame}`);
  } else {
    call(ex.oe_particles_export_spawn(frame >>> 0, fmt, full, spec.spawn_per_frame ? 1 : 0), `particle export frame ${frame}`);
  }
  return output();
}
function vdbExportTransform(unitScale = 1, upAxis = "y") {
  const { ex, output, call } = particleEngine;
  call(ex.oe_export_vdb_transform(unitScale, upAxis === "z" ? 1 : 0), "vdb export");
  const len = ex.oe_vdb_len();
  return new Uint8Array(ex.memory.buffer, ex.oe_vdb_ptr(), len).slice();
}
function vdbImportTransform(bytes, unitScale = 1, upAxis = "y") {
  const { ex, putBytes, output, call } = particleEngine;
  putBytes(bytes);
  call(ex.oe_import_vdb(bytes.length, unitScale, upAxis === "z" ? 1 : 0), "vdb import");
  return JSON.parse(output());
}
// Turns a real compact VDB export into a hostile 512^3 header fixture by
// rewriting each file_bbox_max vec3i metadata value to 511. The tree stays
// small, so this is a small valid OpenVDB file claiming 512^3 cells per grid.
function forgeHostileVdbBbox(bytes, max = [511, 511, 511]) {
  const out = bytes instanceof Uint8Array ? new Uint8Array(bytes) : new Uint8Array(bytes);
  const view = new DataView(out.buffer, out.byteOffset, out.byteLength);
  const needle = new TextEncoder().encode("file_bbox_max");
  let patched = 0;
  for (let i = 0; i + needle.length <= out.length; i++) {
    let match = true;
    for (let k = 0; k < needle.length; k++) if (out[i + k] !== needle[k]) { match = false; break; }
    if (!match) continue;
    let p = i + needle.length;
    const typeLen = view.getUint32(p, true); p += 4;
    const type = String.fromCharCode(...out.slice(p, p + typeLen)); p += typeLen;
    const size = view.getUint32(p, true); p += 4;
    if (type !== "vec3i" || size !== 12) continue;
    for (let axis = 0; axis < 3; axis++) view.setInt32(p + axis * 4, max[axis], true);
    patched++;
    i = p + 11;
  }
  return { bytes: out, patched };
}
function ok(name, pass, detail = "") {
  if (!pass) failed++;
  console.log(`${pass ? "ok  " : "FAIL"} ${name}${detail ? "  [" + detail + "]" : ""}`);
}

try {
  // ---------------------------------------------------------------- CRC / ZIP
  ok("CRC-32 of '123456789' is 0xcbf43926", crc32(new TextEncoder().encode("123456789")) === 0xcbf43926);
  const big = new Uint8Array(10 * 1024 * 1024);
  for (let i = 0; i < big.length; i++) big[i] = (i * 31 + 7) & 0xff;
  const files = [
    { name: "frames/frame_0000.png", data: new Uint8Array([0x89, 0x50, 0x4e, 0x47, 1, 2, 3, 4]) },
    { name: "frames/frame_0001.txt", data: "hello OpenEmber 0.59.0\n" },
    { name: "big.bin", data: big },
    { name: "empty.dat", data: new Uint8Array(0) },
    { name: "unicode/naïve.txt", data: "utf-8 name\n" },
  ];
  const zip = makeZip(files);
  const zipPath = path.join(tmp, "test.zip");
  fs.writeFileSync(zipPath, zip);
  let unzipOk = false, unzipOut = "";
  try {
    unzipOut = execFileSync("unzip", ["-t", zipPath], { encoding: "utf8" });
    unzipOk = true;
  } catch (err) {
    unzipOut = String(err.stdout || err.message);
  }
  ok("unzip -t accepts the ZIP", unzipOk && /No errors detected/.test(unzipOut), unzipOut.trim().split("\n").slice(-1)[0]);
  // unzip's own listing converts the UTF-8 name on this locale, so it is
  // checked for the ASCII entries here and Python checks every exact name.
  const listing = execFileSync("unzip", ["-Z1", zipPath], { encoding: "utf8" }).trim().split("\n");
  const asciiNames = ["frames/frame_0000.png", "frames/frame_0001.txt", "big.bin", "empty.dat"];
  ok("unzip lists every ASCII entry", listing.length === files.length && asciiNames.every((n) => listing.includes(n)), listing.join(", "));
  const py = execFileSync("python3", ["-c", `
import sys, zipfile, hashlib, pathlib
z = zipfile.ZipFile(sys.argv[1])
assert z.testzip() is None
want = ${JSON.stringify(files.map((f) => ({ name: f.name, size: typeof f.data === "string" ? new TextEncoder().encode(f.data).length : f.data.length, crc: crc32(typeof f.data === "string" ? new TextEncoder().encode(f.data) : f.data) })))}
for e in want:
    info = z.getinfo(e["name"])
    data = z.read(e["name"])
    assert info.file_size == e["size"], (e, info.file_size)
    assert info.CRC == e["crc"], (e, info.CRC)
    assert len(data) == e["size"], (e, len(data))
    assert info.compress_type == zipfile.ZIP_STORED
print("zipfile ok", len(want))
`, zipPath], { encoding: "utf8" });
  ok("Python zipfile reads every entry with matching CRC and size", /zipfile ok 5/.test(py), py.trim());
  const bigRound = fs.readFileSync(zipPath);
  const bigOffset = bigRound.indexOf(Buffer.from(files[2].data.subarray(0, 16)));
  ok("10 MB entry is stored byte for byte", bigOffset > 0 && bigRound.subarray(bigOffset, bigOffset + big.length).equals(Buffer.from(big)), `${big.length} bytes`);
  let dup = false, badPath = false;
  try { makeZip([{ name: "a", data: "" }, { name: "a", data: "" }]); } catch { dup = true; }
  try { makeZip([{ name: "../escape", data: "" }]); } catch { badPath = true; }
  ok("makeZip rejects duplicate and unsafe names", dup && badPath);

  // --------------------------------------------------------------------- EXR
  const w = 7, h = 3;
  const rgba = new Float32Array(w * h * 4);
  for (let i = 0; i < rgba.length; i++) rgba[i] = (i - 40) * 0.125;
  // Put a few values outside 0..1 and a negative value in the test image.
  rgba[0] = 0.0; rgba[1] = 0.25; rgba[2] = 1.5; rgba[3] = 0.75;
  rgba[4] = -2.0;
  const exr = encodeExrRgba(w, h, rgba);
  const exrPath = path.join(tmp, "test.exr");
  fs.writeFileSync(exrPath, exr);
  const ev = new DataView(exr.buffer, exr.byteOffset, exr.byteLength);
  ok("EXR magic and version", ev.getUint32(0, true) === 0x01312f76 && ev.getUint32(4, true) === 2);
  let cursor = 8;
  const attrs = {};
  const cstr = () => {
    let s = "";
    while (exr[cursor] !== 0) s += String.fromCharCode(exr[cursor++]);
    cursor++;
    return s;
  };
  while (true) {
    const name = cstr();
    if (!name) break;
    const kind = cstr();
    const size = ev.getUint32(cursor, true); cursor += 4;
    const data = exr.subarray(cursor, cursor + size); cursor += size;
    attrs[name] = { kind, data };
  }
  const headerEnd = cursor;
  ok("EXR header has the required attributes in order", Object.keys(attrs).join(",") === "channels,compression,dataWindow,displayWindow,lineOrder,pixelAspectRatio,screenWindowCenter,screenWindowWidth", Object.keys(attrs).join(","));
  const dw = attrs.dataWindow.data;
  ok("EXR dataWindow is 0,0,w-1,h-1", ev.getInt32(dw.byteOffset, true) === 0 && ev.getInt32(dw.byteOffset + 4, true) === 0 && ev.getInt32(dw.byteOffset + 8, true) === w - 1 && ev.getInt32(dw.byteOffset + 12, true) === h - 1);
  ok("EXR compression is NO_COMPRESSION", attrs.compression.data.length === 1 && attrs.compression.data[0] === 0);
  const ch = [];
  let cc = 0;
  while (attrs.channels.data[cc] !== 0) {
    let nm = "";
    while (attrs.channels.data[cc] !== 0) nm += String.fromCharCode(attrs.channels.data[cc++]);
    cc++;
    const dv = new DataView(attrs.channels.data.buffer, attrs.channels.data.byteOffset);
    const ptype = dv.getInt32(cc, true);
    const xs = dv.getInt32(cc + 8, true);
    const ys = dv.getInt32(cc + 12, true);
    ch.push({ name: nm, ptype, xs, ys });
    cc += 16;
  }
  ok("EXR channels are A,B,G,R float with sampling 1", ch.map((c) => c.name).join(",") === "A,B,G,R" && ch.every((c) => c.ptype === 2 && c.xs === 1 && c.ys === 1), ch.map((c) => `${c.name}:${c.ptype}`).join(" "));
  const tableStart = headerEnd;
  const blockStart = tableStart + h * 8;
  const scanlineBytes = w * 4 * 4;
  const blockSize = 8 + scanlineBytes;
  ok("EXR file length matches header + table + scanlines", exr.length === blockStart + h * blockSize, `${exr.length} bytes`);
  const slots = { R: 0, G: 1, B: 2, A: 3 };
  let pixelsOk = true;
  for (let y = 0; y < h; y++) {
    const off = Number(ev.getBigUint64(tableStart + y * 8, true));
    if (off !== blockStart + y * blockSize || ev.getInt32(off, true) !== y || ev.getInt32(off + 4, true) !== scanlineBytes) { pixelsOk = false; break; }
    let at = off + 8;
    for (const nm of ["A", "B", "G", "R"]) {
      for (let x = 0; x < w; x++) {
        const got = ev.getFloat32(at, true);
        const want = rgba[(y * w + x) * 4 + slots[nm]];
        if (got !== want) pixelsOk = false;
        at += 4;
      }
    }
  }
  ok("EXR scanline offsets, headers and every float round-trip", pixelsOk);
  ok("srgbChannelToLinear maps 0, mid and 1", srgbChannelToLinear(0) === 0 && Math.abs(srgbChannelToLinear(0.5) - 0.21404114048223255) < 1e-12 && srgbChannelToLinear(1) === 1);
  let sizeErr = false, zeroErr = false;
  try { encodeExrRgba(2, 2, new Float32Array(3)); } catch { sizeErr = true; }
  try { encodeExrRgba(0, 2, new Float32Array(0)); } catch { zeroErr = true; }
  ok("encodeExrRgba rejects wrong lengths and zero sizes", sizeErr && zeroErr);


  // ------------------------------------------------------ EXR half-float (16-bit)
  ok("toHalf matches IEEE binary16 for 0, 0.25, 1.5 and -2", toHalf(0) === 0x0000 && toHalf(0.25) === 0x3400 && toHalf(1.5) === 0x3e00 && toHalf(-2) === 0xc000,
    [toHalf(0), toHalf(0.25), toHalf(1.5), toHalf(-2)].map((v) => "0x" + v.toString(16)).join(" "));
  const half = encodeExrRgba(w, h, rgba, { bitDepth: 16 });
  const halfPath = path.join(tmp, "test-half.exr");
  fs.writeFileSync(halfPath, half);
  const hv = new DataView(half.buffer, half.byteOffset, half.byteLength);
  ok("half EXR magic and version", hv.getUint32(0, true) === 0x01312f76 && hv.getUint32(4, true) === 2);
  let hcur = 8, hattrs = {};
  const hcstr = () => { let t = ""; while (half[hcur] !== 0) t += String.fromCharCode(half[hcur++]); hcur++; return t; };
  while (true) {
    const nm = hcstr(); if (!nm) break;
    const kind = hcstr(); const size = hv.getUint32(hcur, true); hcur += 4;
    hattrs[nm] = { kind, data: half.subarray(hcur, hcur + size) }; hcur += size;
  }
  const hHeaderEnd = hcur;
  const hch = [];
  {
    const d = hattrs.channels.data; const dv = new DataView(d.buffer, d.byteOffset, d.byteLength); let c = 0;
    while (d[c] !== 0) { let nm = ""; while (d[c] !== 0) nm += String.fromCharCode(d[c++]); c++; hch.push({ name: nm, ptype: dv.getInt32(c, true) }); c += 16; }
  }
  const hScanline = w * 4 * 2;
  const hBlockStart = hHeaderEnd + h * 8;
  ok("half EXR channels are A,B,G,R pixel type 1 (HALF), compression none, file length 2 bytes per sample",
    hch.map((c) => c.name).join(",") === "A,B,G,R" && hch.every((c) => c.ptype === 1) && hattrs.compression.data[0] === 0 && half.length === hBlockStart + h * (8 + hScanline),
    `${half.length} bytes, scanline ${hScanline}, channels ${hch.map((c) => c.name + ":" + c.ptype).join(" ")}`);
  const fromHalf = (bits) => {
    const s = bits >> 15 ? -1 : 1, e = (bits >> 10) & 31, m = bits & 1023;
    if (e === 0) return s * m * 2 ** -24;
    if (e === 31) return m ? NaN : s * Infinity;
    return s * (1 + m / 1024) * 2 ** (e - 15);
  };
  let halfPixelsOk = true;
  for (let y = 0; y < h; y++) {
    const off = Number(hv.getBigUint64(hHeaderEnd + y * 8, true));
    if (off !== hBlockStart + y * (8 + hScanline) || hv.getInt32(off, true) !== y || hv.getInt32(off + 4, true) !== hScanline) { halfPixelsOk = false; break; }
    let at = off + 8;
    for (const nm of ["A", "B", "G", "R"]) {
      for (let x = 0; x < w; x++) {
        const got = fromHalf(hv.getUint16(at, true));
        const want = rgba[(y * w + x) * 4 + slots[nm]];
        if (Math.abs(got - want) > Math.max(Math.abs(want), 1) * 0.001 + 1e-6) halfPixelsOk = false;
        at += 2;
      }
    }
  }
  ok("half EXR scanline offsets, headers and every half value round-trip", halfPixelsOk);

  // ------------------------------------------------------ multi-layer EXR (all AOVs)
  const lw = 5, lh = 2;
  const layerBeauty = new Float32Array(lw * lh * 4), layerEmission = new Float32Array(lw * lh * 4);
  for (let i = 0; i < lw * lh * 4; i++) { layerBeauty[i] = i * 0.25 - 3; layerEmission[i] = i * 1.5 + 0.5; }
  const layersBytes = encodeExrLayers(lw, lh, [{ name: "beauty", rgba: layerBeauty }, { name: "emission", rgba: layerEmission }]);
  const layersPath = path.join(tmp, "test-layers.exr");
  fs.writeFileSync(layersPath, layersBytes);
  const lv = new DataView(layersBytes.buffer, layersBytes.byteOffset, layersBytes.byteLength);
  ok("layers EXR magic and version", lv.getUint32(0, true) === 0x01312f76 && lv.getUint32(4, true) === 2);
  let lcur = 8, lattrs = {};
  const lcstr = () => { let t = ""; while (layersBytes[lcur] !== 0) t += String.fromCharCode(layersBytes[lcur++]); lcur++; return t; };
  while (true) {
    const nm = lcstr(); if (!nm) break;
    const kind = lcstr(); const size = lv.getUint32(lcur, true); lcur += 4;
    lattrs[nm] = { kind, data: layersBytes.subarray(lcur, lcur + size) }; lcur += size;
  }
  const lHeaderEnd = lcur;
  const lch = [];
  {
    const d = lattrs.channels.data; const dv = new DataView(d.buffer, d.byteOffset, d.byteLength); let c = 0;
    while (d[c] !== 0) { let nm = ""; while (d[c] !== 0) nm += String.fromCharCode(d[c++]); c++; lch.push({ name: nm, ptype: dv.getInt32(c, true) }); c += 16; }
  }
  const wantChannels = ["beauty.A", "beauty.B", "beauty.G", "beauty.R", "emission.A", "emission.B", "emission.G", "emission.R"];
  const lScanline = lw * lch.length * 4;
  const lBlockStart = lHeaderEnd + lh * 8;
  ok("layers EXR has <layer>.A/B/G/R FLOAT channels sorted by name and no compression",
    lch.map((c) => c.name).join(",") === wantChannels.join(",") && lch.every((c) => c.ptype === 2) && lattrs.compression.data[0] === 0 && layersBytes.length === lBlockStart + lh * (8 + lScanline),
    `${layersBytes.length} bytes, ${lch.length} channels: ${lch.map((c) => c.name).join(" ")}`);
  const layerSlots = { A: 3, B: 2, G: 1, R: 0 };
  const layerRgba = { beauty: layerBeauty, emission: layerEmission };
  let layersPixelsOk = true;
  for (let y = 0; y < lh; y++) {
    const off = Number(lv.getBigUint64(lHeaderEnd + y * 8, true));
    if (off !== lBlockStart + y * (8 + lScanline) || lv.getInt32(off, true) !== y || lv.getInt32(off + 4, true) !== lScanline) { layersPixelsOk = false; break; }
    let at = off + 8;
    for (const ch of lch) {
      const [layerName, suffix] = ch.name.split(".");
      for (let x = 0; x < lw; x++) {
        const got = lv.getFloat32(at, true);
        const want = layerRgba[layerName][(y * lw + x) * 4 + layerSlots[suffix]];
        if (got !== want) layersPixelsOk = false;
        at += 4;
      }
    }
  }
  ok("layers EXR scanline offsets, headers and every layer float round-trip", layersPixelsOk);
  const pressureLayer = new Float32Array(lw * lh * 4).fill(0.25);
  const sixLayer = new Float32Array(lw * lh * 4).fill(0.75);
  const pairBytes = encodeExrLayers(lw, lh, [{ name: "pressure", rgba: pressureLayer }, { name: "six-point", rgba: sixLayer }]);
  const pairText = Buffer.from(pairBytes).toString("latin1");
  const pairChannels = ["pressure.A", "pressure.B", "pressure.G", "pressure.R", "six-point.A", "six-point.B", "six-point.G", "six-point.R"];
  ok("layers EXR carries the pressure and six-point AOV layers", pairChannels.every((name) => pairText.includes(name + "\u0000")),
    `${pairBytes.length} bytes, ${pairChannels.join(" ")}`);
  let dupLayer = false, badLayer = false, emptyLayer = false;
  try { encodeExrLayers(1, 1, [{ name: "a", rgba: new Float32Array(4) }, { name: "a", rgba: new Float32Array(4) }]); } catch { dupLayer = true; }
  try { encodeExrLayers(1, 1, [{ name: "a", rgba: new Float32Array(3) }]); } catch { badLayer = true; }
  try { encodeExrLayers(1, 1, []); } catch { emptyLayer = true; }
  ok("encodeExrLayers rejects duplicate names, wrong sizes and no layers", dupLayer && badLayer && emptyLayer);

  // ------------------------------------------------------ animated GIF
  const gw = 8, gh = 5;
  const g0 = new Uint8Array(gw * gh * 4), g1 = new Uint8Array(gw * gh * 4);
  for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) {
    const o = (y * gw + x) * 4;
    g0[o] = x * 32; g0[o + 1] = y * 48; g0[o + 2] = 255 - x * 20; g0[o + 3] = 255;
    g1[o] = 255 - x * 24; g1[o + 1] = 20 + y * 30; g1[o + 2] = x * 12; g1[o + 3] = 255;
  }
  const gif = encodeGif(gw, gh, [g0, g1], 12);
  const gifPath = path.join(tmp, "test.gif");
  fs.writeFileSync(gifPath, gif);
  const gv = new DataView(gif.buffer, gif.byteOffset, gif.byteLength);
  const gstr = (a, b) => String.fromCharCode(...gif.subarray(a, b));
  ok("GIF header is GIF89a with 8x5 logical screen and a 256-colour global table",
    gstr(0, 6) === "GIF89a" && gv.getUint16(6, true) === gw && gv.getUint16(8, true) === gh && gif[10] === 0xf7 && gif.length > 13 + 768,
    `${gif.length} bytes, screen ${gv.getUint16(6, true)}x${gv.getUint16(8, true)}, packed 0x${gif[10].toString(16)}`);
  // Parse extensions and image blocks, decode each LZW frame back to indices.
  let gp = 13 + 768;
  let netscape = false, gifFrames = [], delays = [];
  const readSubBlocks = () => {
    let total = 0; const chunks = [];
    while (gif[gp] !== 0) { const n = gif[gp++]; chunks.push(gif.subarray(gp, gp + n)); total += n; gp += n; }
    gp++;
    const out = new Uint8Array(total); let at = 0;
    for (const c of chunks) { out.set(c, at); at += c.length; }
    return out;
  };
  while (gp < gif.length && gif[gp] !== 0x3b) {
    if (gif[gp] === 0x21) {
      const label = gif[gp + 1]; gp += 2;
      if (label === 0xf9) { const n = gif[gp]; delays.push(gv.getUint16(gp + 2, true)); gp += 1 + n; if (gif[gp] === 0) gp++; }
      else if (label === 0xff) {
        const n = gif[gp]; const app = gstr(gp + 1, gp + 1 + n); gp += 1 + n;
        if (app === "NETSCAPE2.0") netscape = true;
        readSubBlocks();
      } else { readSubBlocks(); }
    } else if (gif[gp] === 0x2c) {
      gp += 1;
      const left = gv.getUint16(gp, true), top = gv.getUint16(gp + 2, true), fw = gv.getUint16(gp + 4, true), fh = gv.getUint16(gp + 6, true);
      const packed = gif[gp + 8]; gp += 9;
      const minCode = gif[gp++];
      const data = readSubBlocks();
      // LZW decode
      const clear = 1 << minCode, eoi = clear + 1;
      let codeSize = minCode + 1, next = eoi + 1;
      let dict = []; for (let i = 0; i < clear; i++) dict[i] = [i]; dict[clear] = []; dict[eoi] = [];
      let bit = 0, prev = null; const out = [];
      const readCode = () => {
        let code = 0; for (let b = 0; b < codeSize; b++) { const bytePos = bit >> 3; if (bytePos >= data.length) return eoi; code |= ((data[bytePos] >>> (bit & 7)) & 1) << b; bit++; }
        return code;
      };
      while (true) {
        const code = readCode();
        if (code === eoi) break;
        if (code === clear) {
          dict = []; for (let i = 0; i < clear; i++) dict[i] = [i]; dict[clear] = []; dict[eoi] = [];
          next = eoi + 1; codeSize = minCode + 1; prev = null; continue;
        }
        let entry;
        if (code < dict.length && dict[code]) entry = dict[code];
        else if (prev) entry = prev.concat(prev[0]);
        else break;
        out.push(...entry);
        if (prev && next < 4096) {
          dict[next++] = prev.concat(entry[0]);
          if (next === (1 << codeSize) && codeSize < 12) codeSize++;
        }
        prev = entry;
      }
      gifFrames.push({ left, top, fw, fh, packed, minCode, indices: Uint8Array.from(out) });
    } else { break; }
  }
  ok("GIF has infinite loop extension, two full frames, 12 fps delay and trailer",
    netscape && gif[gif.length - 1] === 0x3b && gifFrames.length === 2 && delays.join(",") === "8,8"
      && gifFrames.every((f) => f.left === 0 && f.top === 0 && f.fw === gw && f.fh === gh && f.minCode === 8 && f.indices.length === gw * gh),
    `frames ${gifFrames.length}, delays ${delays.join(",")}, decoded lengths ${gifFrames.map((f) => f.indices.length).join(",")}`);
  let gifColorsOk = gifFrames.length === 2;
  const palette = gif.subarray(13, 13 + 768);
  for (let i = 0; i < 2 && gifColorsOk; i++) {
    const src = i === 0 ? g0 : g1;
    for (let p = 0; p < gw * gh; p++) {
      const idx = gifFrames[i].indices[p];
      const dr = palette[idx * 3] - src[p * 4], dg = palette[idx * 3 + 1] - src[p * 4 + 1], db = palette[idx * 3 + 2] - src[p * 4 + 2];
      if (dr * dr + dg * dg + db * db > 3 * 40 * 40) { gifColorsOk = false; break; }
    }
  }
  ok("GIF LZW frames decode to palette indices near the source colours (no dithering)", gifColorsOk,
    `palette ${palette.length} bytes, frame 0 index 0 -> rgb(${palette[0]},${palette[1]},${palette[2]})`);
  let badGif = false, noFrames = false;
  try { encodeGif(2, 2, []); } catch { noFrames = true; }
  try { encodeGif(2, 2, [new Uint8Array(3)]); } catch { badGif = true; }
  ok("encodeGif rejects empty and wrong-size frames", noFrames && badGif);
  // Realistic dialog default: 640 x 360 must not hit an argument-count limit.
  const bigW = 640, bigH = 360, bigFrame = new Uint8Array(bigW * bigH * 4);
  // A deterministic seeded noise image: its LZW stream is far too large for
  // an argument spread (the old code threw RangeError here).
  let seed = 0x12345678;
  for (let y = 0; y < bigH; y++) for (let x = 0; x < bigW; x++) {
    seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0;
    const o = (y * bigW + x) * 4;
    bigFrame[o] = seed & 0xff; bigFrame[o + 1] = (seed >>> 8) & 0xff; bigFrame[o + 2] = (seed >>> 16) & 0xff; bigFrame[o + 3] = 255;
  }
  let bigGif = null, bigErr = "";
  const bigStart = Date.now();
  try { bigGif = encodeGif(bigW, bigH, [bigFrame], 12); } catch (err) { bigErr = String(err && err.message || err); }
  const bigMs = Date.now() - bigStart;
  const bigView = bigGif ? new DataView(bigGif.buffer, bigGif.byteOffset, bigGif.byteLength) : null;
  ok("encodeGif encodes the 640 x 360 dialog default noise frame with a valid header and trailer",
    Boolean(bigGif) && bigGif.length > 100000 && bigView.getUint16(6, true) === bigW && bigView.getUint16(8, true) === bigH && bigGif[0] === 0x47 && bigGif[bigGif.length - 1] === 0x3b,
    bigGif ? `${bigGif.length} bytes in ${bigMs} ms` : bigErr);

  // -------------------------------------------- particle range + manifest/resume
  {
    const node = { active: false, filename: "assets/exports/spark", format: "csv", spawn_range: [2, 4], frame_step: 2, frame_range: [4, 9], one_file_per_frame: false, spawn_per_frame: true, stream_type: "points" };
    const controls = particleControlsFromNode(node);
    const defs = particleControlsFromNode(null);
    const patch = particleNodePatchFromControls({ filename: "plume", format: "json", stream: "full", oneFilePerFrame: true, spawnPerFrame: false, start: 1, end: 5, step: 1, spawnStart: 0, spawnEnd: 3 }, { ...node, filename: "assets/exports/spark" });
    const parts = splitParticleFilename(node.filename);
    ok("Export: Particles node initializes the web dialog controls and writes back every field",
      controls.filename === "spark" && controls.directory === "assets/exports" && controls.format === "csv" && controls.stream === "points" && controls.oneFilePerFrame === false && controls.spawnPerFrame === true && controls.start === 4 && controls.end === 9 && controls.step === 2 && controls.spawnStart === 2 && controls.spawnEnd === 4
        && defs.filename === "particles" && defs.start === 0 && defs.end === 10 && defs.spawnStart === 0 && defs.spawnEnd === 60
        && patch.filename === "assets/exports/plume" && patch.active === false && patch.format === "json" && patch.stream_type === "full" && patch.one_file_per_frame === true && patch.spawn_per_frame === false && patch.frame_range.join(",") === "1,5" && patch.frame_step === 1 && patch.spawn_range.join(",") === "0,3"
        && parts.directory === "assets/exports" && parts.base === "spark" && sanitizeParticleName("a b/c") === "a-b-c"
        && Object.keys(PARTICLE_EXPORT_DEFAULTS).length === 9,
      `controls ${JSON.stringify(controls)} patch ${JSON.stringify(patch)}`);
  }
  await loadParticleEngine();
  {
    const baseSpec = {
      name: "spark", format: "json", stream: "full", start: 2, end: 6, step: 2,
      one_file_per_frame: true, spawn_per_frame: true, source_identity: "fixture-identity",
    };
    ok("particle frame list, naming and manifest path match the desktop pattern",
      JSON.stringify(particleFrameList(2, 6, 2)) === "[2,4,6]"
        && JSON.stringify(particleFrameList(6, 2, 2)) === "[2,4,6]"
        && particleFileName("spark", 4, "json", true) === "spark.4.json"
        && particleFileName("spark", 0, "csv", false) === "spark.csv"
        && particleManifestPath("spark") === "spark.manifest.json",
      particleFrameList(2, 6, 2).join(","));
    const folder = path.join(tmp, "particle-range");
    fs.mkdirSync(folder, { recursive: true });
    const expected = particleExpectedFiles(baseSpec);
    const entries = [];
    for (const want of expected) {
      const text = particleFrameText(want.frame, baseSpec);
      const bytes = new TextEncoder().encode(text);
      fs.writeFileSync(path.join(folder, want.path), bytes);
      entries.push({ path: want.path, frame: want.frame, bytes: bytes.length, checksum: fnv1a64Hex(bytes) });
    }
    const manifestText = buildParticleManifest({ ...baseSpec, cancelled: false, resumed: 0, files: entries });
    const manifestPath = path.join(folder, particleManifestPath(baseSpec.name));
    fs.writeFileSync(manifestPath, manifestText);
    const manifest = JSON.parse(manifestText);
    const names = fs.readdirSync(folder).sort();
    const rowsOk = entries.every((entry) => {
      const rows = JSON.parse(fs.readFileSync(path.join(folder, entry.path), "utf8"));
      return Array.isArray(rows) && rows.length > 0 && rows.every((row) => row.frame === entry.frame && Array.isArray(row.position) && Array.isArray(row.velocity));
    });
    const keys = Object.keys(manifest).join(",");
    const order = ["format_version", "kind", "name", "format", "stream", "start", "end", "step", "one_file_per_frame", "spawn_per_frame", "source_identity", "frames", "file_count", "cancelled", "resumed", "files"];
    const orderOk = order.every((key, i) => manifestText.indexOf(`"${key}"`) >= 0 && (i === 0 || manifestText.indexOf(`"${key}"`) > manifestText.indexOf(`"${order[i - 1]}"`)));
    const checksumsOk = manifest.files.every((entry) => {
      const bytes = fs.readFileSync(path.join(folder, entry.path));
      return entry.bytes === bytes.length && entry.checksum === fnv1a64Hex(bytes);
    });
    ok("particle range export writes real frame files and the shared Rust manifest",
      names.join(",") === "spark.2.json,spark.4.json,spark.6.json,spark.manifest.json"
        && manifest.format_version === 1 && manifest.kind === "particles" && manifest.name === "spark"
        && manifest.frames.join(",") === "2,4,6" && manifest.file_count === 3 && manifest.resumed === 0
        && manifest.start === 2 && manifest.end === 6 && manifest.step === 2
        && manifest.one_file_per_frame === true && manifest.spawn_per_frame === true
        && manifest.source_identity === "fixture-identity" && checksumsOk && rowsOk && orderOk,
      `${names.join(", ")}; keys ${keys}; bytes ${entries.map((e) => e.bytes).join("+")}; checksum ${entries[0].checksum}`);
    // Resume: keep frame 2, rewrite corrupt frame 6 and deleted frame 4.
    fs.rmSync(path.join(folder, "spark.4.json"));
    fs.writeFileSync(path.join(folder, "spark.6.json"), "corrupt");
    const disk = new Map();
    for (const want of expected) {
      const file = path.join(folder, want.path);
      if (fs.existsSync(file)) disk.set(want.path, new Uint8Array(fs.readFileSync(file)));
    }
    const plan = particleResumePlan(manifest, baseSpec, disk);
    const resumedEntries = [];
    let resumed = 0;
    for (const want of expected) {
      const kept = plan.reusable.get(want.path);
      if (kept) { resumedEntries.push(kept); resumed++; continue; }
      const bytes = new TextEncoder().encode(particleFrameText(want.frame, baseSpec));
      fs.writeFileSync(path.join(folder, want.path), bytes);
      resumedEntries.push({ path: want.path, frame: want.frame, bytes: bytes.length, checksum: fnv1a64Hex(bytes) });
    }
    const resumedManifest = JSON.parse(buildParticleManifest({ ...baseSpec, cancelled: false, resumed, files: resumedEntries }));
    fs.writeFileSync(manifestPath, JSON.stringify(resumedManifest, null, 2));
    const rewrittenOk = resumedEntries.every((entry) => {
      const bytes = fs.readFileSync(path.join(folder, entry.path));
      return bytes.length === entry.bytes && fnv1a64Hex(bytes) === entry.checksum;
    });
    ok("particle resume keeps the matching file, rewrites missing and corrupt files, and records resumed",
      plan.compatible === true && plan.reusable.size === 1 && plan.reusable.has("spark.2.json")
        && resumed === 1 && resumedManifest.resumed === 1 && resumedManifest.file_count === 3 && rewrittenOk,
      `reusable ${[...plan.reusable.keys()].join(",")}, resumed ${resumedManifest.resumed}`);
    // Changed settings make the manifest stale.
    const changed = { ...baseSpec, step: 1 };
    ok("a changed particle setting refuses the old manifest",
      particleManifestCompatible(manifest, changed) === false && particleResumePlan(manifest, changed, disk).reusable.size === 0);

    // ZIP resume: manifest entry first, delete one frame from a real ZIP file,
    // rerun and keep the two remaining frames without calling the sampler.
    const zipFirstPath = path.join(tmp, "particle-range-first.zip");
    const zipResumedPath = path.join(tmp, "particle-range-resumed.zip");
    const zipEncode = (spec) => (want) => particleFrameText(want.frame, spec);
    const zipManifest = (spec) => (entries, resumed) => buildParticleManifest({ ...spec, cancelled: false, resumed, files: entries });
    const zipFirst = buildParticleRangeZip(baseSpec, { encodeFrame: zipEncode(baseSpec), buildManifest: zipManifest(baseSpec) });
    fs.writeFileSync(zipFirstPath, zipFirst.zip);
    const firstZipEntries = readZip(fs.readFileSync(zipFirstPath));
    const firstZipNames = [...firstZipEntries.keys()];
    const firstZipRows = JSON.parse(new TextDecoder().decode(firstZipEntries.get("spark.4.json")));
    // Delete spark.4.json from the real ZIP file and write the damaged archive back.
    firstZipEntries.delete("spark.4.json");
    const damagedZip = makeZip([...firstZipEntries.entries()].map(([name, data]) => ({ name, data })));
    fs.writeFileSync(zipFirstPath, damagedZip);
    const damagedNames = [...readZip(fs.readFileSync(zipFirstPath)).keys()];
    const zipEncoded = [];
    const zipResumed = buildParticleRangeZip(baseSpec, {
      previousZip: new Uint8Array(fs.readFileSync(zipFirstPath)),
      encodeFrame: (want) => { zipEncoded.push(want.frame); return zipEncode(baseSpec)(want); },
      buildManifest: zipManifest(baseSpec),
    });
    fs.writeFileSync(zipResumedPath, zipResumed.zip);
    const resumedZipEntries = readZip(fs.readFileSync(zipResumedPath));
    const resumedZipNames = [...resumedZipEntries.keys()];
    const originalFrame = readZip(zipFirst.zip).get("spark.4.json");
    const originalFrameFromFirst = zipFirst.entries.find((entry) => entry.path === "spark.4.json");
    const zipChecksumsOk = zipResumed.manifest.files.every((entry) => {
      const bytes = resumedZipEntries.get(entry.path);
      return Boolean(bytes) && bytes.length === entry.bytes && fnv1a64Hex(bytes) === entry.checksum;
    });
    const zipRowsOk = JSON.parse(new TextDecoder().decode(resumedZipEntries.get("spark.4.json"))).length > 0;
    let zipUnzipOk = false, zipUnzipOut = "";
    try { zipUnzipOut = execFileSync("unzip", ["-t", zipResumedPath], { encoding: "utf8" }); zipUnzipOk = true; }
    catch (err) { zipUnzipOut = String(err.stdout || err.message); }
    ok("particle ZIP resume writes the manifest first, deletes one frame in a real file and reuses the other two without sampling them",
      firstZipNames.join(",") === "spark.manifest.json,spark.2.json,spark.4.json,spark.6.json"
        && firstZipRows.length > 0 && zipFirst.encoded.length === 3 && zipFirst.resumed === 0
        && damagedNames.join(",") === "spark.manifest.json,spark.2.json,spark.6.json"
        && zipResumed.manifest.resumed === 2 && zipResumed.manifest.file_count === 3
        && zipResumed.reused.join(",") === "spark.2.json,spark.6.json"
        && zipEncoded.join(",") === "4" && zipResumed.encoded.join(",") === "spark.4.json"
        && resumedZipNames.join(",") === "spark.manifest.json,spark.2.json,spark.4.json,spark.6.json"
        && zipChecksumsOk && zipRowsOk && zipUnzipOk
        && resumedZipEntries.get("spark.2.json").length === zipFirst.entries.find((e) => e.path === "spark.2.json").bytes
        && resumedZipEntries.get("spark.6.json").length === zipFirst.entries.find((e) => e.path === "spark.6.json").bytes
        && originalFrame.length === originalFrameFromFirst.bytes && fnv1a64Hex(originalFrame) === originalFrameFromFirst.checksum,
      `first ${zipFirst.zip.length} bytes, damaged ${damagedZip.length} bytes, resumed ${zipResumed.zip.length} bytes; reused ${zipResumed.reused.join("+")}; encoded frames ${zipEncoded.join(",")}; manifest.resumed ${zipResumed.manifest.resumed}; frame 4 ${originalFrame.length} bytes checksum ${originalFrameFromFirst.checksum}; unzip: ${zipUnzipOut.trim().split(/\r?\n/).pop()}`);
    // Corrupt frame 6 in the damaged ZIP: both missing 4 and corrupt 6 are rewritten.
    const corruptMap = readZip(fs.readFileSync(zipFirstPath));
    const frame6 = corruptMap.get("spark.6.json").slice();
    frame6[0] = frame6[0] === 0x5b ? 0x20 : 0x5b;
    corruptMap.set("spark.6.json", frame6);
    const corruptZip = makeZip([...corruptMap.entries()].map(([name, data]) => ({ name, data })));
    const corruptEncoded = [];
    const corruptResumed = buildParticleRangeZip(baseSpec, {
      previousZip: corruptZip,
      encodeFrame: (want) => { corruptEncoded.push(want.frame); return zipEncode(baseSpec)(want); },
      buildManifest: zipManifest(baseSpec),
    });
    ok("particle ZIP resume rewrites a corrupt frame and keeps the good one",
      corruptResumed.reused.join(",") === "spark.2.json" && corruptEncoded.join(",") === "4,6"
        && corruptResumed.manifest.resumed === 1 && corruptResumed.encoded.join(",") === "spark.4.json,spark.6.json",
      `reused ${corruptResumed.reused.join(",")}; encoded ${corruptEncoded.join(",")}`);
    const changedZip = buildParticleRangeZip(changed, {
      previousZip: zipFirst.zip,
      encodeFrame: zipEncode(changed), buildManifest: zipManifest(changed),
    });
    ok("a changed particle setting refuses the ZIP manifest and rewrites every frame",
      changedZip.resumed === 0 && changedZip.reused.length === 0 && changedZip.encoded.length === 5
        && changedZip.manifest.resumed === 0 && changedZip.manifest.files.every((entry) => Number.isInteger(entry.frame)),
      `changed step 1 -> frames ${changedZip.manifest.frames.join(",")}, encoded ${changedZip.encoded.length}`);
    const planOnly = particleZipResumePlan(zipFirst.zip, baseSpec);
    ok("particleZipResumePlan reports reusable frames from a ZIP",
      planOnly.compatible === true && planOnly.reusable.size === 3 && planOnly.reusable.has("spark.2.json"));
    const unsupportedZip = makeZip([{ name: "only.txt", data: "x" }]);
    const uv = new DataView(unsupportedZip.buffer, unsupportedZip.byteOffset, unsupportedZip.byteLength);
    let centralAt = -1;
    for (let i = 0; i + 4 <= unsupportedZip.length; i++) if (uv.getUint32(i, true) === 0x02014b50) { centralAt = i; break; }
    uv.setUint16(centralAt + 10, 8, true);
    let compressedRejected = false;
    try { readZip(unsupportedZip); } catch (err) { compressedRejected = /compression method 8/.test(String(err && err.message || err)); }
    ok("readZip rejects compressed entries instead of resuming them", compressedRejected);
    // Combined single-file CSV mode.
    const combinedSpec = { ...baseSpec, name: "joined", format: "csv", stream: "points", start: 2, end: 4, step: 1, one_file_per_frame: false, spawn_per_frame: false };
    const combinedFolder = path.join(tmp, "particle-combined");
    fs.mkdirSync(combinedFolder, { recursive: true });
    const parts = particleFrameList(2, 4, 1).map((frame) => particleFrameText(frame, combinedSpec));
    const combinedBytes = new TextEncoder().encode(combineParticleFrames(parts, "csv"));
    fs.writeFileSync(path.join(combinedFolder, "joined.csv"), combinedBytes);
    const combinedEntry = { path: "joined.csv", frame: null, bytes: combinedBytes.length, checksum: fnv1a64Hex(combinedBytes) };
    const combinedText = buildParticleManifest({ ...combinedSpec, cancelled: false, resumed: 0, files: [combinedEntry] });
    const combinedManifest = JSON.parse(combinedText);
    const lines = Buffer.from(combinedBytes).toString("utf8").trim().split(/\r?\n/);
    const headerCount = lines.filter((line) => line === "frame,index,spawn_frame,x,y,z,size,life").length;
    ok("particle combined single-file CSV export writes one file with frame null and a valid manifest",
      lines.length > 1 && headerCount === 1 && lines.slice(1).every((line) => line.split(",").length === 8)
        && combinedManifest.files.length === 1 && combinedManifest.files[0].path === "joined.csv"
        && combinedManifest.files[0].frame === null && combinedManifest.frames.join(",") === "2,3,4"
        && combinedManifest.file_count === 1 && combinedManifest.format === "csv",
      `joined.csv ${combinedBytes.length} bytes, ${lines.length - 1} rows, header rows ${headerCount}`);
    // Single-file resume keeps the file when its checksum still matches.
    const keep = particleResumePlan(combinedManifest, combinedSpec, { "joined.csv": combinedBytes });
    ok("particle combined single-file resume keeps the matching file",
      keep.compatible && keep.reusable.size === 1 && keep.reusable.has("joined.csv"));
  }

  // -------------------------------------------- GIF / layer EXR folder manifests
  {
    const gifSpec = { kind: "gif", format: "gif", name: "clip", joined: true, file: rangeFrameFileName("clip", 0, "gif").replace("_0000.gif", ".gif"), start: 0, end: 1, step: 1, width: 8, height: 8, fps: 12, source_identity: "scene-a" };
    const frameA = new Uint8Array(8 * 8 * 4).fill(40);
    const gifBytes = encodeGif(8, 8, [frameA, frameA], 12);
    const gifEntry = { path: gifSpec.file, frame: null, bytes: gifBytes.length, checksum: fnv1a64Hex(gifBytes), frames: 2, fps: 12 };
    const gifManifest = rangeManifest(gifSpec, [gifEntry], 0);
    const gifFolder = path.join(tmp, "gif-folder");
    fs.mkdirSync(gifFolder, { recursive: true });
    fs.writeFileSync(path.join(gifFolder, rangeManifestPath(gifSpec.name)), JSON.stringify(gifManifest));
    fs.writeFileSync(path.join(gifFolder, gifSpec.file), gifBytes);
    const gifDisk = new Map([[gifSpec.file, fs.readFileSync(path.join(gifFolder, gifSpec.file))]]);
    const gifKeep = rangeResumePlan(gifManifest, gifSpec, gifDisk);
    ok("GIF folder manifest resumes the matching joined GIF", gifKeep.compatible && gifKeep.reusable.size === 1 && gifKeep.reusable.has(gifSpec.file), `${gifSpec.file} ${gifBytes.length} bytes checksum ${gifEntry.checksum}`);
    const badGif = gifBytes.slice(); badGif[10] ^= 0xff;
    const gifBadPlan = rangeResumePlan(gifManifest, gifSpec, new Map([[gifSpec.file, badGif]]));
    const gifChanged = rangeResumePlan(gifManifest, { ...gifSpec, fps: 24 }, gifDisk);
    ok("GIF folder resume rewrites a corrupt GIF or changed fps", gifBadPlan.compatible && gifBadPlan.reusable.size === 0 && !gifChanged.compatible && gifChanged.reusable.size === 0, `bad ${gifBadPlan.reusable.size}, changed fps compatible ${gifChanged.compatible}`);

    const exrSpec = { kind: "exr-layers", format: "exr", name: "shot-layers", joined: false, file: "", start: 2, end: 4, step: 1, width: 8, height: 8, fps: 0, source_identity: "scene-a" };
    const exrExpected = rangeExpectedFiles(exrSpec);
    const exrBytes = exrExpected.map((want, i) => encodeExrLayers(8, 8, [{ name: "beauty", rgba: new Float32Array(8 * 8 * 4).fill(0.1 * (i + 1)) }, { name: "depth", rgba: new Float32Array(8 * 8 * 4).fill(0.2) }]));
    const exrEntries = exrExpected.map((want, i) => ({ path: want.path, frame: want.frame, bytes: exrBytes[i].length, checksum: fnv1a64Hex(exrBytes[i]), layers: 2 }));
    const exrManifest = rangeManifest(exrSpec, exrEntries, 0);
    const exrMap = new Map(exrExpected.map((want, i) => [want.path, exrBytes[i]]));
    const exrKeep = rangeResumePlan(exrManifest, exrSpec, exrMap);
    const missingMiddle = new Map(exrMap); missingMiddle.delete(exrExpected[1].path);
    const exrPartial = rangeResumePlan(exrManifest, exrSpec, missingMiddle);
    ok("Layer EXR folder manifest resumes matching frames and rewrites a missing frame",
      exrExpected.map((want) => want.path).join(",") === "shot-layers_0002.exr,shot-layers_0003.exr,shot-layers_0004.exr"
        && exrKeep.compatible && exrKeep.reusable.size === 3 && exrPartial.reusable.size === 2 && !exrPartial.reusable.has("shot-layers_0003.exr")
        && exrManifest.files.length === 3 && exrManifest.kind === "exr-layers" && exrManifest.resumed === 0,
      `files ${exrEntries.map((e) => `${e.path}:${e.bytes}`).join(", ")}; keep ${exrKeep.reusable.size}, missing middle keep ${exrPartial.reusable.size}`);
  }

  // --------------------------------------------------------------------- VDB
  const vdb = fs.readFileSync(path.join(repo, "examples", "plume.vdb"));
  const vh = validateVdbHeader(vdb);
  ok("validateVdbHeader accepts examples/plume.vdb", vh.ok && vh.version === 224 && vh.gridCount === 2 && vh.magicOk && vh.versionOk, vh.note);
  const vv = validateVdbHeader(fs.readFileSync(path.join(repo, "examples", "velocity.vdb")));
  ok("validateVdbHeader reads a 3-grid velocity VDB", vv.ok && vv.version === 224 && vv.gridCount === 3, vv.note);
  const bad = validateVdbHeader(new Uint8Array([1, 2, 3]));
  const garbage = validateVdbHeader(new TextEncoder().encode("this is not an OpenVDB file, just some words padding to be long enough for the header check"));
  ok("validateVdbHeader rejects short and wrong data without throwing", !bad.ok && !garbage.ok && garbage.magicOk === false, `${bad.note}; ${garbage.note}`);
  const vdb225 = new Uint8Array(vdb); new DataView(vdb225.buffer).setUint32(8, 225, true);
  const vdb219 = new Uint8Array(vdb); new DataView(vdb219.buffer).setUint32(8, 219, true);
  const imp225 = validateVdbHeader(vdb225, { forImport: true });
  const imp219 = validateVdbHeader(vdb219, { forImport: true });
  const exp225 = validateVdbHeader(vdb225);
  ok("validateVdbHeader import accepts 220..225 and export stays 224", imp225.ok && imp225.version === 225 && !imp219.ok && !exp225.ok && /unsupported file version 219/.test(imp219.note), `${imp225.version}; ${imp219.note}; ${exp225.note}`);

  // ------------------------------------------------------------ VDB import transform
  // Use the real wasm engine (loaded above) with non-zero fields so the stats
  // prove the decoded values reach the live volume.
  particleEngine.call(particleEngine.ex.oe_load_project(particleEngine.put(fs.readFileSync(path.join(repo, "assets", "samples", "candle-flame.ember"), "utf8")), 16), "load volume project");
  particleEngine.call(particleEngine.ex.oe_step(12), "step before vdb import");
  const vdbPlain = vdbExportTransform(1, "y");
  const plainImport = vdbImportTransform(vdbPlain, 1, "y");
  const plainGrid = plainImport.grid?.size || [];
  ok("web VDB import decodes real wasm-exported bytes and fills the live grid",
    plainImport.unit_scale === 1 && plainImport.up_axis === "y" && plainGrid.length === 3 && plainGrid.every((n) => n === 16) && plainImport.grids.includes("density") && plainImport.grids.includes("temperature") && plainImport.density.sum > 0 && plainImport.temperature.sum > 0,
    `grid ${plainGrid.join("x")}, grids ${plainImport.grids.join(",")}, density sum ${Number(plainImport.density.sum).toFixed(2)}, max ${Number(plainImport.density.max).toFixed(3)}`);
  const vdbCmZ = vdbExportTransform(0.01, "z");
  const cmImport = vdbImportTransform(vdbCmZ, 0.01, "z");
  const expectedCell = 2.16 / 16;
  const scaledCell = Number(cmImport.source?.cell_size || 0);
  ok("web VDB import honours a centimetre Z-up transform and keeps every scalar value",
    Math.abs(cmImport.unit_scale - 0.01) < 1e-6 && cmImport.up_axis === "z" && Math.abs(scaledCell - expectedCell) < 1e-4 && cmImport.grid.size.every((n) => n === 16) && Math.abs(cmImport.density.sum - plainImport.density.sum) < 0.01 && Math.abs(cmImport.temperature.sum - plainImport.temperature.sum) < 0.01,
    `unit scale ${Number(cmImport.unit_scale).toFixed(6)}, ${cmImport.up_axis} up, source cell ${scaledCell.toFixed(5)} m (want ${expectedCell.toFixed(5)}), density sum ${Number(cmImport.density.sum).toFixed(2)} vs ${Number(plainImport.density.sum).toFixed(2)}`);
  const rejections = [];
  for (const badScale of [0, -0.01, NaN, Infinity, 3.0e39]) {
    try {
      vdbImportTransform(vdbPlain, badScale, "y");
      rejections.push(`${badScale}:accepted`);
    } catch (error) {
      const text = String(error.message || error);
      rejections.push(/finite|positive|unit scale|scene cell size/i.test(text) ? "ok" : `wrong:${text}`);
    }
  }
  ok("web VDB import rejects zero, negative, non-finite and overflowing unit scales",
    rejections.length === 5 && rejections.every((r) => r === "ok"), rejections.join(" "));
  // Hostile 512^3 header fixture: a small real VDB whose metadata claims
  // 512 cells per axis. The budget must refuse it with the measured figures
  // and limit before the dense arrays (1 GiB for this two-grid file) allocate.
  const hostile = forgeHostileVdbBbox(vdbPlain);
  const memBefore = particleEngine.ex.memory.buffer.byteLength;
  let hostileMessage = "";
  try {
    vdbImportTransform(hostile.bytes, 1, "y");
  } catch (error) {
    hostileMessage = String(error.message || error);
  }
  const memAfter = particleEngine.ex.memory.buffer.byteLength;
  const hostileOk = hostile.patched === 2
    && /VDB source budget exceeded/.test(hostileMessage)
    && /header declares 2 grid\(s\)/.test(hostileMessage)
    && /512x512x512/.test(hostileMessage)
    && /134217728/.test(hostileMessage)
    && /536870912/.test(hostileMessage)
    && /402653184/.test(hostileMessage)
    && /384 MiB/.test(hostileMessage)
    && memAfter - memBefore < 2 * 1024 * 1024;
  ok("web VDB import refuses a hostile 512^3 header fixture before the dense allocation and states the budget",
    hostileOk,
    `${hostile.bytes.length}-byte fixture, ${hostile.patched} bbox patches, wasm memory ${memBefore} -> ${memAfter} (+${memAfter - memBefore} bytes), message "${hostileMessage.slice(0, 240)}"`);

  console.log(`\n${failed === 0 ? "export formats: all checks passed" : `${failed} check(s) failed`}`);
  console.log(`zip ${zip.length} bytes, exr ${exr.length} bytes, exr-half ${half.length} bytes, exr-layers ${layersBytes.length} bytes, gif ${gif.length} bytes`);
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
process.exit(failed === 0 ? 0 : 1);
