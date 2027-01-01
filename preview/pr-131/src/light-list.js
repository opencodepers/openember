// Web volumetric light list for the desktop light node kinds (v0.69.0 item 7).
//
// Desktop `scene_map::scene_of` reads VolumeLight, PointLight, SpotLight,
// DirectionalLight and Ambient nodes wired into the Render node. The web
// renderer has one volumetric light shader (`volumeLightAt` in renderer.js), so
// this module maps the desktop kinds it can represent into that packed light
// block and records a clear skipped reason for the ones it cannot:
//
// - VolumeLight: point or directional, same fields as desktop.
// - PointLight: point beam at the desktop position/colour/intensity; reach is
//   the desktop LookLight radius (radius * clamp(2 / falloff, 0.25, 4)).
// - SpotLight: point beam at the desktop position/colour/intensity with the
//   desktop target or azimuth/elevation direction and cone half angle; reach
//   is the distance to the target (at least 0.5 m).
// - DirectionalLight: directional beam along the desktop direction() vector.
// - Ambient: uniform fill, not a beam; listed with a skipped reason. The
//   Render ambient_light row still drives the web ambient term.
//
// Packing stops at four lights (WEB_VOLUME_LIGHT_LIMIT) with four density
// shadow taps each, the same four-light shader limit as v0.60.0/v0.65.0.
// Order follows the project graph node order, which is how the web light list
// has ordered VolumeLight nodes since v0.60.0.

export const WEB_VOLUME_LIGHT_LIMIT = 4;

export const LIGHT_NODE_TYPES = ["volume_light", "point_light", "spot_light", "directional_light", "ambient"];

export const LIGHT_TYPE_LABELS = {
  volume_light: "Volumetric Light",
  point_light: "Point Light",
  spot_light: "Spot Light",
  directional_light: "Directional Light",
  ambient: "Ambient",
};

export const LIGHT_SKIP_REASONS = {
  ambient: "ambient light is uniform fill, not a volumetric beam",
  limit: "four-light limit reached",
};

const num = (v, fallback) => {
  const n = Number(v);
  return Number.isFinite(n) ? n : fallback;
};

const arr3 = (v, fallback) => (
  Array.isArray(v) && v.length >= 3 && v.slice(0, 3).every((x) => Number.isFinite(Number(x)))
    ? v.slice(0, 3).map(Number)
    : fallback.slice()
);

const unit = (v, fallback) => {
  const [x, y, z] = arr3(v, fallback);
  const length = Math.hypot(x, y, z);
  return length < 1.0e-5 ? fallback.slice() : [x / length, y / length, z / length];
};

export function isLightNode(node) {
  return Boolean(node) && LIGHT_NODE_TYPES.includes(String(node.type));
}

export function webLightNodes(graph) {
  return (graph?.nodes || []).filter(isLightNode);
}

export function lightIntensity(node) {
  if (!node) return 0;
  if (node.type === "point_light") return num(node.intensity, 1.2);
  if (node.type === "spot_light") return num(node.intensity, 2.0);
  if (node.type === "directional_light") return num(node.intensity, 1.05);
  if (node.type === "ambient") return num(node.intensity, 0.14);
  return num(node.intensity, 2.5);
}

// True when the node itself is enabled with a positive intensity. The Render
// Settings switch is a separate per-node off map handled by webLightPlan.
export function lightIsOn(node) {
  if (!node) return false;
  if (node.enabled === false) return false;
  if (node.type === "spot_light" && node.active === false) return false;
  return lightIntensity(node) > 0;
}

// Same formula as openember_graph::SpotLightParams::direction.
export function spotLightDirection(node) {
  if (Number(node?.direction_mode) === 1) {
    const azimuth = (num(node.azimuth, -45.0) * Math.PI) / 180;
    const elevation = (Math.max(-89, Math.min(89, num(node.elevation, 45.0))) * Math.PI) / 180;
    const horizontal = Math.cos(elevation);
    return [Math.sin(azimuth) * horizontal, Math.sin(elevation), Math.cos(azimuth) * horizontal];
  }
  const position = arr3(node?.position, [0.9, 0.9, 0.9]);
  const target = arr3(node?.target, [0.0, 0.0, 0.0]);
  return unit([target[0] - position[0], target[1] - position[1], target[2] - position[2]], [0, -1, 0]);
}

