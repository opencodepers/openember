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

/** Converts one 0..1 sRGB channel value to linear light. */
export function srgbChannelToLinear(v) {
  const x = Math.max(0, Math.min(1, Number(v) || 0));
  return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
}

const EXR_MAGIC = 0x01312f76;
const EXR_VERSION = 2;
const EXR_PIXEL_FLOAT = 2;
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

function exrHeader(width, height) {
  const out = [];
  // channels (chlist): name\0, pixel type i32, pLinear u8 + 3 reserved, xSampling i32, ySampling i32, ending with an empty name.
  const channels = [];
  for (const name of EXR_CHANNELS) {
    channels.push(...utf8.encode(name), 0);
    channels.push(...i32le(EXR_PIXEL_FLOAT));
    channels.push(0, 0, 0, 0);
    channels.push(...i32le(1), ...i32le(1));
  }
  channels.push(0);
  exrAttribute(out, "channels", "chlist", channels);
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

/**
 * Encodes one linear RGBA float image as an OpenEXR 2 single-part scanline
 * file with 32-bit FLOAT channels A, B, G, R and no compression, the same
 * layout as crates/openember-io/src/export/exr/mod.rs.
 */
export function encodeExrRgba(width, height, rgba) {
  const w = Number(width);
  const h = Number(height);
  if (!Number.isInteger(w) || !Number.isInteger(h) || w <= 0 || h <= 0) {
    throw new Error("EXR width and height must be positive integers");
  }
  const values = rgba instanceof Float32Array ? rgba : Float32Array.from(rgba || []);
  const expected = w * h * 4;
  if (values.length !== expected) {
    throw new Error(`EXR needs ${expected} RGBA floats for ${w} x ${h}, got ${values.length}`);
  }
  if (w * EXR_CHANNELS.length * 4 > 0x7fffffff) throw new Error("the image is too wide for an EXR file");
  const header = exrHeader(w, h);
  const scanlineBytes = w * EXR_CHANNELS.length * 4;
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
        view.setFloat32(at, values[(y * w + x) * 4 + slot], true);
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
export function validateVdbHeader(input) {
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
  const versionOk = version === 224;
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
  else if (!versionOk) note = `unsupported file version ${version}: expected 224`;
  else if (!printable) note = "the 36-byte UUID field is not ASCII text";
  else if (gridCount === 0) note = "the header says there are no grids";
  else note = `${gridCount} grid(s), library ${libMajor}.${libMinor}, ${hasGridOffsets ? "grid offsets" : "no grid offsets"}, ${metadataCount} file metadata entries`;
  return {
    ok, version, gridCount, byteLength: bytes.length, magicOk, versionOk,
    libraryVersion: `${libMajor}.${libMinor}`, uuid, hasGridOffsets, metadataCount, note,
  };
}
