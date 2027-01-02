// File encoders for OpenEmber Web exports.
//
// Pure ES module, no dependencies and no DOM: the browser uses it for PNG
// sequences in a ZIP and OpenEXR frames, and the Node check script verifies the
// bytes against unzip, Python's zipfile and the EXR layout the repo's Rust
// reader expects (crates/openember-io/src/export/exr/).

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

/** Standard IEEE CRC-32 over a byte array. */
export function crc32(bytes) {
  const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  let c = 0xffffffff;
  for (let i = 0; i < data.length; i++) c = CRC_TABLE[(c ^ data[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

const utf8 = new TextEncoder();

// Fixed DOS timestamp: 2026-12-29 00:00:00. A fixed valid date keeps the bytes
// reproducible for the same input.
const DOS_TIME = 0;
const DOS_DATE = ((2026 - 1980) << 9) | (12 << 5) | 29;

function zipNameBytes(name) {
  if (typeof name !== "string" || !name.length) throw new Error("ZIP entry name must not be empty");
  if (name.startsWith("/") || name.includes("\\") || name.includes("\0")) {
    throw new Error(`ZIP entry name "${name}" must be a relative path with forward slashes`);
  }
  if (name.split("/").some((part) => part === ".." || part === ".")) {
    throw new Error(`ZIP entry name "${name}" must not contain "." or ".." segments`);
  }
  return utf8.encode(name);
}

function fileBytes(data, name) {
  if (data instanceof Uint8Array) return data;
  if (typeof data === "string") return utf8.encode(data);
  if (data instanceof ArrayBuffer) return new Uint8Array(data);
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  throw new Error(`ZIP entry "${name}" needs Uint8Array, ArrayBuffer or string data`);
}

/**
 * Builds a ZIP archive with STORE (method 0) entries. Every name is written
 * with the UTF-8 flag. Returns the complete archive as a Uint8Array.
 */
export function makeZip(files) {
  if (!Array.isArray(files)) throw new Error("makeZip needs an array of { name, data }");
  if (files.length > 0xffff) throw new Error("a ZIP archive holds at most 65535 entries");
  const entries = [];
  const seen = new Set();
  let localSize = 0;
  let centralSize = 0;
  for (const file of files) {
    if (!file || typeof file !== "object") throw new Error("every ZIP entry needs a name and data");
    const nameBytes = zipNameBytes(file.name);
    const key = file.name;
    if (seen.has(key)) throw new Error(`duplicate ZIP entry name "${key}"`);
    seen.add(key);
    const data = fileBytes(file.data, key);
    if (data.length > 0xfffffffe) throw new Error(`ZIP entry "${key}" is too large for a ZIP32 archive`);
    const entry = {
      name: key,
      nameBytes,
      data,
      crc: crc32(data),
      offset: localSize,
    };
    entries.push(entry);
    localSize += 30 + nameBytes.length + data.length;
    centralSize += 46 + nameBytes.length;
  }
  const total = localSize + centralSize + 22;
  if (localSize > 0xfffffffe || total > 0xfffffffe) throw new Error("archive is too large for ZIP32");
  const out = new Uint8Array(total);
  const view = new DataView(out.buffer, out.byteOffset, out.byteLength);
  let at = 0;
  for (const entry of entries) {
    view.setUint32(at, 0x04034b50, true);
    view.setUint16(at + 4, 20, true); // version needed to extract
    view.setUint16(at + 6, 0x0800, true); // UTF-8 names
    view.setUint16(at + 8, 0, true); // STORE
    view.setUint16(at + 10, DOS_TIME, true);
    view.setUint16(at + 12, DOS_DATE, true);
    view.setUint32(at + 14, entry.crc, true);
    view.setUint32(at + 18, entry.data.length, true);
    view.setUint32(at + 22, entry.data.length, true);
    view.setUint16(at + 26, entry.nameBytes.length, true);
    view.setUint16(at + 28, 0, true);
    out.set(entry.nameBytes, at + 30);
    out.set(entry.data, at + 30 + entry.nameBytes.length);
    at += 30 + entry.nameBytes.length + entry.data.length;
  }
  const centralStart = at;
  for (const entry of entries) {
    view.setUint32(at, 0x02014b50, true);
    view.setUint16(at + 4, 20, true); // version made by
    view.setUint16(at + 6, 20, true); // version needed
    view.setUint16(at + 8, 0x0800, true);
    view.setUint16(at + 10, 0, true);
    view.setUint16(at + 12, DOS_TIME, true);
    view.setUint16(at + 14, DOS_DATE, true);
    view.setUint32(at + 16, entry.crc, true);
    view.setUint32(at + 20, entry.data.length, true);
    view.setUint32(at + 24, entry.data.length, true);
    view.setUint16(at + 28, entry.nameBytes.length, true);
    view.setUint16(at + 30, 0, true); // extra
    view.setUint16(at + 32, 0, true); // comment
    view.setUint16(at + 34, 0, true); // disk start
    view.setUint16(at + 36, 0, true); // internal attributes
    view.setUint32(at + 38, 0, true); // external attributes
    view.setUint32(at + 42, entry.offset, true);
    out.set(entry.nameBytes, at + 46);
    at += 46 + entry.nameBytes.length;
  }
  const centralEnd = at;
  view.setUint32(at, 0x06054b50, true);
  view.setUint16(at + 4, 0, true);
  view.setUint16(at + 6, 0, true);
  view.setUint16(at + 8, entries.length, true);
  view.setUint16(at + 10, entries.length, true);
  view.setUint32(at + 12, centralEnd - centralStart, true);
  view.setUint32(at + 16, centralStart, true);
  view.setUint16(at + 20, 0, true);
  return out;
}

/** Alias with the archive method in the name. */
export const zipStore = makeZip;

/**
 * Reads a STORE ZIP archive (the kind `makeZip` writes) into a Map of name to
 * bytes. Checks the central directory, every local header, the CRC-32 and the
 * byte lengths. Throws on compressed entries so a resume never works from
 * bytes it cannot verify. Entries stay in central-directory order.
 */
export function readZip(bytes) {
  const data = bytes instanceof Uint8Array ? bytes : (bytes instanceof ArrayBuffer ? new Uint8Array(bytes) : ArrayBuffer.isView(bytes) ? new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength) : null);
  if (!data) throw new Error("readZip needs a Uint8Array or ArrayBuffer");
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  if (data.length < 22) throw new Error("ZIP is too short: no end record");
  let eocd = -1;
  const lowest = Math.max(0, data.length - 22 - 0xffff);
  for (let at = data.length - 22; at >= lowest; at--) {
    if (data[at] === 0x50 && data[at + 1] === 0x4b && data[at + 2] === 0x05 && data[at + 3] === 0x06) { eocd = at; break; }
  }
  if (eocd < 0) throw new Error("ZIP has no end-of-central-directory record");
  const count = view.getUint16(eocd + 10, true);
  const centralSize = view.getUint32(eocd + 12, true);
  const centralStart = view.getUint32(eocd + 16, true);
  if (count === 0xffff || centralStart === 0xffffffff || centralSize === 0xffffffff) throw new Error("ZIP64 archives are not supported");
  if (centralStart + centralSize > data.length) throw new Error("ZIP central directory runs past the end of the file");
  const decoder = new TextDecoder();
  const out = new Map();
  let at = centralStart;
  for (let i = 0; i < count; i++) {
    if (at + 46 > data.length || view.getUint32(at, true) !== 0x02014b50) throw new Error(`ZIP central entry ${i} has a bad signature`);
    const method = view.getUint16(at + 10, true);
    const crc = view.getUint32(at + 16, true);
    const compSize = view.getUint32(at + 20, true);
    const uncompSize = view.getUint32(at + 24, true);
    const nameLen = view.getUint16(at + 28, true);
    const extraLen = view.getUint16(at + 30, true);
    const commentLen = view.getUint16(at + 32, true);
    const localAt = view.getUint32(at + 42, true);
    const nameBytes = data.subarray(at + 46, at + 46 + nameLen);
    const name = decoder.decode(nameBytes);
    at += 46 + nameLen + extraLen + commentLen;
    if (out.has(name)) throw new Error(`ZIP has duplicate entry "${name}"`);
    if (method !== 0) throw new Error(`ZIP entry "${name}" uses compression method ${method}; only STORE archives can be resumed`);
    if (compSize !== uncompSize) throw new Error(`ZIP entry "${name}" has mismatched STORE sizes`);
    if (localAt + 30 > data.length || view.getUint32(localAt, true) !== 0x04034b50) throw new Error(`ZIP entry "${name}" has a bad local header`);
    const localNameLen = view.getUint16(localAt + 26, true);
    const localExtraLen = view.getUint16(localAt + 28, true);
    const start = localAt + 30 + localNameLen + localExtraLen;
    if (start + compSize > data.length) throw new Error(`ZIP entry "${name}" runs past the end of the file`);
    const entryBytes = data.slice(start, start + compSize);
    if (crc32(entryBytes) !== crc) throw new Error(`ZIP entry "${name}" failed its CRC-32 check`);
    out.set(name, entryBytes);
  }
  return out;
}

/** Converts one 0..1 sRGB channel value to linear light. */
export function srgbChannelToLinear(v) {
  const x = Math.max(0, Math.min(1, Number(v) || 0));
  return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
}

const EXR_MAGIC = 0x01312f76;
const EXR_VERSION = 2;
const EXR_PIXEL_FLOAT = 2;
const EXR_PIXEL_HALF = 1;
const EXR_CHANNELS = ["A", "B", "G", "R"];

function exrAttribute(out, name, kind, data) {
  out.push(...utf8.encode(name), 0);
  out.push(...utf8.encode(kind), 0);
  const size = data.length;
  out.push(size & 0xff, (size >>> 8) & 0xff, (size >>> 16) & 0xff, (size >>> 24) & 0xff);
  out.push(...data);
}

function i32le(value) {
  return [value & 0xff, (value >>> 8) & 0xff, (value >>> 16) & 0xff, (value >>> 24) & 0xff];
}

function f32le(value) {
  const bytes = new Uint8Array(4);
  new DataView(bytes.buffer).setFloat32(0, value, true);
  return Array.from(bytes);
}

function exrChannelList(names, pixelType) {
  const channels = [];
  for (const name of names) {
    channels.push(...utf8.encode(name), 0);
    channels.push(...i32le(pixelType));
    channels.push(0, 0, 0, 0);
    channels.push(...i32le(1), ...i32le(1));
  }
  channels.push(0);
  return channels;
}

function exrHeaderWithChannels(width, height, names, pixelType) {
  const out = [];
  exrAttribute(out, "channels", "chlist", exrChannelList(names, pixelType));
  exrAttribute(out, "compression", "compression", [0]); // NO_COMPRESSION
  const window = [...i32le(0), ...i32le(0), ...i32le(width - 1), ...i32le(height - 1)];
  exrAttribute(out, "dataWindow", "box2i", window);
  exrAttribute(out, "displayWindow", "box2i", window);
  exrAttribute(out, "lineOrder", "lineOrder", [0]); // INCREASING_Y
  exrAttribute(out, "pixelAspectRatio", "float", f32le(1));
  exrAttribute(out, "screenWindowCenter", "v2f", [...f32le(0), ...f32le(0)]);
  exrAttribute(out, "screenWindowWidth", "float", f32le(1));
  out.push(0); // end of header
  return new Uint8Array(out);
}

/** The nearest IEEE 754 binary16 bit pattern of a float, ties to even. */
export function toHalf(value) {
  const f = new Float32Array(1);
  f[0] = Number(value) || 0;
  const bits = new DataView(f.buffer).getUint32(0, true);
  const sign = (bits >>> 16) & 0x8000;
  const exp = (bits >>> 23) & 0xff;
  const mant = bits & 0x7fffff;
  if (exp === 0xff) return sign | (mant ? 0x7e00 : 0x7c00);
  let e = exp - 127 + 15;
  if (e >= 31) return sign | 0x7c00;
  if (e <= 0) {
    if (e < -10) return sign;
    const m = mant | 0x800000;
    const shift = 14 - e;
    let half = m >>> shift;
    const rem = m & ((1 << shift) - 1);
    const mid = 1 << (shift - 1);
    if (rem > mid || (rem === mid && (half & 1))) half++;
    return sign | half;
  }
  let half = mant >>> 13;
  const rem = mant & 0x1fff;
  if (rem > 0x1000 || (rem === 0x1000 && (half & 1))) {
    half++;
    if (half === 0x400) {
      half = 0;
      e++;
      if (e >= 31) return sign | 0x7c00;
    }
  }
  return sign | ((e << 10) | half);
}

/**
 * Encodes one linear RGBA float image as an OpenEXR 2 single-part scanline
 * file with A, B, G, R channels and no compression, the same layout as
 * crates/openember-io/src/export/exr/mod.rs. `options.bitDepth` is 32
 * (FLOAT, default) or 16 (HALF, rounded with toHalf).
 */
export function encodeExrRgba(width, height, rgba, options = {}) {
  const w = Number(width);
  const h = Number(height);
  if (!Number.isInteger(w) || !Number.isInteger(h) || w <= 0 || h <= 0) {
    throw new Error("EXR width and height must be positive integers");
  }
  const bitDepth = Number(options && options.bitDepth) === 16 ? 16 : 32;
  const values = rgba instanceof Float32Array ? rgba : Float32Array.from(rgba || []);
  const expected = w * h * 4;
  if (values.length !== expected) {
    throw new Error(`EXR needs ${expected} RGBA floats for ${w} x ${h}, got ${values.length}`);
  }
  const pixelBytes = bitDepth === 16 ? 2 : 4;
  const pixelType = bitDepth === 16 ? EXR_PIXEL_HALF : EXR_PIXEL_FLOAT;
  if (w * EXR_CHANNELS.length * pixelBytes > 0x7fffffff) throw new Error("the image is too wide for an EXR file");
  const header = exrHeaderWithChannels(w, h, EXR_CHANNELS, pixelType);
  const scanlineBytes = w * EXR_CHANNELS.length * pixelBytes;
  const tableStart = 8 + header.length;
  const blockStart = tableStart + h * 8;
  const blockSize = 8 + scanlineBytes;
  const total = blockStart + h * blockSize;
  const out = new Uint8Array(total);
  const view = new DataView(out.buffer, out.byteOffset, out.byteLength);
  view.setUint32(0, EXR_MAGIC, true);
  view.setUint32(4, EXR_VERSION, true);
  out.set(header, 8);
  for (let y = 0; y < h; y++) view.setBigUint64(tableStart + y * 8, BigInt(blockStart + y * blockSize), true);
  const slots = { R: 0, G: 1, B: 2, A: 3 };
  for (let y = 0; y < h; y++) {
    const block = blockStart + y * blockSize;
    view.setInt32(block, y, true);
    view.setInt32(block + 4, scanlineBytes, true);
    let at = block + 8;
    for (const channel of EXR_CHANNELS) {
      const slot = slots[channel];
      for (let x = 0; x < w; x++) {
        const value = values[(y * w + x) * 4 + slot];
        if (bitDepth === 16) view.setUint16(at, toHalf(value), true);
        else view.setFloat32(at, value, true);
        at += pixelBytes;
      }
    }
  }
  return out;
}

/**
 * Encodes a multi-layer OpenEXR 2 scanline file, matching
 * crates/openember-io/src/export/exr/layers.rs: one group of four FLOAT
 * channels `<layer>.A`, `<layer>.B`, `<layer>.G`, `<layer>.R` per layer,
 * sorted by channel name, no compression. `layers` is an array of
 * `{ name, rgba }` with RGBA Float32Array values (row-major).
 */
export function encodeExrLayers(width, height, layers) {
  const w = Number(width);
  const h = Number(height);
  if (!Number.isInteger(w) || !Number.isInteger(h) || w <= 0 || h <= 0) {
    throw new Error("EXR width and height must be positive integers");
  }
  if (!Array.isArray(layers) || layers.length === 0) throw new Error("no layers to write");
  const expected = w * h * 4;
  const seen = new Set();
  const prepared = layers.map((layer) => {
    if (!layer || typeof layer.name !== "string" || !layer.name.length || layer.name.includes(".")) {
      throw new Error("every EXR layer needs a name without dots");
    }
    if (seen.has(layer.name)) throw new Error(`two layers have the name ${layer.name}`);
    seen.add(layer.name);
    const values = layer.rgba instanceof Float32Array ? layer.rgba : Float32Array.from(layer.rgba || []);
    if (values.length !== expected) {
      throw new Error(`EXR layer ${layer.name} needs ${expected} RGBA floats for ${w} x ${h}, got ${values.length}`);
    }
    return { name: layer.name, rgba: values };
  });
  const slots = { A: 3, B: 2, G: 1, R: 0 };
  const channels = [];
  for (const layer of prepared) {
    for (const suffix of ["A", "B", "G", "R"]) channels.push({ name: `${layer.name}.${suffix}`, layer, slot: slots[suffix] });
  }
  channels.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const names = channels.map((channel) => channel.name);
  if (w * names.length * 4 > 0x7fffffff) throw new Error("the image is too wide for an EXR file");
  const header = exrHeaderWithChannels(w, h, names, EXR_PIXEL_FLOAT);
  const scanlineBytes = w * names.length * 4;
  const tableStart = 8 + header.length;
  const blockStart = tableStart + h * 8;
  const blockSize = 8 + scanlineBytes;
  const out = new Uint8Array(blockStart + h * blockSize);
  const view = new DataView(out.buffer, out.byteOffset, out.byteLength);
  view.setUint32(0, EXR_MAGIC, true);
  view.setUint32(4, EXR_VERSION, true);
  out.set(header, 8);
  for (let y = 0; y < h; y++) view.setBigUint64(tableStart + y * 8, BigInt(blockStart + y * blockSize), true);
  for (let y = 0; y < h; y++) {
    const block = blockStart + y * blockSize;
    view.setInt32(block, y, true);
    view.setInt32(block + 4, scanlineBytes, true);
    let at = block + 8;
    for (const channel of channels) {
      for (let x = 0; x < w; x++) {
        view.setFloat32(at, channel.layer.rgba[(y * w + x) * 4 + channel.slot], true);
        at += 4;
      }
    }
  }
  return out;
}

// Magic, file version and header layout of the OpenVDB files this repo writes
// (crates/openember-io/src/vdb.rs and tests/vdb.rs):
//   0..8   magic [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0]
//   8..12  file version (224)
//   12..16 library major, 16..20 library minor
//   20     has-grid-offsets byte
//   21..57 36-byte ASCII UUID
//   57..61 file metadata entry count
//   61..65 grid count
const VDB_MAGIC = [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0];

/**
 * Checks the OpenVDB header the repo writer produces. Never throws on a short
 * or wrong buffer: `ok` is false and `note` says why.
 */
export function validateVdbHeader(input, { forImport = false } = {}) {
  const bytes = input instanceof Uint8Array
    ? input
    : input instanceof ArrayBuffer
      ? new Uint8Array(input)
      : ArrayBuffer.isView(input)
        ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
        : null;
  const empty = {
    ok: false, version: null, gridCount: null, byteLength: bytes ? bytes.length : 0,
    magicOk: false, versionOk: false, libraryVersion: null, uuid: null, hasGridOffsets: null,
    note: "not a byte buffer",
  };
  if (!bytes) return empty;
  if (bytes.length < 65) {
    return { ...empty, magicOk: false, note: `truncated header: ${bytes.length} bytes, need at least 65` };
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const magicOk = VDB_MAGIC.every((b, i) => bytes[i] === b);
  const version = view.getUint32(8, true);
  const versionOk = forImport ? version >= 220 && version <= 225 : version === 224;
  const libMajor = view.getUint32(12, true);
  const libMinor = view.getUint32(16, true);
  const hasGridOffsets = bytes[20];
  let uuid = "";
  for (let i = 21; i < 57; i++) uuid += String.fromCharCode(bytes[i]);
  const metadataCount = view.getUint32(57, true);
  const gridCount = view.getUint32(61, true);
  const printable = /^[\x20-\x7e]{36}$/.test(uuid);
  const ok = magicOk && versionOk && gridCount > 0 && printable;
  let note = "OpenVDB header";
  if (!magicOk) note = "bad magic bytes: not an OpenVDB file";
  else if (!versionOk) note = forImport ? `unsupported file version ${version}: expected 220 to 225` : `unsupported file version ${version}: expected 224`;
  else if (!printable) note = "the 36-byte UUID field is not ASCII text";
  else if (gridCount === 0) note = "the header says there are no grids";
  else note = `${gridCount} grid(s), library ${libMajor}.${libMinor}, ${hasGridOffsets ? "grid offsets" : "no grid offsets"}, ${metadataCount} file metadata entries`;
  return {
    ok, version, gridCount, byteLength: bytes.length, magicOk, versionOk,
    libraryVersion: `${libMajor}.${libMinor}`, uuid, hasGridOffsets, metadataCount, note,
  };
}


// ------------------------------------------------------------------ GIF
// Animated GIF encoder matching crates/openember-io/src/export/gif.rs:
// GIF89a, one shared 256-colour median-cut palette built from every frame,
// no dithering, infinite loop, frame delay (100 / fps).clamp(2, 100) cs.

function gifChannel(key, axis) {
  return axis === 0 ? (key >> 10) & 31 : axis === 1 ? (key >> 5) & 31 : key & 31;
}

function gifWidestAxis(group) {
  let best = 0, bestSpread = 0;
  for (let axis = 0; axis < 3; axis++) {
    let low = 32, high = -1;
    for (const bin of group) {
      const c = gifChannel(bin.key, axis);
      if (c < low) low = c;
      if (c > high) high = c;
    }
    if (high - low > bestSpread) { best = axis; bestSpread = high - low; }
  }
  return best;
}

/** 256-colour median-cut palette as 768 RGB bytes, from RGBA frames. */
export function gifPalette(frames) {
  const bins = new Map();
  for (const rgba of frames) {
    for (let i = 0; i < rgba.length; i += 4) {
      const r = rgba[i], g = rgba[i + 1], b = rgba[i + 2];
      const key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
      let bin = bins.get(key);
      if (!bin) { bin = { key, count: 0, r: 0, g: 0, b: 0 }; bins.set(key, bin); }
      bin.count++; bin.r += r; bin.g += g; bin.b += b;
    }
  }
  const items = Array.from(bins.values()).sort((a, b) => a.key - b.key);
  let boxes = items.length ? [items] : [];
  while (boxes.length < 256) {
    let index = -1, spread = 0;
    for (let i = 0; i < boxes.length; i++) {
      const group = boxes[i];
      if (group.length < 2) continue;
      const axis = gifWidestAxis(group);
      let low = 32, high = -1;
      for (const bin of group) {
        const c = gifChannel(bin.key, axis);
        if (c < low) low = c;
        if (c > high) high = c;
      }
      if (high - low > spread) { index = i; spread = high - low; }
    }
    if (index < 0) break;
    const split = boxes[index].slice();
    const axis = gifWidestAxis(split);
    split.sort((a, b) => gifChannel(a.key, axis) - gifChannel(b.key, axis) || a.key - b.key);
    const total = split.reduce((sum, bin) => sum + bin.count, 0);
    let seen = 0, cut = Math.floor(split.length / 2);
    for (let p = 0; p < split.length; p++) {
      seen += split[p].count;
      if (seen * 2 >= total) { cut = Math.min(p + 1, split.length - 1); if (cut < 1) cut = 1; break; }
    }
    const right = split.splice(cut);
    if (!split.length || !right.length) break;
    boxes.splice(index, 1, split, right);
  }
  const out = [];
  for (const group of boxes) {
    let count = 0, r = 0, g = 0, b = 0;
    for (const bin of group) { count += bin.count; r += bin.r; g += bin.g; b += bin.b; }
    if (!count) continue;
    out.push(Math.floor(r / count), Math.floor(g / count), Math.floor(b / count));
  }
  let level = 0;
  while (out.length < 256 * 3) { out.push(level, level, level); level++; }
  return new Uint8Array(out.slice(0, 256 * 3));
}

function gifLookup(palette) {
  const count = Math.min(256, Math.floor(palette.length / 3));
  const table = new Uint8Array(32 * 32 * 32);
  for (let r = 0; r < 32; r++) {
    const pr = Math.floor((r * 255) / 31);
    for (let g = 0; g < 32; g++) {
      const pg = Math.floor((g * 255) / 31);
      for (let b = 0; b < 32; b++) {
        const pb = Math.floor((b * 255) / 31);
        let best = 0, bestD = 0x7fffffff;
        for (let i = 0; i < count; i++) {
          const dr = palette[i * 3] - pr, dg = palette[i * 3 + 1] - pg, db = palette[i * 3 + 2] - pb;
          const d = dr * dr + dg * dg + db * db;
          if (d < bestD) { best = i; bestD = d; }
        }
        table[r * 1024 + g * 32 + b] = best;
      }
    }
  }
  return table;
}

function gifIndices(rgba, table) {
  const out = new Uint8Array(rgba.length / 4);
  for (let i = 0, p = 0; i < rgba.length; i += 4, p++) {
    out[p] = table[((rgba[i] >> 3) << 10) | ((rgba[i + 1] >> 3) << 5) | (rgba[i + 2] >> 3)];
  }
  return out;
}

function gifLzw(indices, minCodeSize = 8) {
  const clear = 1 << minCodeSize, eoi = clear + 1;
  let next = eoi + 1, codeSize = minCodeSize + 1;
  let dict = new Map();
  const bytes = [];
  let bitBuf = 0, bitCount = 0;
  const emit = (code) => {
    bitBuf |= code << bitCount;
    bitCount += codeSize;
    while (bitCount >= 8) { bytes.push(bitBuf & 0xff); bitBuf >>>= 8; bitCount -= 8; }
  };
  emit(clear);
  if (indices.length) {
    let prefix = indices[0];
    for (let i = 1; i < indices.length; i++) {
      const k = indices[i];
      const key = (prefix << 8) | k;
      if (dict.has(key)) {
        prefix = dict.get(key);
      } else {
        emit(prefix);
        if (next < 4096) {
          dict.set(key, next++);
          if (next > (1 << codeSize) && codeSize < 12) codeSize++;
        } else {
          emit(clear);
          dict = new Map();
          next = eoi + 1;
          codeSize = minCodeSize + 1;
        }
        prefix = k;
      }
    }
    emit(prefix);
  }
  emit(eoi);
  if (bitCount > 0) bytes.push(bitBuf & 0xff);
  const out = [];
  for (let i = 0; i < bytes.length; i += 255) {
    const chunk = bytes.slice(i, i + 255);
    out.push(chunk.length);
    for (let j = 0; j < chunk.length; j++) out.push(chunk[j]);
  }
  out.push(0);
  return out;
}

/**
 * Encodes RGBA frames as one looping animated GIF89a. `frames` is an array of
 * Uint8Array RGBA buffers. Returns the complete file as a Uint8Array.
 */
export function encodeGif(width, height, frames, fps = 12, options = {}) {
  const w = Number(width), h = Number(height);
  if (!Number.isInteger(w) || !Number.isInteger(h) || w <= 0 || h <= 0 || w > 65535 || h > 65535) {
    throw new Error("GIF width and height must be positive integers up to 65535");
  }
  if (!Array.isArray(frames) || frames.length === 0) throw new Error("a GIF needs at least one frame");
  const expected = w * h * 4;
  for (let i = 0; i < frames.length; i++) {
    if (!frames[i] || frames[i].length !== expected) throw new Error(`GIF frame ${i} needs ${expected} RGBA bytes`);
  }
  const rate = Math.max(1, Math.round(Number(fps) || 12));
  const delay = Math.max(2, Math.min(100, Math.floor(100 / rate)));
  const loop = options && options.loop !== undefined ? Number(options.loop) & 0xffff : 0;
  const palette = gifPalette(frames);
  const table = gifLookup(palette);
  const out = [];
  const pushLE16 = (v) => { out.push(v & 0xff, (v >> 8) & 0xff); };
  out.push(...utf8.encode("GIF89a"));
  pushLE16(w); pushLE16(h);
  out.push(0xf7, 0, 0); // global table, 256 colours, colour resolution 8 bits
  for (let i = 0; i < palette.length; i++) out.push(palette[i]);
  // NETSCAPE2.0 application extension with the loop count (0 = forever).
  out.push(0x21, 0xff, 0x0b, ...utf8.encode("NETSCAPE2.0"), 0x03, 0x01);
  pushLE16(loop);
  out.push(0x00);
  for (const rgba of frames) {
    const indices = gifIndices(rgba, table);
    out.push(0x21, 0xf9, 0x04, 0x00);
    pushLE16(delay);
    out.push(0x00, 0x00);
    out.push(0x2c);
    pushLE16(0); pushLE16(0);
    pushLE16(w); pushLE16(h);
    out.push(0x00);
    out.push(8);
    const lzw = gifLzw(indices, 8);
    for (let i = 0; i < lzw.length; i++) out.push(lzw[i]);
  }
  out.push(0x3b);
  return new Uint8Array(out);
}


// ------------------------------------------------------- particle range export
//
// Shared shape of the particle export manifest and resume plan. The manifest
// JSON itself is built by the Rust shared type through the WASM bridge
// (crates/openember-io/src/export/particle.rs); these helpers mirror the same
// frame list, file naming and compatibility rules for the browser file loop and
// the Node check.

/** FNV-1a 64 of bytes, as 16 lowercase hex characters. */
export function fnv1a64Hex(bytes) {
  let hash = 0xcbf29ce484222325n;
  for (let i = 0; i < bytes.length; i++) {
    hash ^= BigInt(bytes[i]);
    hash = BigInt.asUintN(64, hash * 0x100000001b3n);
  }
  return hash.toString(16).padStart(16, "0");
}

/** Frames between start and end at step, in order (same as the desktop node). */
export function particleFrameList(start, end, step) {
  const a = Math.max(0, Math.trunc(Number(start) || 0));
  const b = Math.max(0, Math.trunc(Number(end) || 0));
  const s = Math.max(1, Math.trunc(Number(step) || 1));
  const out = [];
  const first = Math.min(a, b);
  const last = Math.max(a, b);
  for (let frame = first; frame <= last; frame += s) {
    out.push(frame);
    if (frame > Number.MAX_SAFE_INTEGER - s) break;
  }
  return out;
}

/** File name of one particle file: `<name>.<frame>.<ext>` or `<name>.<ext>`. */
export function particleFileName(name, frame, ext, oneFilePerFrame) {
  return oneFilePerFrame ? `${name}.${frame}.${ext}` : `${name}.${ext}`;
}

/** Manifest file name beside the particle files. */
export function particleManifestPath(name) {
  return `${name}.manifest.json`;
}

/** Expected file entries for a run: one per frame, or one combined file. */
export function particleExpectedFiles(spec) {
  const frames = particleFrameList(spec.start, spec.end, spec.step);
  if (spec.one_file_per_frame) {
    return frames.map((frame) => ({ path: particleFileName(spec.name, frame, spec.format, true), frame }));
  }
  return [{ path: particleFileName(spec.name, 0, spec.format, false), frame: null }];
}

/** True when a previous manifest describes the same particle run settings. */
export function particleManifestCompatible(previous, spec) {
  if (!previous || typeof previous !== "object") return false;
  const step = Math.max(1, Math.trunc(Number(spec.step) || 1));
  return previous.format_version === 1
    && previous.kind === "particles"
    && previous.name === spec.name
    && previous.format === spec.format
    && previous.stream === spec.stream
    && Number(previous.start) === Number(spec.start)
    && Number(previous.end) === Number(spec.end)
    && Number(previous.step) === step
    && Boolean(previous.one_file_per_frame) === Boolean(spec.one_file_per_frame)
    && Boolean(previous.spawn_per_frame) === Boolean(spec.spawn_per_frame)
    && previous.source_identity === (spec.source_identity || "");
}

/**
 * Plans which expected files can be kept from an earlier run. `diskFiles` maps
 * path to the bytes currently on disk. A file is kept only when the manifest
 * matches the settings, the recorded frame matches, and both byte length and
 * FNV-1a checksum still match.
 */
export function particleResumePlan(previous, spec, diskFiles) {
  const expected = particleExpectedFiles(spec);
  const compatible = particleManifestCompatible(previous, spec);
  const reusable = new Map();
  if (!compatible) return { compatible, expected, reusable };
  const recorded = new Map();
  for (const entry of previous.files || []) {
    if (entry && typeof entry.path === "string") recorded.set(entry.path, entry);
  }
  const read = (path) => (diskFiles instanceof Map ? diskFiles.get(path) : diskFiles ? diskFiles[path] : undefined);
  for (const want of expected) {
    const entry = recorded.get(want.path);
    if (!entry || (entry.frame ?? null) !== want.frame) continue;
    const bytes = read(want.path);
    if (!bytes) continue;
    const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    if (data.length === Number(entry.bytes) && fnv1a64Hex(data) === entry.checksum) {
      reusable.set(want.path, entry);
    }
  }
  return { compatible, expected, reusable };
}

/**
 * Builds one particle range ZIP, reusing frame bytes from a previous ZIP when
 * its manifest matches the settings and source identity. The manifest entry
 * is written first in the archive, before every frame entry. `encodeFrame(want)`
 * is called only for frames that are missing or no longer match their recorded
 * size/checksum; `buildManifest(entries, resumed)` builds the shared Rust
 * manifest text. Returns the archive bytes, entries, manifest and the lists
 * of reused and encoded paths.
 */
export function buildParticleRangeZip(spec, options = {}) {
  const expected = particleExpectedFiles(spec);
  let previousEntries = new Map();
  let previousManifest = null;
  if (options.previousZip) {
    previousEntries = readZip(options.previousZip);
    const text = previousEntries.get(particleManifestPath(spec.name));
    if (text) { try { previousManifest = JSON.parse(new TextDecoder().decode(text)); } catch (err) { previousManifest = null; } }
  }
  const plan = particleResumePlan(previousManifest, spec, previousEntries);
  const entries = [];
  const dataFiles = [];
  const reused = [];
  const encoded = [];
  for (const want of expected) {
    const kept = plan.reusable.get(want.path);
    if (kept) {
      const bytes = previousEntries.get(want.path);
      entries.push(kept);
      dataFiles.push({ name: want.path, data: bytes });
      reused.push(want.path);
      continue;
    }
    if (typeof options.encodeFrame !== "function") throw new Error("buildParticleRangeZip needs encodeFrame(want)");
    const raw = options.encodeFrame(want);
    const bytes = raw instanceof Uint8Array ? raw : typeof raw === "string" ? utf8.encode(raw) : fileBytes(raw, want.path);
    entries.push({ path: want.path, frame: want.frame, bytes: bytes.length, checksum: fnv1a64Hex(bytes) });
    dataFiles.push({ name: want.path, data: bytes });
    encoded.push(want.path);
  }
  if (typeof options.buildManifest !== "function") throw new Error("buildParticleRangeZip needs buildManifest(entries, resumed)");
  const manifestText = options.buildManifest(entries, reused.length);
  const manifest = JSON.parse(manifestText);
  const files = [{ name: particleManifestPath(spec.name), data: utf8.encode(manifestText) }, ...dataFiles];
  const zip = makeZip(files);
  return {
    zip, spec, entries, files, manifest, manifestText,
    reused, encoded, resumed: reused.length,
    names: files.map((file) => file.name),
    frameCount: entries.length,
  };
}

/**
 * Reads a previous particle ZIP and returns the compatibility and reuse plan
 * without encoding anything. Useful for a UI that wants to show what a resume
 * would keep before it starts sampling.
 */
export function particleZipResumePlan(previousZip, spec) {
  const entries = readZip(previousZip);
  const manifestText = entries.get(particleManifestPath(spec.name));
  let manifest = null;
  if (manifestText) { try { manifest = JSON.parse(new TextDecoder().decode(manifestText)); } catch (err) { manifest = null; } }
  const plan = particleResumePlan(manifest, spec, entries);
  return { ...plan, entries, manifest };
}

/**
 * Joins per-frame particle texts into one combined file. JSON arrays become
 * one array; CSV keeps one header row and appends every data row.
 */
export function combineParticleFrames(parts, format) {
  if (format === "csv") {
    const lines = [];
    let header = "";
    for (const text of parts) {
      const rows = String(text).split("\n");
      if (!header) header = rows[0] || "";
      for (let i = 1; i < rows.length; i++) if (rows[i].length) lines.push(rows[i]);
    }
    return `${header}\n${lines.length ? lines.join("\n") + "\n" : ""}`;
  }
  const bodies = parts.map((text) => {
    const s = String(text).trim();
    return s.startsWith("[") && s.endsWith("]") ? s.slice(1, -1).trim() : s;
  }).filter(Boolean);
  return `[${bodies.join(",")}]`;
}

// ------------------------------------------- GIF and layer EXR folder manifests
//
// One shared manifest/resume shape for the GIF folder and multi-layer EXR
// folder exports. It follows the particle range rules: a compatible manifest
// names each expected file, and a file is reused only when its recorded frame,
// byte length and FNV-1a checksum still match the bytes on disk.

/** Manifest file name beside a GIF or layer EXR folder export. */
export function rangeManifestPath(name) {
  return `${name}.manifest.json`;
}

/** Per-frame file name for a frame-sequence folder export. */
export function rangeFrameFileName(name, frame, ext) {
  return `${name}_${String(frame).padStart(4, "0")}.${ext}`;
}

/** Expected files for a GIF (one joined file) or multi-layer EXR frame range. */
export function rangeExpectedFiles(spec) {
  if (spec.joined) return [{ path: spec.file, frame: null }];
  const frames = particleFrameList(spec.start, spec.end, spec.step);
  return frames.map((frame) => ({ path: rangeFrameFileName(spec.name, frame, spec.format), frame }));
}

/** True when a previous manifest describes the same GIF/EXR folder run. */
export function rangeManifestCompatible(previous, spec) {
  if (!previous || typeof previous !== "object") return false;
  const step = Math.max(1, Math.trunc(Number(spec.step) || 1));
  return previous.format_version === 1
    && previous.kind === spec.kind
    && previous.name === spec.name
    && previous.format === spec.format
    && Number(previous.width) === Number(spec.width)
    && Number(previous.height) === Number(spec.height)
    && Number(previous.start) === Number(spec.start)
    && Number(previous.end) === Number(spec.end)
    && Number(previous.step) === step
    && Boolean(previous.joined) === Boolean(spec.joined)
    && Number(previous.fps || 0) === Number(spec.fps || 0)
    && previous.source_identity === (spec.source_identity || "");
}

/** Plans which GIF/layer EXR files can be kept from an earlier folder run. */
export function rangeResumePlan(previous, spec, diskFiles) {
  const expected = rangeExpectedFiles(spec);
  const compatible = rangeManifestCompatible(previous, spec);
  const reusable = new Map();
  if (!compatible) return { compatible, expected, reusable };
  const recorded = new Map();
  for (const entry of previous.files || []) {
    if (entry && typeof entry.path === "string") recorded.set(entry.path, entry);
  }
  const read = (path) => (diskFiles instanceof Map ? diskFiles.get(path) : diskFiles ? diskFiles[path] : undefined);
  for (const want of expected) {
    const entry = recorded.get(want.path);
    if (!entry || (entry.frame ?? null) !== want.frame) continue;
    const bytes = read(want.path);
    if (!bytes) continue;
    const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    if (data.length === Number(entry.bytes) && fnv1a64Hex(data) === entry.checksum) {
      reusable.set(want.path, entry);
    }
  }
  return { compatible, expected, reusable };
}

/** Shared manifest object for GIF and multi-layer EXR folder runs. */
export function rangeManifest(spec, entries, resumed = 0) {
  return {
    format_version: 1,
    kind: spec.kind,
    name: spec.name,
    format: spec.format,
    width: Number(spec.width),
    height: Number(spec.height),
    start: Number(spec.start),
    end: Number(spec.end),
    step: Math.max(1, Math.trunc(Number(spec.step) || 1)),
    joined: Boolean(spec.joined),
    fps: Number(spec.fps || 0),
    source_identity: spec.source_identity || "",
    resumed: Number(resumed) || 0,
    files: entries,
  };
}
