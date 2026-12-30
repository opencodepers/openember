// The effective viewport camera for OpenEmber Web.
//
// The renderer and the viewport gizmos both project with this one camera, so
// the effective field of view, lens zoom and orbit roll line up with the
// volume. No fixed 42-degree projection lives in the gizmo code.

/** Default viewport field of view, in degrees, when no camera sets one. */
export const DEFAULT_FOV_DEGREES = 42;

/** Half angle tangent of a field of view in degrees. */
export function tanHalfFov(fovDegrees) {
  const fov = Math.min(150, Math.max(2, Number(fovDegrees) || DEFAULT_FOV_DEGREES));
  return Math.tan((fov * Math.PI) / 360);
}

/**
 * Field of view in degrees of a Camera node lens, matching
 * `CameraParams::fov_degrees` on the desktop: focal length and sensor in
 * millimetres, clamped to 2..150 degrees.
 */
export function lensFov(focalLength, sensor) {
  const focal = Math.max(1, Number(focalLength) || 50);
  const width = Math.max(1, Number(sensor) || 36);
  const half = Math.atan(width / (2 * focal));
  return Math.min(150, Math.max(2, (2 * half * 180) / Math.PI));
}

/**
 * Eye distance multiplier of a Camera node lens, matching
 * `CameraParams::distance_scale` on the desktop: the 42 degree viewport's
 * framing is kept while the lens gets longer or shorter.
 */
export function lensDistanceScale(fovDegrees) {
  const fov = Math.min(150, Math.max(2, Number(fovDegrees) || DEFAULT_FOV_DEGREES));
  const base = Math.tan((21 * Math.PI) / 180);
  const half = Math.tan((fov * Math.PI) / 360);
  return Math.min(20, Math.max(0.05, base / Math.max(1e-4, half)));
}

/**
 * Resolves the lens a frame looks through. Precedence matches the desktop
 * viewport: a keyed `camera.fov` wins, then an enabled Camera node lens, then
 * the project's stored render FOV, then the 42 degree default. An enabled
 * Camera node also scales the eye distance; roll comes from the camera state.
 */
export function cameraLens(base, node, keyedFov) {
  const camera = base || {};
  const enabled = Boolean(node && node.enabled !== false);
  const nodeFov = enabled ? lensFov(node.focal_length, node.sensor) : null;
  const keyed = Number(keyedFov);
  const stored = Number(camera.fov);
  const fov = Number.isFinite(keyed) && keyed > 0
    ? Math.min(150, Math.max(2, keyed))
    : nodeFov !== null
      ? nodeFov
      : Number.isFinite(stored) && stored > 0
        ? Math.min(150, Math.max(2, stored))
        : DEFAULT_FOV_DEGREES;
  const baseLens = Number(camera.lensZoom) > 0 ? Number(camera.lensZoom) : 1;
  const lensZoom = baseLens * (nodeFov !== null ? lensDistanceScale(nodeFov) : 1);
  const roll = Number.isFinite(Number(camera.roll)) ? Number(camera.roll) : 0;
  return { ...camera, fov, roll, lensZoom };
}

function normalize(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
}
function cross(a, b) {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}
function dot(a, b) {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

/**
 * Resolves the effective camera for one frame.
 * camera: { yaw, pitch, zoom, fov (degrees), roll (radians), lensZoom }.
 * lensZoom multiplies the eye distance (a lens distance scale, not the
 * focal-length zoom the user drives with the wheel).
 */
export function effectiveCamera(camera, width, height) {
  const yaw = Number(camera?.yaw) || 0;
  const pitch = Number(camera?.pitch) || 0;
  const zoom = Math.max(0.2, Number(camera?.zoom) || 1);
  const lensZoom = Math.max(0.1, Number(camera?.lensZoom) || 1);
  const roll = Number.isFinite(Number(camera?.roll)) ? Number(camera.roll) : 0;
  const fov = Math.min(150, Math.max(2, Number(camera?.fov) || DEFAULT_FOV_DEGREES));
  const dist = 2.95 * lensZoom / zoom;
  // The orbit looks at the box centre, dropped slightly so emitters that sit
  // on the floor of the box are framed with room above them, as in the
  // desktop previews.
  const target = [0, -0.22, 0];
  const cp = Math.cos(pitch);
  const rawEye = [
    target[0] + dist * Math.sin(yaw) * cp,
    target[1] + dist * Math.sin(pitch),
    target[2] + dist * Math.cos(yaw) * cp,
  ];
  const fwd = normalize([target[0] - rawEye[0], target[1] - rawEye[1], target[2] - rawEye[2]]);
  let right = normalize(cross(fwd, [0, 1, 0]));
  let up = cross(right, fwd);
  if (roll) {
    // Roll turns the camera basis about its forward axis, the same way the
    // desktop renderer applies Mat4::from_rotation_z(roll) to the view.
    const c = Math.cos(roll);
    const s = Math.sin(roll);
    const r = [right[0] * c - up[0] * s, right[1] * c - up[1] * s, right[2] * c - up[2] * s];
    const u = [right[0] * s + up[0] * c, right[1] * s + up[1] * c, right[2] * s + up[2] * c];
    right = r;
    up = u;
  }
  return {
    eye: rawEye,
    target,
    fwd,
    right,
    up,
    fov,
    roll,
    lensZoom,
    f: 1 / tanHalfFov(fov),
    aspect: Math.max(0.01, width / Math.max(1, height)),
  };
}

/** Projects a world point with an effective camera; null when behind or far off. */
export function projectPoint(point, cam, width, height) {
  const d = [point[0] - cam.eye[0], point[1] - cam.eye[1], point[2] - cam.eye[2]];
  const cz = dot(d, cam.fwd);
  if (!(cz > 0.02)) return null;
  const x = ((dot(d, cam.right) * cam.f) / cam.aspect / cz) * 0.5 + 0.5;
  const y = 0.5 - ((dot(d, cam.up) * cam.f) / cz) * 0.5;
  if (!Number.isFinite(x) || !Number.isFinite(y) || Math.abs(x) > 100 || Math.abs(y) > 100) return null;
  return { x: x * width, y: y * height };
}

/** Ray direction through a canvas point (client coordinates relative to rect). */
export function rayDirection(cam, x, y, width, height) {
  const nx = (x / Math.max(1, width)) * 2 - 1;
  const ny = 1 - (y / Math.max(1, height)) * 2;
  const dir = [
    cam.fwd[0] + cam.right[0] * nx * cam.aspect / cam.f + cam.up[0] * ny / cam.f,
    cam.fwd[1] + cam.right[1] * nx * cam.aspect / cam.f + cam.up[1] * ny / cam.f,
    cam.fwd[2] + cam.right[2] * nx * cam.aspect / cam.f + cam.up[2] * ny / cam.f,
  ];
  return normalize(dir);
}
