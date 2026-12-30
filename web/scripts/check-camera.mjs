// Checks that the web gizmo projection uses the renderer's effective camera:
// field of view, roll and lens zoom. Run with `node web/scripts/check-camera.mjs`.
import { cameraLens, effectiveCamera, lensDistanceScale, lensFov, projectPoint } from "../src/camera.js";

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

// A Camera node lens sets the FOV and eye distance scale like the desktop:
// a 50 mm lens on a 36 mm sensor gives about 39.6 degrees and scale 1.
const lens50 = lensFov(50, 36);
check("50 mm lens on a 36 mm sensor is about 39.6 degrees", Math.abs(lens50 - 39.5978) < 0.01, String(lens50));
check("50 mm lens keeps the viewport framing near its own distance", close(lensDistanceScale(lens50), 1.0663, 0.001), String(lensDistanceScale(lens50)));
const lens100 = lensFov(100, 36);
check("longer lens narrows the field and moves the eye back", lens100 < lens50 && lensDistanceScale(lens100) > 1.5,
  JSON.stringify({ lens100, scale: lensDistanceScale(lens100) }));
const fromNode = cameraLens({ yaw: 0.7, pitch: 0.35, zoom: 1, roll: 0.2 }, { enabled: true, focal_length: 100, sensor: 36 }, NaN);
check("Camera node lens resolves the effective FOV and distance scale", close(fromNode.fov, lens100) && fromNode.roll === 0.2 && fromNode.lensZoom > 1.5,
  JSON.stringify(fromNode));
const keyed = cameraLens({ yaw: 0.7, pitch: 0.35, zoom: 1 }, { enabled: true, focal_length: 100, sensor: 36 }, 60);
check("keyed camera.fov wins over the Camera node lens and keeps its distance scale", keyed.fov === 60 && keyed.lensZoom > 1.5,
  JSON.stringify(keyed));
const disabled = cameraLens({ yaw: 0.7, pitch: 0.35, zoom: 1, fov: 27 }, { enabled: false, focal_length: 100, sensor: 36 }, NaN);
check("a disabled Camera node leaves the stored render FOV alone", disabled.fov === 27 && disabled.lensZoom === 1,
  JSON.stringify(disabled));
const stored = cameraLens({ yaw: 0.7, pitch: 0.35, zoom: 1, fov: 27, roll: -0.4 }, null, NaN);
check("render FOV and roll pass through with no Camera node", stored.fov === 27 && stored.roll === -0.4 && stored.lensZoom === 1,
  JSON.stringify(stored));
const nodeCam = effectiveCamera(fromNode, w, h);
const rolledNodeCam = effectiveCamera({ ...fromNode, roll: 0 }, w, h);
const nodePoint = projectPoint(point, nodeCam, w, h);
const rolledPoint = projectPoint(point, rolledNodeCam, w, h);
check("gizmo projection uses the Camera node FOV, distance scale and roll",
  nodePoint && rolledPoint && Math.hypot(nodePoint.x - rolledPoint.x, nodePoint.y - rolledPoint.y) > 1,
  JSON.stringify({ nodePoint, rolledPoint }));

if (failures) {
  console.error(`${failures} camera check(s) failed`);
  process.exit(1);
}
console.log("camera checks passed");
