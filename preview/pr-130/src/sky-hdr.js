// Radiance sky HDR parser (JS port of openember-render/src/sky_hdr.rs).
//
// The stream parser decodes one scanline at a time from a fetch body stream
// and keeps only the nine band sums, so a large .hdr file is never loaded as
// one buffer. parseSkyHdr remains for callers that already hold the bytes.

class SkyHdrFormatError extends Error {}
class SkyHdrDataError extends Error {}

function makeErrors(path) {
  return {
    format: (msg) => { throw new SkyHdrFormatError(`wrong sky HDR format for ${path}: ${msg}`); },
    data: (msg) => { throw new SkyHdrDataError(`invalid sky HDR ${path}: ${msg}`); },
  };
}

// Byte queue over a Web ReadableStream. `exact` and `byte` pull chunks only
// when the current scanline needs more bytes.
class ChunkReader {
  constructor(reader, errs) {
    this.reader = reader;
    this.errs = errs;
    this.chunks = [];
    this.offset = 0;
    this.done = false;
    this.pulls = 0;
    this.bytesPulled = 0;
  }
  async pull() {
    if (this.done) return false;
    const result = await this.reader.read();
    this.pulls += 1;
    if (result.done) {
      this.done = true;
      return false;
    }
    const value = result.value instanceof Uint8Array ? result.value : new Uint8Array(result.value);
    this.bytesPulled += value.length;
    if (value.length > 0) this.chunks.push(value);
    return true;
  }
  async byte(what = "scanline") {
    while (this.chunks.length === 0) {
      if (!(await this.pull())) return null;
    }
    const chunk = this.chunks[0];
    const value = chunk[this.offset++];
    if (this.offset >= chunk.length) {
      this.chunks.shift();
      this.offset = 0;
    }
    return value;
  }
  async exact(n, what = "scanline") {
    const out = new Uint8Array(n);
    let filled = 0;
    while (filled < n) {
      while (this.chunks.length === 0) {
        if (!(await this.pull())) {
          this.errs.data(`truncated ${what}`);
        }
      }
      const chunk = this.chunks[0];
      const take = Math.min(n - filled, chunk.length - this.offset);
      out.set(chunk.subarray(this.offset, this.offset + take), filled);
      this.offset += take;
      filled += take;
      if (this.offset >= chunk.length) {
        this.chunks.shift();
        this.offset = 0;
      }
    }
    return out;
  }
  async line() {
    const out = [];
    for (;;) {
      const b = await this.byte();
      if (b === null) {
        if (out.length === 0) return null;
        throw this.errs.format("unterminated HDR header");
      }
      if (b === 10) {
        const text = new TextDecoder("utf-8").decode(new Uint8Array(out));
        return text.replace(/\r$/, "");
      }
      out.push(b);
      if (out.length > 4096) throw this.errs.format("HDR header line is too long");
    }
  }
}

function rgbeToFloat(r, g, b, e) {
  if (e === 0) return [0, 0, 0];
  const scale = Math.pow(2, e - 136);
  return [r * scale, g * scale, b * scale];
}

async function parseScanline(source, width, errs) {
  const w = width;
  let head;
  try {
    head = await source.exact(4, "scanline header");
  } catch (err) {
    throw err;
  }
  const h0 = head[0], h1 = head[1], h2 = head[2], h3 = head[3];
  if (h0 === 2 && h1 === 2 && (h2 & 0x80) === 0) {
    const scanWidth = (h2 << 8) | h3;
    if (scanWidth !== w) errs.data(`scanline width ${scanWidth} does not match ${w}`);
    const channels = [new Uint8Array(w), new Uint8Array(w), new Uint8Array(w), new Uint8Array(w)];
    for (const channel of channels) {
      let x = 0;
      while (x < w) {
        const count = await source.byte("RLE scanline");
        if (count === null) errs.data("truncated RLE scanline");
        if (count > 128) {
          const run = count - 128;
          if (x + run > w) errs.data("bad RLE run");
          const value = await source.byte("RLE scanline");
          if (value === null) errs.data("truncated RLE scanline");
          channel.fill(value, x, x + run);
          x += run;
        } else if (count > 0) {
          if (x + count > w) errs.data("bad RLE literal");
          const literal = await source.exact(count, "RLE scanline");
          channel.set(literal, x);
          x += count;
        } else {
          errs.data("zero RLE count");
        }
      }
    }
    const row = new Array(w);
    for (let x = 0; x < w; x++) {
      row[x] = rgbeToFloat(channels[0][x], channels[1][x], channels[2][x], channels[3][x]);
    }
    return row;
  }
  // Old flat RGBE scanline: the header bytes are the first pixel. Read the
  // remaining pixels of this row in one request, then decode synchronously.
  const row = new Array(w);
  row[0] = rgbeToFloat(h0, h1, h2, h3);
  if (w > 1) {
    const rest = await source.exact((w - 1) * 4, "flat scanline");
    for (let x = 1; x < w; x++) {
      const at = (x - 1) * 4;
      row[x] = rgbeToFloat(rest[at], rest[at + 1], rest[at + 2], rest[at + 3]);
    }
  }
  return row;
}

