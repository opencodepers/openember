#!/usr/bin/env node
// Self-test for web/src/export-formats.js: ZIP, EXR and the VDB header check.
// Writes only into a temp folder under /tmp and removes it at the end.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { crc32, makeZip, encodeExrRgba, srgbChannelToLinear, validateVdbHeader } from "../src/export-formats.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..");
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "openember-export-check-"));
let failed = 0;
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
    { name: "frames/frame_0001.txt", data: "hello OpenEmber 0.58.0\n" },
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

  // --------------------------------------------------------------------- VDB
  const vdb = fs.readFileSync(path.join(repo, "examples", "plume.vdb"));
  const vh = validateVdbHeader(vdb);
  ok("validateVdbHeader accepts examples/plume.vdb", vh.ok && vh.version === 224 && vh.gridCount === 2 && vh.magicOk && vh.versionOk, vh.note);
  const vv = validateVdbHeader(fs.readFileSync(path.join(repo, "examples", "velocity.vdb")));
  ok("validateVdbHeader reads a 3-grid velocity VDB", vv.ok && vv.version === 224 && vv.gridCount === 3, vv.note);
  const bad = validateVdbHeader(new Uint8Array([1, 2, 3]));
  const garbage = validateVdbHeader(new TextEncoder().encode("this is not an OpenVDB file, just some words padding to be long enough for the header check"));
  ok("validateVdbHeader rejects short and wrong data without throwing", !bad.ok && !garbage.ok && garbage.magicOk === false, `${bad.note}; ${garbage.note}`);

  console.log(`\n${failed === 0 ? "export formats: all checks passed" : `${failed} check(s) failed`}`);
  console.log(`zip ${zip.length} bytes, exr ${exr.length} bytes`);
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
process.exit(failed === 0 ? 0 : 1);
