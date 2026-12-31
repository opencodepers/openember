#!/usr/bin/env node
// Checks the streaming Radiance HDR parser (web/src/sky-hdr.js) against the
// whole-buffer parser and the expected top/horizon/bottom bands.

import { parseSkyHdr, parseSkyHdrStream } from "../src/sky-hdr.js";

let failed = 0;
function ok(name, pass, detail = "") {
  console.log(`${pass ? "ok  " : "FAIL"} ${name}${detail ? `  [${detail}]` : ""}`);
  if (!pass) failed++;
}

function header(width, height) {
  return new TextEncoder().encode(`#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y ${height} +X ${width}\n`);
}

function rleScanline(pixel) {
  const [r, g, b, e] = pixel;
  const width = 4;
  const out = [2, 2, 0, width];
  for (const value of [r, g, b, e]) out.push(128 + width, value);
  return out;
}

function flatScanline(pixels) {
  const out = [];
  for (const p of pixels) out.push(...p);
  return out;
}

function bytes(parts) {
  let n = 0;
  for (const p of parts) n += p.length;
  const out = new Uint8Array(n);
  let at = 0;
  for (const p of parts) {
    out.set(p, at);
    at += p.length;
  }
  return out;
}

// 3 RLE rows: top red (1,0,0), middle green (0,1,0), bottom blue (0,0,1).
const rle = bytes([header(4, 3), Uint8Array.from(rleScanline([128, 0, 0, 129])), Uint8Array.from(rleScanline([0, 128, 0, 129])), Uint8Array.from(rleScanline([0, 0, 128, 129]))]);
// 3 flat rows of width 2.
const flat = bytes([
  header(2, 3),
  Uint8Array.from(flatScanline([[128, 0, 0, 129], [128, 0, 0, 129]])),
  Uint8Array.from(flatScanline([[0, 128, 0, 129], [0, 128, 0, 129]])),
  Uint8Array.from(flatScanline([[0, 0, 128, 129], [0, 0, 128, 129]])),
]);

function close(a, b) { return Math.abs(a - b) < 1e-6; }
function bandsEqual(a, b) {
  return a.width === b.width && a.height === b.height && ["top", "horizon", "bottom"].every((k) => a[k].every((v, i) => close(v, b[k][i])));
}

for (const [name, data, expected] of [
  ["RLE", rle, { top: [1, 0, 0], horizon: [0, 1, 0], bottom: [0, 0, 1], width: 4, height: 3 }],
  ["flat", flat, { top: [1, 0, 0], horizon: [0, 1, 0], bottom: [0, 0, 1], width: 2, height: 3 }],
]) {
  const whole = await parseSkyHdr(data, `${name}.hdr`);
  ok(`${name}: bytes parser gives the three bands`, bandsEqual(whole, expected), JSON.stringify(whole));
  for (const chunkSize of [1, 2, 7, 13, 4096]) {
    const pulls = [];
    const stream = new ReadableStream({
      start(controller) {
        for (let at = 0; at < data.length; at += chunkSize) controller.enqueue(data.slice(at, at + chunkSize));
        controller.close();
      },
    });
    const res = await parseSkyHdrStream(stream, `${name}-${chunkSize}.hdr`);
    ok(`${name}: stream chunks of ${chunkSize} byte(s) match the whole parser`, bandsEqual(res.bands, whole), `${res.pulls} pulls, ${res.bytesPulled} bytes`);
    void pulls;
  }
}

// A trailing chunk must never be requested: the parser stops once the last
// scanline is decoded.
const chunks = [header(4, 3), Uint8Array.from(rleScanline([128, 0, 0, 129])), Uint8Array.from(rleScanline([0, 128, 0, 129])), Uint8Array.from(rleScanline([0, 0, 128, 129]))];
let index = 0;
let trailingReads = 0;
const fakeBody = {
  getReader() {
    return {
      async read() {
        if (index < chunks.length) return { done: false, value: chunks[index++] };
        trailingReads += 1;
        return { done: false, value: new Uint8Array(1024 * 1024) };
      },
    };
  },
};
const res = await parseSkyHdrStream(fakeBody, "trailing.hdr");
ok("parser stops at the last scanline and never requests trailing bytes", trailingReads === 0 && res.bytesPulled === rle.length && bandsEqual(res.bands, { top: [1, 0, 0], horizon: [0, 1, 0], bottom: [0, 0, 1], width: 4, height: 3 }), `trailing reads ${trailingReads}, bytes pulled ${res.bytesPulled} of ${rle.length}`);

// Wrong format and truncated data give the documented messages.
let formatMessage = "";
try {
  await parseSkyHdrStream(new ReadableStream({ start(c) { c.enqueue(new TextEncoder().encode("not an hdr file\n")); c.close(); } }), "bad.hdr");
} catch (err) { formatMessage = err.message; }
ok("wrong first line reports the format error", formatMessage.includes("wrong sky HDR format for bad.hdr"), formatMessage);
let truncMessage = "";
try {
  await parseSkyHdr(flat.slice(0, flat.length - 3), "cut.hdr");
} catch (err) { truncMessage = err.message; }
ok("truncated scanline reports the data error", truncMessage.includes("invalid sky HDR cut.hdr"), truncMessage);

if (failed) {
  console.log(`\n${failed} check(s) failed`);
  process.exit(1);
}
console.log("\nall sky HDR streaming checks passed");
