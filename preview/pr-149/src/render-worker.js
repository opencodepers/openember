// Web Worker for the OpenEmber viewport renderer.
//
// Owns an OffscreenCanvas with the WebGL volume renderer so uploads, shader
// draws, post-processing (bloom and temporal accumulation) and the sprite pass
// stay off the page's main thread. Each render returns an ImageBitmap that the
// page draws onto its visible 2D canvas; probes, exports and MediaRecorder then
// use that canvas exactly as they did with the main-thread renderer.
//
// Messages in:  { id, cmd, args }
//   init { forceGL1, w, h }, resize { w, h }, upload { fields },
//   render { camera, look, view, steps, shadowSteps, time, sprites, toneMap },
//   resetHistory, clearVolume
// Messages out: { id, ok, ... } or { id, ok: false, error }

import { VolumeRenderer } from "./renderer.js";

let renderer = null;
let canvas = null;

function post(id, data, transfer = []) {
  self.postMessage({ id, ok: true, ...data }, transfer);
}

function info() {
  const gl = renderer.gl;
  return {
    api: renderer.api,
    software: renderer.software,
    gpuName: renderer.gpuName,
    floatFormat: renderer.floatFormat || "",
    postFormat: renderer.postFormat === gl.RGBA16F ? "rgba16f" : "rgba8",
    limits: renderer.deviceLimits(),
  };
}

self.onmessage = async (ev) => {
  const { id, cmd, args = {} } = ev.data || {};
  try {
    if (cmd === "init") {
      canvas = new OffscreenCanvas(Math.max(2, Number(args.w) || 2), Math.max(2, Number(args.h) || 2));
      renderer = new VolumeRenderer(canvas, { forceGL1: Boolean(args.forceGL1) });
      post(id, info());
      return;
    }
    if (!renderer) throw new Error("the render worker is not loaded yet");
    if (cmd === "resize") {
      renderer.resize(Number(args.w) || 2, Number(args.h) || 2);
      post(id, { width: canvas.width, height: canvas.height });
    } else if (cmd === "upload") {
      renderer.upload(args.fields);
      post(id, info());
    } else if (cmd === "render") {
      renderer.render(args);
      // Prefer transferring the WebGL buffer; createImageBitmap is the safe
      // fallback if a browser refuses transferToImageBitmap on a GL context.
      let bitmap;
      try {
        bitmap = canvas.transferToImageBitmap();
      } catch (err) {
        bitmap = await createImageBitmap(canvas);
      }
      post(id, {
        bitmap,
        lastPost: renderer.lastPost,
        shadowBuildMs: renderer.shadowBuildMsThisFrame || 0,
        floatFormat: renderer.floatFormat || "",
        postFormat: renderer.postFormat === renderer.gl.RGBA16F ? "rgba16f" : "rgba8",
      }, [bitmap]);
    } else if (cmd === "resetHistory") {
      renderer.resetHistory();
      post(id, {});
    } else if (cmd === "clearVolume") {
      renderer.clearVolume();
      post(id, {});
    } else {
      throw new Error(`unknown render worker command: ${cmd}`);
    }
  } catch (err) {
    self.postMessage({ id, ok: false, error: String((err && err.message) || err) });
  }
};