// Same formula as openember_graph::DirectionalLightParams::direction (the
// direction the light travels, as a unit vector).
export function directionalLightDirection(node) {
  const azimuth = (num(node?.azimuth, -52.0) * Math.PI) / 180;
  const elevation = (Math.max(-90, Math.min(90, num(node?.elevation, 55.0))) * Math.PI) / 180;
  const horizontal = Math.cos(elevation);
  return unit([Math.sin(azimuth) * horizontal, Math.sin(elevation), Math.cos(azimuth) * horizontal], [0, -1, 0]);
}

// One packed light entry matching renderer.js uVolLightPos/Dir/Col/Shape.
export function packedLight(node) {
  const type = String(node?.type || "");
  if (type === "point_light") {
    const position = arr3(node.position, [0.45, -0.30, 0.35]);
    const radius = Math.max(0, num(node.radius, 0.55));
    const tightness = Math.max(0.25, Math.min(4.0, 2.0 / Math.max(0.2, num(node.falloff, 2.0))));
    return {
      id: node.id,
      type,
      directional: false,
      position,
      direction: [0, -1, 0],
      intensity: Math.max(0, lightIntensity(node)),
      color: arr3(node.color, [1.0, 0.78, 0.52]),
      falloff: Math.max(1.0e-3, radius * tightness),
      angle: 0,
      shadowDensity: 1.0,
    };
  }
  if (type === "spot_light") {
    const position = arr3(node.position, [0.9, 0.9, 0.9]);
    const target = arr3(node.target, [0.0, 0.0, 0.0]);
    const reach = Math.max(0.5, Math.hypot(target[0] - position[0], target[1] - position[1], target[2] - position[2]));
    return {
      id: node.id,
      type,
      directional: false,
      position,
      direction: spotLightDirection(node),
      intensity: Math.max(0, lightIntensity(node)),
      color: arr3(node.color, [1.0, 0.82, 0.58]),
      falloff: reach,
      angle: Math.max(0, Math.min(89, num(node.cone_angle, 28.0))),
      shadowDensity: 1.0,
    };
  }
  if (type === "directional_light") {
    return {
      id: node.id,
      type,
      directional: true,
      position: [0, 0, 0],
      direction: directionalLightDirection(node),
      intensity: Math.max(0, lightIntensity(node)),
      color: arr3(node.color, [1.0, 0.96, 0.90]),
      falloff: 2.0,
      angle: 0,
      shadowDensity: 1.0,
    };
  }
  const kind = String(node?.kind || "point");
  return {
    id: node.id,
    type: "volume_light",
    directional: kind === "directional",
    position: arr3(node?.position, [0, 0.1, 0]),
    direction: unit(node?.direction, [0.35, -1, 0.2]),
    intensity: Math.max(0, lightIntensity(node)),
    color: arr3(node?.color, [1.0, 0.72, 0.42]),
    falloff: Math.max(1.0e-3, num(node?.falloff, 2.0)),
    angle: Math.max(0, Math.min(89, num(node?.angle, 0))),
    shadowDensity: Math.max(0, Math.min(4, num(node?.shadow_density, 1.0))),
  };
}

// Packed lights plus the count and skipped reasons the Render Settings list
// shows. `off` is the saved state.web.volumeLightsOff map keyed by node id.
export function webLightPlan(graph, off = {}) {
  const lightNodes = webLightNodes(graph);
  const packed = [];
  const skippedReasons = [];
  let skipped = 0;
  let totalOn = 0;
  for (const node of lightNodes) {
    if (!lightIsOn(node) || off?.[node.id] === true) continue;
    if (node.type === "ambient") {
      skippedReasons.push({ id: node.id, type: node.type, name: node.name || "", reason: "ambient", message: LIGHT_SKIP_REASONS.ambient });
      continue;
    }
    totalOn += 1;
    if (packed.length >= WEB_VOLUME_LIGHT_LIMIT) {
      skipped += 1;
      skippedReasons.push({ id: node.id, type: node.type, name: node.name || "", reason: "limit", message: LIGHT_SKIP_REASONS.limit });
      continue;
    }
    packed.push(packedLight(node));
  }
  return { lightNodes, packed, skipped, skippedReasons, totalOn, limit: WEB_VOLUME_LIGHT_LIMIT };
}
