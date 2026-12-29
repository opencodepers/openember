// Checks that the web gizmo projection uses the renderer's effective camera:
// field of view, roll and lens zoom. Run with `node web/scripts/check-camera.mjs`.
import { effectiveCamera, projectPoint } from "../src/camera.js";

let failures = 0;
function check(name, ok, detail = "") {
  if (ok) {
    console.log(`ok ${name}`);
  } else {
    failures += 1;
    console.error(`FAIL ${name}${detail ? ": " + detail : ""}`);
  }
}
function close(a, b, eps = 0.01) {
  return Math.abs(a - b) <= eps;
}
function projectWithFov(point, cam, width, height, fov) {
  const aspect = width / height;
  const d = [point[0] - cam.eye[0], point[1] - cam.eye[1], point[2] - cam.eye[2]];
  const dot = (u, v) => u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
  const cz = dot(d, cam.fwd);
  const f = 1 / Math.tan((fov * Math.PI) / 360);
  const x = ((dot(d, cam.right) * f) / aspect / cz) * 0.5 + 0.5;
  const y = 0.5 - ((dot(d, cam.up) * f) / cz) * 0.5;
  return { x: x * width, y: y * height };
}

const w = 640;
const h = 360;
const point = [0.42, 0.0, 0.0];
const base = { yaw: 0.7, pitch: 0.35, zoom: 1.0 };

// 60 degree field of view matches an explicit 60 degree projection.
const wide = effectiveCamera({ ...base, fov: 60 }, w, h);
const at = projectPoint(point, wide, w, h);
const explicit = projectWithFov(point, wide, w, h, 60);
check("ring point projects with 60 degree field of view", at && close(at.x, explicit.x) && close(at.y, explicit.y), JSON.stringify({ at, explicit }));
const narrow = effectiveCamera({ ...base, fov: 42 }, w, h);
const old = projectPoint(point, narrow, w, h);
check("60 degree view differs from the old fixed 42 degree camera", at && old && Math.hypot(at.x - old.x, at.y - old.y) > 1, JSON.stringify({ at, old }));

// Lens zoom moves the projected point.
const lens = effectiveCamera({ ...base, lensZoom: 1.6 }, w, h);
const zoomed = projectPoint(point, lens, w, h);
const plain = projectPoint(point, effectiveCamera(base, w, h), w, h);
check("lens zoom moves the projected point", zoomed && plain && Math.hypot(zoomed.x - plain.x, zoomed.y - plain.y) > 1, JSON.stringify({ zoomed, plain }));

// Roll turns the projected point about the view axis.
const rolled = effectiveCamera({ ...base, roll: Math.PI / 2 }, w, h);
const turned = projectPoint(point, rolled, w, h);
check("roll turns the projected point", turned && plain && Math.hypot(turned.x - plain.x, turned.y - plain.y) > 1, JSON.stringify({ turned, plain }));
check("rolled camera uses the same field of view", close(rolled.fov, 42));

// The renderer and the gizmo get the same camera object from the same inputs.
const a = effectiveCamera({ ...base, fov: 60, roll: 0.3, lensZoom: 1.2 }, w, h);
const b = effectiveCamera({ ...base, fov: 60, roll: 0.3, lensZoom: 1.2 }, w, h);
check("effective camera is deterministic", JSON.stringify(a) === JSON.stringify(b));

if (failures) {
  console.error(`${failures} camera check(s) failed`);
  process.exit(1);
}
console.log("camera checks passed");