async function parseHeader(source, errs) {
  const first = await source.line();
  if (first === null) errs.format("missing Radiance signature line");
  if (first !== "#?RADIANCE" && first !== "#?RGBE") errs.format(`first line is "${first}", not #?RADIANCE`);
  let sawFormat = false;
  for (;;) {
    const line = await source.line();
    if (line === null) errs.format("unterminated HDR header");
    if (line === "") break;
    if (line.startsWith("FORMAT=")) {
      sawFormat = true;
      const value = line.slice("FORMAT=".length).trim();
      if (value !== "32-bit_rle_rgbe") errs.format(`FORMAT is "${value}", not 32-bit_rle_rgbe`);
    }
  }
  if (!sawFormat) errs.format("no FORMAT=32-bit_rle_rgbe line");
  const res = await source.line();
  if (res === null) errs.format("missing resolution line");
  const parts = res.trim().split(/\s+/);
  if (parts.length !== 4 || parts[0] !== "-Y" || parts[2] !== "+X") {
    errs.format(`unsupported resolution line "${res.trim()}"; expected -Y height +X width`);
  }
  const height = Number(parts[1]);
  const width = Number(parts[3]);
  if (!Number.isInteger(height) || !Number.isInteger(width) || width <= 0 || height <= 0 || width > 16384 || height > 16384) {
    errs.format(`unsupported HDR size ${parts[3]}x${parts[1]}`);
  }
  return { width, height };
}

async function collectBands(source, width, height, errs) {
  const third = Math.max(1, Math.floor(height / 3));
  const sums = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
  const counts = [0, 0, 0];
  for (let y = 0; y < height; y++) {
    const row = await parseScanline(source, width, errs);
    const band = y < third ? 0 : (y >= height - third ? 2 : 1);
    for (const pixel of row) {
      sums[band][0] += pixel[0]; sums[band][1] += pixel[1]; sums[band][2] += pixel[2];
    }
    counts[band] += width;
  }
  const average = (band) => {
    const n = Math.max(1, counts[band]);
    return [sums[band][0] / n, sums[band][1] / n, sums[band][2] / n];
  };
  const nearest = (band) => {
    if (counts[band] > 0) return average(band);
    for (let d = 1; d < 3; d++) {
      if (band - d >= 0 && counts[band - d] > 0) return average(band - d);
      if (band + d < 3 && counts[band + d] > 0) return average(band + d);
    }
    return [0, 0, 0];
  };
  const bands = { top: nearest(0), horizon: nearest(1), bottom: nearest(2), width, height };
  for (const key of ["top", "horizon", "bottom"]) {
    if (!bands[key].every((v) => Number.isFinite(v))) errs.data("non-finite radiance value");
  }
  return bands;
}

// Resolve a Render node's sky_hdr value to the URL the browser fetches.
export function hdrUrlFor(path) {
  const text = String(path || "").trim();
  if (!text) return "";
  if (/^(https?:|data:|blob:)/i.test(text)) return text;
  if (text.startsWith("hdr/")) return text;
  return "hdr/" + encodeURIComponent(text.replace(/\\/g, "/").split("/").pop());
}

// Parse a complete byte array. Kept for callers that already hold the file.
export function parseSkyHdr(bytes, path) {
  const errs = makeErrors(path);
  let offset = 0;
  const source = {
    async line() {
      let out = [];
      for (;;) {
        if (offset >= bytes.length) {
          if (out.length === 0) return null;
          throw errs.format("unterminated HDR header");
        }
        const b = bytes[offset++];
        if (b === 10) return new TextDecoder("utf-8").decode(new Uint8Array(out)).replace(/\r$/, "");
        out.push(b);
        if (out.length > 4096) throw errs.format("HDR header line is too long");
      }
    },
    async exact(n, what = "scanline") {
      if (offset + n > bytes.length) errs.data(`truncated ${what}`);
      const out = bytes.subarray(offset, offset + n);
      offset += n;
      return out;
    },
    async byte(what = "scanline") {
      if (offset >= bytes.length) return null;
      return bytes[offset++];
    },
  };
  return parseHeader(source, errs).then(({ width, height }) => collectBands(source, width, height, errs));
}

// Stream a Radiance HDR body (for example `response.body` from fetch). The
// parser pulls chunks only as scanlines need them and stops at the last pixel.
export async function parseSkyHdrStream(body, path) {
  const errs = makeErrors(path);
  let reader;
  let cleanup = async () => {};
  if (body && typeof body.getReader === "function") {
    const streamReader = body.getReader();
    reader = { read: () => streamReader.read() };
    cleanup = async () => {
      try { await streamReader.cancel(); } catch {}
      try { streamReader.releaseLock(); } catch {}
    };
  } else if (body && typeof body[Symbol.asyncIterator] === "function") {
    const iterator = body[Symbol.asyncIterator]();
    reader = {
      read: async () => {
        const step = await iterator.next();
        return { value: step.value, done: Boolean(step.done) };
      },
    };
    cleanup = async () => {
      if (typeof iterator.return === "function") await iterator.return();
    };
  } else {
    throw new Error(`sky HDR stream for ${path} is not readable`);
  }
  const source = new ChunkReader(reader, errs);
  try {
    const { width, height } = await parseHeader(source, errs);
    const bands = await collectBands(source, width, height, errs);
    return { bands, pulls: source.pulls, bytesPulled: source.bytesPulled };
  } finally {
    // Release the stream on success and on failure so an invalid header does
    // not leave the response locked or the rest of the body uncancelled. A
    // cleanup failure does not replace the parse error.
    try { await cleanup(); } catch {}
  }
}
