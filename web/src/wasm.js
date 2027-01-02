// Loader for the OpenEmber WebAssembly solver (crates/openember-web).
//
// The module is plain Rust compiled to wasm32-unknown-unknown with no imports:
// the engine lives in the module, project JSON goes in through a shared input
// buffer, and field addresses come back as numbers the page wraps in typed
// array views over the module's memory. Views are made fresh after every call
// because a growing memory detaches old ArrayBuffers.

export async function loadEngine(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`could not load the solver (${response.status} ${response.statusText})`);
  const bytes = await response.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const ex = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const memory = () => ex.memory.buffer;

  function writeInput(text) {
    const data = encoder.encode(text);
    const ptr = ex.oe_input_ptr(data.length);
    new Uint8Array(memory(), ptr, data.length).set(data);
    return data.length;
  }

  function message() {
    const len = ex.oe_message_len();
    if (!len) return "";
    return decoder.decode(new Uint8Array(memory(), ex.oe_message_ptr(), len));
  }

  function output() {
    return decoder.decode(new Uint8Array(memory(), ex.oe_output_ptr(), ex.oe_output_len()));
  }

  function call(code) {
    if (code !== 0) throw new Error(message() || "the solver rejected the call");
  }

  function vdbUnitScale(value) {
    const scale = Number(value);
    if (!Number.isFinite(scale) || scale <= 0) {
      throw new Error("VDB unit scale must be a positive number of metres per VDB unit");
    }
    return scale;
  }

  function vdbUpAxisZ(value) {
    const axis = String(value).trim().toLowerCase();
    if (axis === "z" || axis === "z-up" || axis === "zup") return true;
    if (axis === "y" || axis === "y-up" || axis === "yup") return false;
    throw new Error("VDB up axis must be y or z");
  }

  function seedDomainIndex(value) {
    const index = value === undefined || value === null ? 0 : Number(value);
    if (!Number.isFinite(index) || !Number.isInteger(index) || index < 0 || index > 255) {
      throw new Error(`seed domain ${value} must be an integer from 0 to 255`);
    }
    return index;
  }

  return {
    exports: ex,
    wasmBytes: bytes.byteLength,

    /** Version string compiled into the WASM bridge (same workspace version). */
    bridgeVersion() {
      return decoder.decode(new Uint8Array(memory(), ex.oe_bridge_version_ptr(), ex.oe_bridge_version_len()));
    },

    /** New built-in plume project; returns canonical project JSON. */
    newProject(name) {
      call(ex.oe_new_project(writeInput(name), 0));
      return output();
    },

    /** Validates project JSON with the repo's project reader; returns canonical JSON. */
    normalizeProject(json) {
      call(ex.oe_normalize_project(writeInput(json)));
      return output();
    },

    /** Parses a project and starts a fresh run at `resolution` cells per axis. */
    loadProject(json, resolution) {
      call(ex.oe_load_project(writeInput(json), resolution));
    },

    /** Recompiles a changed project, keeping the running fields when the grid size matches. */
    updateProject(json) {
      call(ex.oe_update_project(writeInput(json)));
    },

    setResolution(resolution) {
      call(ex.oe_set_resolution(resolution));
    },

    /** Device limits reported by the page: WebGL max 3D texture and memory ceiling. */
    setLimits(maxTexture, memoryBytes) {
      call(ex.oe_set_limits(maxTexture >>> 0, memoryBytes >>> 0));
    },
    memoryLimit: () => ex.oe_memory_limit() >>> 0,
    maxTextureLimit: () => ex.oe_max_texture_limit() >>> 0,
    gridBytes: (resolution) => ex.oe_grid_bytes(resolution >>> 0) >>> 0,

    reset() {
      call(ex.oe_reset());
    },

    step(frames = 1) {
      call(ex.oe_step(frames));
    },

    /** CPU particle sprites at `time` seconds: 11 f32 per sprite (see openember-web). */
    sprites(time) {
      const count = ex.oe_sprites(time);
      const n = ex.oe_sprites_len();
      const data = n > 0 ? new Float32Array(memory(), ex.oe_sprites_ptr(), n).slice() : new Float32Array(0);
      return { count, data };
    },

    /** Particle stream at `frame`: JSON when format is 0 or "json", CSV when 1 or "csv". */
    particlesExport(frame, format = "json", full = true, spawnPerFrame = false, spawnLow = 0, spawnHigh = 60) {
      const fmt = format === "csv" || format === 1 ? 1 : 0;
      if (ex.oe_particles_export_range) {
        call(ex.oe_particles_export_range(Number(frame) >>> 0, fmt, full ? 1 : 0, spawnPerFrame ? 1 : 0, Number(spawnLow) >>> 0, Number(spawnHigh) >>> 0));
      } else if (ex.oe_particles_export_spawn) {
        call(ex.oe_particles_export_spawn(Number(frame) >>> 0, fmt, full ? 1 : 0, spawnPerFrame ? 1 : 0));
      } else {
        call(ex.oe_particles_export(Number(frame) >>> 0, fmt, full ? 1 : 0));
      }
      return output();
    },

    /** Particle manifest JSON built by the shared Rust manifest type. */
    particleManifest(spec) {
      const request = encoder.encode(JSON.stringify(spec));
      const ptr = ex.oe_input_ptr(request.length);
      new Uint8Array(memory(), ptr, request.length).set(request);
      call(ex.oe_particle_manifest(request.length));
      return output();
    },

    /** Encodes the live volume as OpenVDB bytes (copy survives later calls).
     *  `options.unitScale` is metres per VDB unit, `options.upAxis` is "y" or "z",
     *  `options.fields` lists "density", "temperature", "fuel", "velocity" and "age",
     *  and `options.compression` is "none", "zip" or "blosc". */
    exportVdb(options = {}) {
      const scale = vdbUnitScale(options.unitScale === undefined ? 1 : options.unitScale);
      const z = vdbUpAxisZ(options.upAxis === undefined ? "y" : options.upAxis);
      const selected = Array.isArray(options.fields) ? options.fields : ["density", "temperature"];
      const bits = { density: 1, temperature: 2, fuel: 4, velocity: 8, age: 16 };
      let fieldBits = 0;
      for (const name of selected) {
        if (!(name in bits)) throw new Error(`unknown VDB grid ${name}`);
        fieldBits |= bits[name];
      }
      if (!fieldBits) throw new Error("select at least one VDB grid");
      const comp = String(options.compression || "none").toLowerCase();
      const compCode = { none: 0, zip: 1, blosc: 2 }[comp];
      if (compCode === undefined) throw new Error(`unknown VDB compression ${comp}`);
      if (typeof ex.oe_export_vdb_fields === "function") {
        call(ex.oe_export_vdb_fields(scale, z ? 1 : 0, fieldBits, compCode));
      } else {
        if (scale !== 1 || z || fieldBits !== 3 || compCode !== 0) {
          throw new Error("this solver module does not support VDB grid, compression or transform options; rebuild openember_web.wasm");
        }
        if (typeof ex.oe_export_vdb_transform === "function") call(ex.oe_export_vdb_transform(scale, z ? 1 : 0));
        else call(ex.oe_export_vdb());
      }
      const len = ex.oe_vdb_len();
      return new Uint8Array(memory(), ex.oe_vdb_ptr(), len).slice();
    },

    /** Decodes OpenVDB bytes into the live volume with the same scene unit scale
     *  and up axis the export uses. Rejects a non-finite or non-positive scale
     *  and any file whose scaled voxel size is not finite and positive. */
    importVdb(bytes, options = {}) {
      if (typeof ex.oe_import_vdb !== "function") throw new Error("this solver module does not support VDB import; rebuild openember_web.wasm");
      const unitScale = vdbUnitScale(options.unitScale === undefined ? 1 : options.unitScale);
      const z = vdbUpAxisZ(options.upAxis === undefined ? "y" : options.upAxis);
      const seedDomain = seedDomainIndex(options.seedDomain);
      const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
      const ptr = ex.oe_input_ptr(data.length);
      new Uint8Array(memory(), ptr, data.length).set(data);
      call(ex.oe_import_vdb(data.length, unitScale, z ? 1 : 0, seedDomain));
      return JSON.parse(output());
    },

    /** Parses OBJ bytes and seeds the owning domain (0-based `seedDomain`). */
    importMesh(bytes, options = {}) {
      if (typeof ex.oe_import_mesh !== "function") throw new Error("this solver module does not support mesh import; rebuild openember_web.wasm");
      const seedDomain = seedDomainIndex(options.seedDomain);
      const samples = Math.max(1, Math.min(200000, Math.round(Number(options.samples ?? 2000) || 2000)));
      const scale = Number(options.scale ?? 1);
      if (!Number.isFinite(scale) || scale <= 0) throw new Error(`mesh import: scale ${options.scale} must be finite and positive`);
      const offset = Array.isArray(options.offset) ? options.offset : [0, 0, 0];
      const ox = Number(offset[0] ?? 0), oy = Number(offset[1] ?? 0), oz = Number(offset[2] ?? 0);
      if (![ox, oy, oz].every(Number.isFinite)) throw new Error("mesh import: offset must be finite");
      const rotation = Array.isArray(options.rotation) ? options.rotation : [0, 0, 0];
      const rx = Number(rotation[0] ?? 0), ry = Number(rotation[1] ?? 0), rz = Number(rotation[2] ?? 0);
      if (![rx, ry, rz].every(Number.isFinite)) throw new Error("mesh import: rotation must be finite");
      const density = Number(options.density ?? 0.6);
      const temperature = Number(options.temperature ?? 0.0);
      const seed = Number(options.seed ?? 1) >>> 0;
      if (![density, temperature].every(Number.isFinite)) throw new Error("mesh import: density and temperature must be finite");
      const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
      const ptr = ex.oe_input_ptr(data.length);
      new Uint8Array(memory(), ptr, data.length).set(data);
      call(ex.oe_import_mesh(data.length, seedDomain, samples, scale, ox, oy, oz, density, temperature, seed, rx, ry, rz));
      return JSON.parse(output());
    },

    /** Per-domain density and temperature sums from the domain runtime. */
    domainStats() {
      const count = typeof ex.oe_domain_count === "function" ? ex.oe_domain_count() : 0;
      const out = [];
      for (let i = 0; i < count; i++) {
        out.push({
          index: i,
          resolution: typeof ex.oe_domain_resolution === "function" ? ex.oe_domain_resolution(i) : 0,
          densitySum: typeof ex.oe_domain_density_sum === "function" ? +Number(ex.oe_domain_density_sum(i)).toFixed(4) : 0,
          densityMax: typeof ex.oe_domain_density_max === "function" ? +Number(ex.oe_domain_density_max(i)).toFixed(4) : 0,
          temperatureSum: typeof ex.oe_domain_temperature_sum === "function" ? +Number(ex.oe_domain_temperature_sum(i)).toFixed(4) : 0,
        });
      }
      return out;
    },

    /** One sequence file name from the shared exporter's pattern tokens. */
    exportFrameName(pattern, name, frame, ext) {
      const request = encoder.encode(JSON.stringify({ pattern, name, frame: Number(frame) >>> 0, ext }));
      const ptr = ex.oe_input_ptr(request.length);
      new Uint8Array(memory(), ptr, request.length).set(request);
      call(ex.oe_export_frame_name(request.length));
      return output();
    },

    /** One sequence frame encoded by the shared exporter (0 PNG, 1 EXR). */
    exportSequenceFrame(width, height, format, bitDepth, data) {
      const bytes = data instanceof Uint8Array ? data : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
      const ptr = ex.oe_input_ptr(bytes.length);
      new Uint8Array(memory(), ptr, bytes.length).set(bytes);
      call(ex.oe_export_sequence_frame(width >>> 0, height >>> 0, format >>> 0, bitDepth >>> 0, bytes.length));
      const len = ex.oe_output_len();
      return new Uint8Array(memory(), ex.oe_output_ptr(), len).slice();
    },

    /** Manifest JSON built by the shared exporter's Manifest type. */
    exportSequenceManifest(spec) {
      const request = encoder.encode(JSON.stringify(spec));
      const ptr = ex.oe_input_ptr(request.length);
      new Uint8Array(memory(), ptr, request.length).set(request);
      call(ex.oe_export_sequence_manifest(request.length));
      return output();
    },

    /** Dynamic simulation domains of the loaded project's Simulation node. */
    domainCount: () => ex.oe_domain_count(),
    domainView: () => ex.oe_domain_view(),
    domainsStepped: () => ex.oe_domains_stepped(),
    domainOrder() {
      const n = ex.oe_domain_order_len();
      return n > 0 ? Array.from(new Uint32Array(memory(), ex.oe_domain_order_ptr(), n).slice()) : [];
    },
    /** 0 composite, 1..=count one domain, 255 boxes. */
    setDomainView(view) {
      call(ex.oe_domain_set_view(Number(view) || 0));
    },

    /** Evaluates a timeline path at `frame`; NaN when the path has no key. */
    timelineValue(path, frame) {
      return ex.oe_timeline_value(writeInput(String(path)), Number(frame) || 0);
    },

    /** Force nodes linked to the Simulation node that act on the volume. */
    volumeForces: () => ex.oe_volume_force_count(),
    forceCalls: () => ex.oe_force_calls(),

    res: () => ex.oe_res(),
    cells: () => ex.oe_cells(),
    frame: () => ex.oe_frame(),
    lastSubsteps: () => ex.oe_last_substeps(),

    /**
     * Packs the fields into RGBA buffers inside the module and returns views
     * over them; the renderer hands these straight to `texSubImage3D`. Read
     * them before the next engine call. The velocity alpha channel carries the
     * last projection pressure and `pressureScale` is its peak absolute value
     * (at least 1e-4), the divisor of the pressure AOV.
     */
    packed() {
      call(ex.oe_pack());
      const cells = ex.oe_cells();
      const buffer = memory();
      return {
        res: ex.oe_res(),
        cells,
        fields: new Float32Array(buffer, ex.oe_packed_fields_ptr(), cells * 4),
        velocity: new Float32Array(buffer, ex.oe_packed_velocity_ptr(), cells * 4),
        pressureScale: typeof ex.oe_pressure_scale === "function" ? ex.oe_pressure_scale() : 1.0e-4,
      };
    },

    /**
     * Copies the last projection's raw pressure field and its peak absolute
     * value for the WebGL 1 Pressure AOV. Call this before `fields()` so the
     * pack call cannot grow memory and detach an earlier view.
     */
    pressure() {
      call(ex.oe_pack());
      const cells = ex.oe_cells();
      const buffer = memory();
      const packed = cells > 0 ? new Float32Array(buffer, ex.oe_packed_velocity_ptr(), cells * 4) : null;
      const pressure = new Float32Array(cells);
      if (packed) for (let i = 0; i < cells; i++) pressure[i] = packed[i * 4 + 3];
      return {
        pressure,
        pressureScale: typeof ex.oe_pressure_scale === "function" ? ex.oe_pressure_scale() : 1.0e-4,
      };
    },

    /** Fresh typed-array views over the solver fields. Read them before the next call. */
    fields() {
      const cells = ex.oe_cells();
      const buffer = memory();
      return {
        res: ex.oe_res(),
        cells,
        density: new Float32Array(buffer, ex.oe_density_ptr(), cells),
        temperature: new Float32Array(buffer, ex.oe_temperature_ptr(), cells),
        velocity: new Float32Array(buffer, ex.oe_velocity_ptr(), cells * 3),
        fuel: new Float32Array(buffer, ex.oe_fuel_ptr(), cells),
        age: typeof ex.oe_age_ptr === "function" ? new Float32Array(buffer, ex.oe_age_ptr(), cells) : new Float32Array(cells),
      };
    },
  };
}
