// Page-side client for the OffscreenCanvas render worker (render-worker.js).
//
// Exposes the same small surface as VolumeRenderer (api, software, gpuName,
// floatFormat, postFormat, lastPost, deviceLimits, resize, upload, render,
// resetHistory, clearVolume) with async methods. The worker draws into an
// OffscreenCanvas and returns an ImageBitmap; this client draws that bitmap
// onto the visible 2D canvas. The main-thread VolumeRenderer fallback stays in
// app.js for browsers without OffscreenCanvas (or `?offscreen=0`).

// Draw the projected OBJ mesh overlay (app.js meshOverlayFor): line segments
// first (wireframe), then shaded triangles, matching desktop mesh_gizmo.rs.
function drawMeshOverlay(ctx, overlay) {
  if (!ctx || !overlay) return;
  const lines = overlay.lines;
  const tris = overlay.tris;
  // Build CSS colours from the node's mesh colour numbers (no colour literal
  // lives here); alpha is set with globalAlpha so the same hex paint works.
  const hex2 = (v) => Math.round(Math.max(0, Math.min(1, v)) * 255).toString(16).padStart(2, "0");
  const paint = (a, i) => ({ fill: "#" + hex2(a[i + 2]) + hex2(a[i + 3]) + hex2(a[i + 4]), alpha: Math.max(0, Math.min(1, a[i + 5])) });
  ctx.save();
  if (lines && lines.length >= 12) {
    ctx.lineWidth = 1;
    for (let i = 0; i + 11 < lines.length; i += 12) {
      const c = paint(lines, i);
      ctx.globalAlpha = c.alpha;
      ctx.strokeStyle = c.fill;
      ctx.beginPath();
      ctx.moveTo(lines[i], lines[i + 1]);
      ctx.lineTo(lines[i + 6], lines[i + 7]);
      ctx.stroke();
    }
  }
  if (tris && tris.length >= 18) {
    for (let i = 0; i + 17 < tris.length; i += 18) {
      const c = paint(tris, i);
      ctx.globalAlpha = c.alpha;
      ctx.fillStyle = c.fill;
      ctx.beginPath();
      ctx.moveTo(tris[i], tris[i + 1]);
      ctx.lineTo(tris[i + 6], tris[i + 7]);
      ctx.lineTo(tris[i + 12], tris[i + 13]);
      ctx.closePath();
      ctx.fill();
    }
  }
  ctx.restore();
}

export class WorkerRenderer {
  constructor(canvas) {
    this.canvas = canvas;
    this.mode = "worker";
    this.api = "";
    this.software = false;
    this.gpuName = "";
    this.floatFormat = "";
    this.postFormat = "";
    this.lastPost = { bloom: false, temporal: false, hdrFormat: "", historyWeight: 0 };
    this.ctx = null;
    this._limits = { maxTexture: 2048, deviceMemoryGb: null };
    this._nextId = 1;
    this._renderSeq = 0;
    this._pending = new Map();
    this._failed = null;
    this.worker = new Worker(new URL("./render-worker.js", import.meta.url), { type: "module" });
    this.worker.onmessage = (ev) => {
      const m = ev.data || {};
      const p = this._pending.get(m.id);
      if (!p) return;
      this._pending.delete(m.id);
      if (m.ok) p.resolve(m);
      else p.reject(new Error(m.error || "the render worker rejected the call"));
    };
    this.worker.onerror = (ev) => {
      this._failed = (ev && ev.message) || "the render worker failed";
      for (const p of this._pending.values()) p.reject(new Error(this._failed));
      this._pending.clear();
    };
    this.worker.onmessageerror = () => {
      this._failed = "the render worker sent a message that could not be read";
    };
  }

  _call(cmd, args = {}) {
    if (this._failed) return Promise.reject(new Error(this._failed));
    return new Promise((resolve, reject) => {
      const id = this._nextId++;
      this._pending.set(id, { resolve, reject });
      this.worker.postMessage({ id, cmd, args });
    });
  }

  async init({ forceGL1 = false, w = 2, h = 2 } = {}) {
    const info = await this._call("init", { forceGL1, w, h });
    if (!info.api) throw new Error("the render worker did not report a WebGL context");
    // Only after the worker has a working GL context do we take the 2D context
    // on the visible canvas; a failed worker leaves it free for the fallback.
    const ctx = this.canvas.getContext("2d", { alpha: false });
    if (!ctx) throw new Error("the visible canvas has no 2D context for worker draw");
    this.ctx = ctx;
    this.api = info.api;
    this.software = Boolean(info.software);
    this.gpuName = info.gpuName || "";
    this.floatFormat = info.floatFormat || "";
    this.postFormat = info.postFormat || "";
    if (info.limits) this._limits = info.limits;
    return this;
  }

  deviceLimits() {
    return this._limits;
  }

  resize(width, height) {
    const w = Math.max(2, Math.round(width));
    const h = Math.max(2, Math.round(height));
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }
    const pending = this._call("resize", { w, h });
    pending.catch(() => { /* drawNow reports render worker errors */ });
    return pending;
  }

  async upload(fields) {
    const info = await this._call("upload", { fields });
    this.floatFormat = info.floatFormat || this.floatFormat;
    this.postFormat = info.postFormat || this.postFormat;
  }

  async render(opts) {
    // Only the newest render may paint the visible canvas; an older reply
    // that lands after a Reset or a newer draw is closed instead of drawn.
    const seq = ++this._renderSeq;
    // The imported-mesh overlay is drawn on the visible 2D canvas after the
    // worker bitmap; do not send its vertex buffers to the render worker.
    const { meshOverlay, ...workerLook } = opts.look || {};
    const m = await this._call("render", { ...opts, look: workerLook });
    const w = this.canvas.width;
    const h = this.canvas.height;
    if (m.bitmap) {
      if (seq === this._renderSeq) {
        this.ctx.drawImage(m.bitmap, 0, 0, w, h);
        drawMeshOverlay(this.ctx, meshOverlay);
      }
      if (typeof m.bitmap.close === "function") m.bitmap.close();
    }
    if (m.lastPost) this.lastPost = m.lastPost;
    this.shadowBuildMsThisFrame = m.shadowBuildMs || 0;
    this.floatFormat = m.floatFormat || this.floatFormat;
    this.postFormat = m.postFormat || this.postFormat;
  }

  resetHistory() {
    const pending = this._call("resetHistory");
    pending.catch(() => { /* drawNow reports render worker errors */ });
    return pending;
  }

  clearVolume() {
    this._renderSeq++;
    const pending = this._call("clearVolume");
    pending.catch(() => { /* drawNow reports render worker errors */ });
    return pending;
  }

  close() {
    try { this.worker.terminate(); } catch (err) { /* ignore */ }
  }
}
