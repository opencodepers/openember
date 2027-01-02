// Volume renderer for OpenEmber Web.
//
// WebGL 2 first: density, temperature, fuel and velocity are uploaded as
// floating-point 3D textures and raymarched in one fragment shader with
// emission, smoke absorption, a key-light shadow and the scene's tone map.
// WebGL 1 fallback: the same fields are packed into 2D atlases of 8-bit
// texels (one tile per z slice) and raymarched with the same shading model.
// No framework and no dependency: plain WebGL and GLSL.

import { effectiveCamera } from "./camera.js";

const WORLD = 2.16;
const HALF = WORLD / 2;

// Particle sprite pass (WebGL 2): camera-facing radial cards placed by the CPU
// puff flight in openember-graph. Each instance is 11 floats:
// [x, y, z, radius, opacity, blend, roundness, sharpness, r, g, b].
// Blend code: 0 translucent, 1 additive, 2 translucent additive.
const SPRITE_VS = `#version 300 es
precision highp float;
layout(location=0) in vec3 iCenter;
layout(location=1) in vec4 iGeo;
layout(location=2) in vec4 iColor;
uniform vec3 uRo;
uniform vec3 uRight;
uniform vec3 uUp;
uniform vec3 uFwd;
uniform float uTanHalf;
uniform float uAspect;
out vec2 vUv;
out vec3 vColor;
out vec4 vMeta;
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 2.0 - 1.0;
  vec3 p = iCenter + uRight * (c.x * iGeo.x) + uUp * (c.y * iGeo.x);
  vec3 d = p - uRo;
  float z = dot(d, uFwd);
  if (z < 0.05) {
    gl_Position = vec4(2.0, 2.0, 0.0, 1.0);
    return;
  }
  float x = dot(d, uRight) / (z * uTanHalf * uAspect);
  float y = dot(d, uUp) / (z * uTanHalf);
  gl_Position = vec4(x, y, 0.0, 1.0);
  vUv = c;
  vColor = iColor.rgb;
  vMeta = vec4(iGeo.y, iGeo.z, iGeo.w, iColor.w);
}`;
const SPRITE_FS = `#version 300 es
precision highp float;
in vec2 vUv;
in vec3 vColor;
in vec4 vMeta;
uniform float uExposure;
uniform float uGamma;
out vec4 outColor;
void main() {
  float r = length(vUv);
  if (r > 1.0) discard;
  float opacity = vMeta.x;
  float blend = vMeta.y;
  float roundness = clamp(vMeta.z, 0.0, 1.0);
  float sharpness = clamp(vMeta.w, 0.0, 1.0);
  float edge = smoothstep(1.0, 0.0, r);
  float soft = exp(-r * r * mix(1.5, 4.0, sharpness));
  float shape = mix(edge, soft, roundness);
  float a = clamp(opacity * shape, 0.0, 1.0);
  vec3 col = vColor * uExposure;
  col = col / (1.0 + col);
  col = pow(max(col, vec3(0.0)), vec3(1.0 / max(uGamma, 1.0)));
  // Premultiplied output with (ONE, ONE_MINUS_SRC_ALPHA): additive sprites
  // keep the destination (alpha 0), translucent ones cover by alpha.
  float alpha = (blend < 0.5 || blend > 1.5) ? a : 0.0;
  outColor = vec4(col * a, alpha);
}`;

const VERT_GL2 = `#version 300 es
precision highp float;
out vec2 vUv;
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  vUv = p;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

// Imported OBJ mesh overlay (desktop mesh_gizmo.rs parity). Vertices arrive
// already projected to viewport pixels by app.js `meshOverlayFor`, each with
// RGBA colour; this draws the lines and shaded triangles over the volume.
const MESH_VS_GL2 = `#version 300 es
precision highp float;
layout(location=0) in vec2 aPos;
layout(location=1) in vec4 aColor;
uniform vec2 uSize;
out vec4 vColor;
void main() {
  vColor = aColor;
  vec2 ndc = vec2(aPos.x / max(uSize.x, 1.0) * 2.0 - 1.0, 1.0 - aPos.y / max(uSize.y, 1.0) * 2.0);
  gl_Position = vec4(ndc, 0.0, 1.0);
}`;
const MESH_FS_GL2 = `#version 300 es
precision highp float;
in vec4 vColor;
out vec4 outColor;
void main() { outColor = vColor; }`;
const MESH_VS_GL1 = `attribute vec2 aPos;
attribute vec4 aColor;
uniform vec2 uSize;
varying vec4 vColor;
void main() {
  vColor = aColor;
  vec2 ndc = vec2(aPos.x / max(uSize.x, 1.0) * 2.0 - 1.0, 1.0 - aPos.y / max(uSize.y, 1.0) * 2.0);
  gl_Position = vec4(ndc, 0.0, 1.0);
}`;
const MESH_FS_GL1 = `precision mediump float;
varying vec4 vColor;
void main() { gl_FragColor = vColor; }`;

const COMMON_GL2 = `#version 300 es
precision highp float;
precision highp sampler3D;
in vec2 vUv;
const float HALF_BOX = ${HALF.toFixed(3)};
const float WORLD = ${WORLD.toFixed(3)};
uniform sampler3D uFields;
uniform sampler3D uVel;
// 0.70.0 pressure AOV divisor: peak absolute pressure packed in uVel.w.
uniform float uPressureScale;
// 0.62.0 half-resolution density shadow volume: a transmittance volume baked
// from the solver density on a half-resolution grid, sampled only by densitySelfShadow.
uniform sampler3D uShadowFields;
uniform int uSelfShadowHalf;
uniform vec3 uRo;
uniform vec3 uRight;
uniform vec3 uUp;
uniform vec3 uFwd;
uniform float uTanHalf;
uniform float uAspect;
uniform float uExposure;
uniform float uEmission;
uniform float uAbsorb;
uniform float uSplit;
uniform float uScatter;
uniform float uAmbient;
uniform float uVignette;
uniform float uGamma;
uniform float uRampPos;
uniform vec3 uLightDir;
uniform vec3 uBgTop;
uniform vec3 uBgBottom;
// 0.63.0 colour graph shade colour: when a wired colour node enables shading,
// the smoke albedo takes this tint (desktop look.shade_colour / shade_colour_on).
uniform vec3 uShadeColour;
uniform float uShadeOn;
// 0.75.0 Six Point terms shared with desktop look.rs / raymarch.wgsl mode 9:
// scatter albedo, scatter tint, Henyey-Greenstein anisotropy, look on and the
// colour-graph shade tint when wired.
uniform vec3 uSixAlbedo;
uniform vec3 uSixTint;
uniform float uSixAnisotropy;
uniform float uSixLookOn;
uniform float uSixTintOn;
uniform vec3 uSixTintColour;
// 0.64.0 flame colour ramp: evaluated colour-graph ramp when wired (on=1);
// otherwise the gas-temperature blackbody curve stays the fallback.
uniform vec4 uFlameRamp[4];
uniform float uFlameRampOn;
uniform float uFlameRampSource;
uniform float uFlameRampScale;
uniform int uSteps;
uniform int uShadowSteps;
uniform int uMode;
uniform int uToneMap;
uniform float uTime;
// 0.52.0 render scene: checker ground, horizon sky, fog and volume shadows.
uniform float uScene;
// Render-time curl-noise detail pass strength (0 turns it off).
uniform float uDetail;
uniform float uSoot;
// 0.61.0 density self-shadow (desktop density_self_shadow): a density-weighted
// march from each shaded sample toward the key light. Steps 0 turns it off.
uniform int uSelfShadowSteps;
uniform float uSelfShadowDistance;
uniform float uSelfShadowStrength;
// 0.61.0 motion blur: one frame of simulation time, for the velocity pass.
uniform float uFrameSeconds;
// Scene material and sky: 0.55.4 parity. Ground presets Studio, Concrete and
// Charred, the shadow-catcher floor, and the Radiance HDR sky bands.
uniform float uGroundChecker;
uniform vec3 uGroundA;
uniform vec3 uGroundB;
uniform float uGroundRough;
uniform float uShadowCatcher;
uniform vec3 uSkyTop;
uniform vec3 uSkyHorizon;
uniform vec3 uSkyBottom;
uniform float uSkyHdrOn;
// 0.60.0 volumetric lights: up to four VolumeLight nodes, packed like the
// desktop look.vol_light block (position/directional, travel/intensity,
// colour/falloff, cone angle/shadow density).
uniform int uVolLightCount;
// Volume light shadow march taps: the same Render settings self_shadow_steps
// rule as desktop volume_light_at (0 disables, otherwise max(taps, 2) steps).
uniform int uVolLightShadowTaps;
uniform vec4 uVolLightPos[4];
uniform vec4 uVolLightDir[4];
uniform vec4 uVolLightCol[4];
uniform vec4 uVolLightShape[4];
// v0.76.0 item 4: 8-bit atlas emulation for the precision measurement. When
// on, the WebGL 2 shader reads voxels nearest-neighbour and quantises density,
// temperature, fuel, age, velocity and pressure exactly like the WebGL 1
// 8-bit atlases; normal rendering leaves it 0.
uniform float uAtlasQuant;
out vec4 outColor;

float atlasQ8(float v) {
  return floor(clamp(v, 0.0, 1.0) * 255.0 + 0.5) / 255.0;
}
vec4 sampleFields(vec3 uv) {
  if (uAtlasQuant < 0.5) return texture(uFields, uv);
  vec3 size = vec3(textureSize(uFields, 0));
  ivec3 p = ivec3(clamp(floor(clamp(uv, 0.001, 0.999) * size), vec3(0.0), size - vec3(1.0)));
  vec4 f = texelFetch(uFields, p, 0);
  return vec4(
    atlasQ8(max(f.r, 0.0) / 4.0) * 4.0,
    atlasQ8(max(f.g, 0.0) / 8.0) * 8.0,
    atlasQ8(max(f.b, 0.0) / 4.0) * 4.0,
    atlasQ8(max(f.a, 0.0) / 4.0) * 4.0);
}
vec4 sampleVel(vec3 uv) {
  if (uAtlasQuant < 0.5) return texture(uVel, uv);
  vec3 size = vec3(textureSize(uVel, 0));
  ivec3 p = ivec3(clamp(floor(clamp(uv, 0.001, 0.999) * size), vec3(0.0), size - vec3(1.0)));
  vec4 v = texelFetch(uVel, p, 0);
  float encX = atlasQ8(clamp(v.x / 16.0, -1.0, 1.0) * 0.5 + 0.5) * 2.0 - 1.0;
  float encY = atlasQ8(clamp(v.y / 16.0, -1.0, 1.0) * 0.5 + 0.5) * 2.0 - 1.0;
  float encZ = atlasQ8(clamp(v.z / 16.0, -1.0, 1.0) * 0.5 + 0.5) * 2.0 - 1.0;
  float scale = max(uPressureScale, 1.0e-4);
  float pn = atlasQ8(clamp(v.w / scale, -1.0, 1.0) * 0.5 + 0.5) * 2.0 - 1.0;
  pn = abs(pn) < 0.002 ? 0.0 : pn;
  return vec4(encX * 16.0, encY * 16.0, encZ * 16.0, pn * scale);
}

float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

// The background is shown as the display colours the Render node carries, on
// a dark stage: a soft glow behind the plume, a warm floor bounce when the
// scene has emission, and a vignette from the Render node.
vec3 background(vec2 uv) {
  float g = smoothstep(0.0, 1.0, uv.y);
  vec3 col = mix(uBgBottom, uBgTop, g);
  vec2 c = (uv - vec2(0.5, 0.42)) * vec2(uAspect, 1.0);
  col += uBgTop * exp(-dot(c, c) * 4.2) * 0.6;
  float warm = smoothstep(0.0, 0.25, uEmission);
  vec2 f = (uv - vec2(0.5, -0.03)) * vec2(uAspect, 1.0);
  col += vec3(0.15, 0.055, 0.018) * exp(-f.x * f.x * 7.0 - f.y * f.y * 14.0) * warm * 0.9;
  vec2 q = uv - 0.5;
  col *= 1.0 - uVignette * dot(q, q) * 1.3;
  return max(col, vec3(0.0));
}

// Planckian-locus blackbody colour in linear sRGB: CIE xy from the Krystek
// (1985) fit, xyY to XYZ, XYZ to linear sRGB, negatives clipped and the
// result normalised by its brightest channel. No hand-picked colour stops.
vec3 planck(float kelvin) {
  float t = clamp(kelvin, 800.0, 4000.0);
  float x = -0.2661239e9 / (t * t * t) - 0.2343589e6 / (t * t) + 0.8776956e3 / t + 0.179910;
  float y;
  if (t <= 2222.0) y = -1.1063814 * x * x * x - 1.34811020 * x * x + 2.18555832 * x - 0.20219683;
  else y = -0.9549476 * x * x * x - 1.37418593 * x * x + 2.09137015 * x - 0.16748867;
  float inv = 1.0 / max(y, 1.0e-4);
  float X = x * inv;
  float Z = (1.0 - x - y) * inv;
  vec3 c = vec3(
    3.2406 * X - 1.5372 - 0.4986 * Z,
    -0.9689 * X + 1.8758 + 0.0415 * Z,
    0.0557 * X - 0.2040 + 1.0570 * Z);
  c = max(c, vec3(0.0));
  return c / max(max(c.r, max(c.g, c.b)), 1.0e-3);
}

// The blackbody colour of a gas temperature, in simulation units, with the
// radiance scaling of the Planck law folded in: cooler gas is dim deep red,
// hotter gas bright yellow-white.
vec3 flameSpectrum(float temperature) {
  // 0.54.0 three-tone range: 0 to 4 temperature units maps to 900 K to 3800 K,
  // so cool gas is deep red, the body orange and the core yellow-white.
  float kelvin = 900.0 + clamp(temperature / 4.0, 0.0, 1.0) * 2900.0;
  float radiance = pow(clamp(kelvin / 1500.0, 0.20, 2.2), 3.0);
  return planck(kelvin) * radiance;
}

// Linear between the four packed ramp points, clamped at both ends. Same
// maths as desktop look_ramp and openember_render::LookSettings::ramp_color.
vec3 flameRampColour(float coordinate) {
  vec3 colour = uFlameRamp[0].yzw;
  float previous = uFlameRamp[0].x;
  for (int i = 1; i < 4; i++) {
    vec4 point = uFlameRamp[i];
    if (point.x > previous) {
      float k = clamp((coordinate - previous) / (point.x - previous), 0.0, 1.0);
      colour = mix(colour, point.yzw, k);
      previous = point.x;
    }
  }
  return colour;
}

// Flame colour for one sample: the wired evaluated ramp when present, with the
// desktop colour_map source semantics and blackbody fallback otherwise.
vec3 flameColour(float temperature, float density, vec3 p, vec3 vel, float age) {
  if (uFlameRampOn < 0.5) return flameSpectrum(temperature);
  float source = floor(uFlameRampSource + 0.5);
  if (source < 0.5) return flameRampColour(300.0 + temperature * 620.0);
  float value = density;
  if (source > 3.5) {
    value = age / 4.0;
  } else if (source > 1.5 && source < 2.5) {
    value = (p.y + HALF_BOX) / max(WORLD, 1.0e-4);
  } else if (source > 2.5 && source < 3.5) {
    value = length(vel) * 0.25;
  }
  return flameRampColour(clamp(value, 0.0, 1.0) * uFlameRampScale);
}

// Divergence-free curl of a sine vector potential: cheap, smooth, analytic.
vec3 curlField(vec3 p) {
  float c1 = cos(2.1 * p.y + 1.3 * p.z + 0.3);
  float c2 = cos(2.9 * p.z + 1.1 * p.x + 2.3);
  float c3 = cos(3.1 * p.x + 2.3 * p.y + 0.9);
  return vec3(2.3 * c3 - 2.9 * c2, 1.3 * c1 - 3.1 * c3, 1.1 * c2 - 2.1 * c1);
}

// A ray's sky: the three colour bands of a loaded Radiance HDR image when the
// sky_hdr slot holds a valid file, else the gradient with a dusty horizon band
// and a warm glow on the line.
vec3 skyColor(vec3 rd) {
  if (uSkyHdrOn > 0.5) {
    if (rd.y >= 0.0) return max(mix(uSkyHorizon, uSkyTop, smoothstep(0.0, 0.35, rd.y)), vec3(0.0));
    return max(mix(uSkyHorizon, uSkyBottom, smoothstep(0.0, -0.35, rd.y)), vec3(0.0));
  }
  float h = clamp(rd.y, -0.2, 1.0);
  vec3 top = uBgTop * 1.25;
  vec3 hor = mix(uBgBottom, vec3(0.30, 0.26, 0.28), 0.45);
  vec3 sky = mix(hor, top, smoothstep(0.0, 0.22, h));
  sky += vec3(0.80, 0.46, 0.26) * exp(-abs(rd.y) * 24.0) * 0.16;
  return max(sky, vec3(0.0));
}

// How much smoke stands between a ground point and the key light.
float floorShadow(vec3 p, vec3 ld) {
  float tau = 0.0;
  vec3 q = p;
  for (int i = 0; i < 4; i++) {
    q += ld * 0.24;
    vec3 uvw = q / WORLD + 0.5;
    if (uvw.x < 0.0 || uvw.y < 0.0 || uvw.z < 0.0 || uvw.x > 1.0 || uvw.y > 1.0 || uvw.z > 1.0) break;
    tau += max(sampleFields(uvw).r, 0.0);
  }
  return exp(-tau * 1.6);
}

// The lit checker floor: key light with the real volume shadow, cool ambient,
// fire glow bouncing off the ground, and distance fog into the sky.
vec3 floorColor(vec3 p, vec3 rd, float tFloor, vec3 sky) {
  float cell = 0.22;
  float ch = mod(floor(p.x / cell) + floor(p.z / cell), 2.0);
  float contrast = clamp(uGroundChecker, 0.0, 1.0);
  vec3 checker = mix(uGroundA, uGroundB, ch > 0.5 ? 1.0 : 0.0);
  vec3 albedo = mix(mix(uGroundA, uGroundB, 0.5), checker, contrast);
  float roughness = clamp(uGroundRough, 0.0, 1.0);
  float lam = max(uLightDir.y, 0.0);
  float shadow = floorShadow(p + vec3(0.0, 0.012, 0.0), uLightDir);
  vec3 keyCol = vec3(1.0, 0.84, 0.66);
  vec3 ambCol = vec3(0.36, 0.48, 0.72);
  vec3 lit = ambCol * (0.06 + uAmbient * 1.8) + keyCol * uScatter * lam * (0.07 + 0.93 * shadow) * 0.82 + (uBgTop + uBgBottom) * 0.55;
  // Rougher floors spread the key highlight; smoother presets keep a sheen.
  float sheen = pow(max(dot(reflect(rd, vec3(0.0, 1.0, 0.0)), uLightDir), 0.0), mix(48.0, 4.0, roughness)) * (1.0 - roughness) * (0.18 + 0.82 * shadow);
  lit += keyCol * uScatter * sheen * 0.55;
  float glow = exp(-dot(p.xz, p.xz) * 1.9) * smoothstep(-HALF_BOX, 0.0, p.y);
  lit += vec3(1.0, 0.36, 0.10) * uEmission * 9.0 * glow * (0.22 + 0.78 * (1.0 - shadow));
  // Sky light bounce: the background colours light the ground like an environment.
  vec3 litFloor = albedo * lit + (uBgTop + uBgBottom) * 0.42;
  float fog = clamp(1.0 - exp(-tFloor * 0.075), 0.0, 1.0);
  return mix(litFloor, sky, fog);
}

float shadowAt(vec3 p, vec3 ld) {
  if (uShadowSteps <= 0) return 1.0;
  float tau = 0.0;
  float ds = 0.075;
  for (int i = 0; i < 4; i++) {
    if (i >= uShadowSteps) break;
    vec3 q = p + ld * (ds * (float(i) + 0.6));
    vec3 uvw = q / WORLD + 0.5;
    if (any(lessThan(uvw, vec3(0.0))) || any(greaterThan(uvw, vec3(1.0)))) break;
    tau += max(sampleFields(uvw).r, 0.0);
  }
  return exp(-tau * 4.6);
}

// 0.61.0: density-weighted self-shadow toward the key light, ported from the
// desktop raymarch.wgsl density_self_shadow. Thick smoke darkens its own
// interior more than thin smoke, so the lit side stays bright while the core
// goes deep. Returns 1.0 when disabled (steps 0) or strength 0.
float densitySelfShadow(vec3 position, float jitter) {
  if (uSelfShadowSteps <= 0 || uSelfShadowStrength <= 0.0) return 1.0;
  vec3 light = normalize(uLightDir);
  float extent = WORLD * 1.7320508;
  int steps = uSelfShadowSteps;
  float stepLen = extent * uSelfShadowDistance / float(steps);
  vec3 point = position + light * stepLen * (0.15 + 0.5 * jitter);
  float optical = 0.0;
  if (uSelfShadowHalf != 0) {
    // Half-resolution transmittance volume, baked on the CPU from the same
    // density light march: one tap replaces the step loop for this sample.
    return clamp(texture(uShadowFields, position / WORLD + 0.5).r, 0.0, 1.0);
  }
  for (int i = 0; i < 16; i++) {
    if (i >= steps) break;
    if (any(lessThan(point, vec3(-HALF_BOX))) || any(greaterThan(point, vec3(HALF_BOX)))) break;
    float d = max(sampleFields(point / WORLD + 0.5).r, 0.0);
    optical += d * (1.0 + 0.8 * d) * (1.0 + 0.5 * uAbsorb);
    point += light * stepLen;
  }
  float term = exp(-optical * stepLen * uAbsorb * 1.60);
  return mix(1.0, term, clamp(uSelfShadowStrength, 0.0, 1.0));
}

// The light a VolumeLight node puts into a smoke sample, ported from the
// desktop raymarch.wgsl volume_light_at: a point light falls off with
// distance, a directional light crosses the box, an optional cone shapes the
// beam, and smoke between the light and the sample shadows it.
vec3 volumeLightAt(vec3 point, vec3 viewDir, float jitter) {
  if (uVolLightCount <= 0) return vec3(0.0);
  vec3 sum = vec3(0.0);
  vec3 center = vec3(0.0);
  float extent = WORLD * 1.7320508;
  int taps = clamp(uVolLightShadowTaps, 0, 16);
  int steps = max(taps, 2);
  for (int i = 0; i < 4; i++) {
    if (i >= uVolLightCount) break;
    vec4 place = uVolLightPos[i];
    vec4 travel = uVolLightDir[i];
    vec4 tint = uVolLightCol[i];
    vec4 shape = uVolLightShape[i];
    bool directional = place.w > 0.5;
    vec3 dir = normalize(travel.xyz + vec3(0.0, -1.0e-6, 0.0));
    vec3 toLight = vec3(0.0, 1.0, 0.0);
    float reach = 1.0;
    float march = extent / float(steps);
    if (directional) {
      toLight = -dir;
    } else {
      vec3 delta = place.xyz - point;
      float distance = length(delta);
      if (distance < 1.0e-4) continue;
      toLight = delta / distance;
      float scaled = distance / max(tint.w, 1.0e-3);
      reach = 1.0 / (1.0 + scaled * scaled);
      march = min(distance, extent) / float(steps);
    }
    float cone = 1.0;
    if (shape.x > 0.01) {
      float angle = radians(clamp(shape.x, 0.0, 89.0));
      if (directional) {
        vec3 apex = center - toLight * extent * 0.65;
        vec3 off = point - apex;
        float along = max(dot(off, toLight), 0.0);
        float perp = length(off - toLight * dot(off, toLight));
        float radius = along * tan(angle) + extent * 0.035;
        cone = (1.0 - smoothstep(radius * 0.55, radius, perp))
          * smoothstep(0.0, extent * 0.08, along);
      } else {
        float cosCone = cos(angle);
        float facing = dot(toLight, -dir);
        cone = smoothstep(cosCone, cosCone + (1.0 - cosCone) * 0.35, facing);
      }
      if (cone <= 0.0) continue;
    }
    float shadow = 1.0;
    float densityScale = clamp(shape.y, 0.0, 4.0);
    if (densityScale > 0.0 && taps > 0) {
      vec3 p = point + toLight * march * (0.25 + 0.5 * jitter);
      float optical = 0.0;
      for (int s = 0; s < 16; s++) {
        if (s >= steps) break;
        if (any(lessThan(p, vec3(-HALF_BOX))) || any(greaterThan(p, vec3(HALF_BOX)))) break;
        optical += max(sampleFields(p / WORLD + 0.5).r, 0.0) * (1.0 + uAbsorb * 0.35);
        p += toLight * march;
      }
      shadow = exp(-optical * march * densityScale * 1.35);
    }
    float phase = 0.55 + 0.45 * max(dot(viewDir, toLight), 0.0);
    sum += tint.rgb * (travel.w * reach * cone * shadow * phase);
  }
  return sum;
}

vec3 aces(vec3 x) {
  return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}

// 0 ACES, 1 Linear, 2 Reinhard, 3 Filmic (the desktop Render settings tone maps).
vec3 tonemap(vec3 x, int map) {
  if (map == 1) return clamp(x, 0.0, 1.0);
  if (map == 2) return x / (1.0 + x);
  if (map == 3) {
    vec3 v = max(vec3(0.0), x - 0.004);
    return (v * (6.2 * v + 0.5)) / (v * (6.2 * v + 1.7) + 0.06);
  }
  return aces(x);
}

void main() {
  vec2 ndc = vUv * 2.0 - 1.0;
  vec3 rd = normalize(uFwd + uRight * ndc.x * uAspect * uTanHalf + uUp * ndc.y * uTanHalf);
  vec3 ro = uRo;
  vec3 bg = background(vUv);
  vec3 acc = vec3(0.0);
  vec4 motionOut = vec4(0.0);
  float T = 1.0;

  vec3 inv = 1.0 / rd;
  vec3 t0s = (-HALF_BOX - ro) * inv;
  vec3 t1s = (HALF_BOX - ro) * inv;
  vec3 tmin = min(t0s, t1s);
  vec3 tmax = max(t0s, t1s);
  float tN = max(max(tmin.x, tmin.y), tmin.z);
  float tF = min(min(tmax.x, tmax.y), tmax.z);

  if (tF > max(tN, 0.0)) {
    float tS = max(tN, 0.0);
    float span = tF - tS;
    float dt = span / float(uSteps);
    float jitter = hash12(gl_FragCoord.xy + uTime);
    vec3 keyCol = vec3(1.0, 0.82, 0.62);
    vec3 ambCol = vec3(0.34, 0.47, 0.72) * (0.035 + uAmbient * 1.5);

    if (uMode == 0) {
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        if (uDetail > 0.0) {
          // Render-time detail pass: warp the sample with curl noise driven by
          // the velocity field, so fine wisps appear above the grid resolution.
          vec3 vel0 = sampleVel(clamp(uv, 0.001, 0.999)).xyz;
          vec3 wp = p * 6.0 + vel0 * 0.55 + vec3(0.0, -uTime * 1.1, 0.0);
          p += curlField(wp) * (uDetail * 0.010);
          uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        }
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float fuel = max(f.b, 0.0);
          // Reaction-weighted emission: the flame front is where fuel burns.
          float reaction = clamp(fuel * 3.0, 0.0, 1.0);
          float tnorm = clamp(temp / 4.0, 0.0, 1.0);
          // Hot dense gas glows; the glow rises from dark red to yellow-white.
          float heatGate = smoothstep(0.12, 0.50, tnorm) * smoothstep(0.0004, 0.012, dens);
          // Soot condenses where burned gas cools: dense smoke above the flame
          // is dark and occludes the sky, the hot core stays bright.
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          vec3 fire = flameColour(temp, dens, p, sampleVel(uv).xyz, f.a) * (heatGate * (1.0 - 0.45 * soot) * (0.55 + 0.45 * reaction));
          // Blue chemiluminescence at the base: fresh fuel, cooler gas.
          float blueArg = (temp - 1.2) / 0.6;
          // Square the argument directly: pow(x, 2.0) with a negative base is
          // undefined in GLSL (IEEE NaN on some GPU compilers), which poisoned
          // the whole flame term in Render view for cool smoke samples.
          float blueBand = exp(-blueArg * blueArg) * reaction * smoothstep(0.02, 0.25, dens + fuel);
          fire += vec3(0.10, 0.36, 1.0) * (blueBand * 1.6 * heatGate);
          float hotCore = smoothstep(1.35, 2.35, temp);
          fire *= (1.0 - 0.45 * soot) * (1.0 + 2.2 * uSplit * hotCore) / max(0.15, 1.0 - 0.85 * uSplit * hotCore);
          float ext = dens * (1.0 + soot * 0.9) * (1.0 - 0.85 * uSplit * hotCore);
          float a = 1.0 - exp(-ext * uAbsorb * dt * 2.2);
          float lit = shadowAt(p, uLightDir);
          vec3 smoke = mix(vec3(0.82, 0.83, 0.86), uShadeColour, clamp(uShadeOn, 0.0, 1.0)) * (1.0 - 0.85 * clamp(soot, 0.0, 1.0))
            * (ambCol + keyCol * uScatter * (0.02 + 0.98 * lit) * 0.28
              + volumeLightAt(p, rd, jitter) * 0.28) * densitySelfShadow(p, jitter);
          smoke += fire * 0.07;
          acc += T * (fire * uEmission * 13.0 * dt + smoke * a);
          T *= 1.0 - a;
          if (T < 0.012) break;
        }
      }
    } else if (uMode == 1) {
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        float dens = max(sampleFields(uv).r, 0.0);
        float a = 1.0 - exp(-dens * dt * 5.0);
        vec3 c = mix(vec3(0.10, 0.34, 0.88), vec3(0.82, 0.94, 1.0), clamp(dens * 0.7, 0.0, 1.0));
        acc += T * c * a * 1.7;
        T *= 1.0 - a;
      }
    } else if (uMode == 2) {
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        float temp = max(f.g, 0.0);
        float tn = clamp(temp / 4.5, 0.0, 1.0);
        acc += T * planck(850.0 + 2150.0 * clamp(tn * uRampPos, 0.0, 1.0)) * pow(tn, 1.25) * 2.4 * dt;
        T *= exp(-dens * 0.30 * dt * 2.0);
      }
    } else if (uMode == 3) {
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec3 v = sampleVel(uv).xyz;
        float speed = length(v);
        float a = 1.0 - exp(-speed * 0.30 * dt * 5.0);
        vec3 c = v / max(speed, 0.001) * 0.5 + 0.5;
        acc += T * c * a * 1.8;
        T *= 1.0 - a * 0.6;
      }
    } else if (uMode == 4) {
      // Emission AOV: the flame's own light, with no smoke or background.
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        if (uDetail > 0.0) {
          vec3 vel0 = sampleVel(clamp(uv, 0.001, 0.999)).xyz;
          vec3 wp = p * 6.0 + vel0 * 0.55 + vec3(0.0, -uTime * 1.1, 0.0);
          p += curlField(wp) * (uDetail * 0.010);
          uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        }
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float fuel = max(f.b, 0.0);
          float reaction = clamp(fuel * 3.0, 0.0, 1.0);
          float tnorm = clamp(temp / 4.0, 0.0, 1.0);
          float heatGate = smoothstep(0.12, 0.50, tnorm) * smoothstep(0.0004, 0.012, dens);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          vec3 fire = flameColour(temp, dens, p, sampleVel(uv).xyz, f.a) * (heatGate * (1.0 - 0.45 * soot) * (0.55 + 0.45 * reaction));
          float blueArg = (temp - 1.2) / 0.6;
          // Square the argument directly: pow(x, 2.0) with a negative base is
          // undefined in GLSL (IEEE NaN on some GPU compilers), which poisoned
          // the whole flame term in Render view for cool smoke samples.
          float blueBand = exp(-blueArg * blueArg) * reaction * smoothstep(0.02, 0.25, dens + fuel);
          fire += vec3(0.10, 0.36, 1.0) * (blueBand * 1.6 * heatGate);
          float hotCore = smoothstep(1.35, 2.35, temp);
          fire *= (1.0 - 0.45 * soot) * (1.0 + 2.2 * uSplit * hotCore) / max(0.15, 1.0 - 0.85 * uSplit * hotCore);
          acc += T * fire * uEmission * 13.0 * dt;
          T *= exp(-dens * (1.0 + soot * 0.9) * (1.0 - 0.85 * uSplit * hotCore) * 0.35 * dt);
        }
      }
    } else if (uMode == 5) {
      // Depth AOV: distance to the first dense voxel, white near and black far.
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        float dens = max(sampleFields(uv).r, 0.0);
        float span = max(tF - tS, 0.0001);
        float d = clamp((t - tS) / span, 0.0, 1.0);
        float a = 1.0 - exp(-dens * dt * 8.0);
        acc += T * vec3(1.0 - d) * a;
        T *= 1.0 - a;
        if (T < 0.05) break;
      }
    } else if (uMode == 6) {
      // Fuel AOV (legacy): the solver fuel field through the default 0..1
      // range, one channel copied to RGB, weighted by coverage like the
      // desktop raymarch.wgsl fuel pass.
      float optical = 0.0;
      float dataFuel = 0.0;
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        float fuel = max(sampleFields(uv).b, 0.0);
        if (fuel > 0.0004) {
          float segment = exp(-fuel * 0.05 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataFuel += weight * fuel;
          T *= segment;
          if (T < 0.008) break;
        }
      }
      float value = clamp(dataFuel / max(optical, 1.0e-4), 0.0, 1.0);
      acc = mix(bg, vec3(value), clamp(optical, 0.0, 1.0));
    } else if (uMode == 7) {
      // Normal AOV: -normalize(density gradient), mapped -1..1 to 0..1.
      float optical = 0.0;
      vec3 dataNormal = vec3(0.0);
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          float h = WORLD * 0.015;
          float gx = sampleFields(clamp((p + vec3(h, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r
            - sampleFields(clamp((p - vec3(h, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r;
          float gy = sampleFields(clamp((p + vec3(0.0, h, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r
            - sampleFields(clamp((p - vec3(0.0, h, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r;
          float gz = sampleFields(clamp((p + vec3(0.0, 0.0, h)) / WORLD + 0.5, 0.001, 0.999)).r
            - sampleFields(clamp((p - vec3(0.0, 0.0, h)) / WORLD + 0.5, 0.001, 0.999)).r;
          vec3 gradient = vec3(gx, gy, gz);
          vec3 normal = length(gradient) > 1.0e-7 ? -normalize(gradient) : -normalize(uLightDir);
          dataNormal += weight * normal;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      vec3 normal = optical > 1.0e-4 ? dataNormal / optical : -normalize(uLightDir);
      acc = mix(bg, 0.5 + 0.5 * normal, clamp(optical, 0.0, 1.0));
    } else if (uMode == 8) {
      // Motion Vector AOV: flow X/Y biased to 0.5 in R/G, flow Z in B.
      float optical = 0.0;
      vec3 dataFlow = vec3(0.0);
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataFlow += weight * sampleVel(uv).xyz;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      vec3 flow = dataFlow / max(optical, 1.0e-4);
      acc = mix(bg, vec3(0.5 + 0.5 * flow.x, 0.5 + 0.5 * flow.y, flow.z), clamp(optical, 0.0, 1.0));
    } else if (uMode == 9) {
      // Shadow AOV: weighted shadow transmittance, white lit and black shadowed.
      float optical = 0.0;
      float dataShadow = 0.0;
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataShadow += weight * clamp(shadowAt(p, uLightDir), 0.0, 1.0);
          T *= segment;
          if (T < 0.012) break;
        }
      }
      float value = dataShadow / max(optical, 1.0e-4);
      acc = mix(bg, vec3(value), clamp(optical, 0.0, 1.0));
    } else if (uMode == 12) {
      // Pressure AOV: the last projection's pressure field through coverage,
      // grey with warm positive and cool negative tint (desktop pass mode 4).
      float optical = 0.0;
      float dataPressure = 0.0;
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataPressure += weight * sampleVel(uv).w;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      float pressure = dataPressure / max(optical, 1.0e-4);
      float scale = max(uPressureScale, 1.0e-4);
      float value = clamp(abs(pressure) / scale, 0.0, 1.0);
      float tint = 1.0 - smoothstep(0.0, 0.35, value);
      vec3 warm = vec3(0.95, 0.32, 0.18);
      vec3 cool = vec3(0.22, 0.45, 0.95);
      vec3 side = pressure >= 0.0 ? warm : cool;
      vec3 pressureColour = mix(vec3(value), side, 0.55 * tint);
      acc = mix(bg, pressureColour, clamp(optical, 0.0, 1.0));
    } else if (uMode == 13) {
      // Six Point AOV: six density samples around each point give three
      // opposite pairs on R, G and B (desktop raymarch.wgsl mode 9).
      float trans = 1.0;
      vec3 scattered = vec3(0.0);
      float extent = WORLD * 1.7320508;
      float reach = extent * 0.06;
      vec3 lightDir = normalize(uLightDir);
      float facing = dot(rd, lightDir);
      float phase = 0.55 + 0.45 * max(facing, 0.0);
      float g = clamp(uSixAnisotropy, -0.95, 0.95);
      if (abs(g) >= 1.0e-5) phase *= (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * facing, 1.0e-4), 1.5);
      vec3 albedo = uSixTintOn > 0.5 ? uSixTintColour : (uSixLookOn > 0.5 ? uSixAlbedo : vec3(0.66, 0.68, 0.72));
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float alpha = 1.0 - segment;
          float top = exp(-max(sampleFields(clamp((p + vec3(0.0, reach, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          float bottom = exp(-max(sampleFields(clamp((p - vec3(0.0, reach, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          float left = exp(-max(sampleFields(clamp((p - vec3(reach, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          float right = exp(-max(sampleFields(clamp((p + vec3(reach, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          float back = exp(-max(sampleFields(clamp((p - vec3(0.0, 0.0, reach)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          float front = exp(-max(sampleFields(clamp((p + vec3(0.0, 0.0, reach)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 8.0);
          vec3 six = vec3(top - 0.5 * bottom, left - 0.5 * right, back - 0.5 * front);
          vec3 lit = max(six, vec3(0.0)) * 2.0;
          scattered += trans * alpha * albedo * lit * phase * uSixTint;
          trans *= segment;
          if (trans < 0.012) break;
        }
      }
      // Desktop Six Point pass (raymarch.wgsl mode 9): the six-probe RGB split
      // sits on an opaque black background, not the scene background.
      acc = scattered;
    } else if (uMode == 11) {
      // Velocity/depth pass for motion blur (WebGL 2 only): coverage-weighted
      // screen-space velocity per frame (UV units), normalized depth and
      // coverage, used by the reconstruction blur pass.
      float optical = 0.0;
      vec3 sum = vec3(0.0);
      float spanM = max(tF - tS, 0.0001);
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float fuel = max(f.b, 0.0);
          float reaction = clamp(fuel * 3.0, 0.0, 1.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          // Absorption coverage plus the visible flame emission weight, so
          // emissive gas still carries motion when smoke_absorption is zero.
          float tnormE = clamp(temp / 4.0, 0.0, 1.0);
          float heatGate = smoothstep(0.12, 0.50, tnormE) * smoothstep(0.0004, 0.012, dens);
          float coolingE = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float sootE = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * coolingE * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          vec3 fire = flameColour(temp, dens, p, sampleVel(uv).xyz, f.a) * (heatGate * (1.0 - 0.45 * sootE) * (0.55 + 0.45 * reaction));
          float blueArg = (temp - 1.2) / 0.6;
          // Square the argument directly: pow(x, 2.0) with a negative base is
          // undefined in GLSL (IEEE NaN on some GPU compilers), which poisoned
          // the whole flame term in Render view for cool smoke samples.
          float blueBand = exp(-blueArg * blueArg) * reaction * smoothstep(0.02, 0.25, dens + fuel);
          fire += vec3(0.10, 0.36, 1.0) * (blueBand * 1.6 * heatGate);
          fire *= 1.0 - 0.45 * sootE;
          float emitW = T * max(fire.r, max(fire.g, fire.b)) * uEmission * 13.0 * dt;
          float weight = T * (1.0 - segment) + emitW;
          optical += weight;
          vec3 vel = sampleVel(uv).xyz;
          vec3 p1 = p + vel * uFrameSeconds;
          vec3 d0 = p - uRo;
          float z0 = max(dot(d0, uFwd), 1.0e-3);
          vec2 n0 = vec2(dot(d0, uRight) / (z0 * uTanHalf * uAspect), dot(d0, uUp) / (z0 * uTanHalf));
          vec3 d1 = p1 - uRo;
          float z1 = max(dot(d1, uFwd), 1.0e-3);
          vec2 n1 = vec2(dot(d1, uRight) / (z1 * uTanHalf * uAspect), dot(d1, uUp) / (z1 * uTanHalf));
          vec2 flow = (n1 - n0) * 0.5;
          sum += weight * vec3(flow, clamp((t - tS) / spanM, 0.0, 1.0));
          T *= segment;
          if (T < 0.012) break;
        }
      }
      motionOut = optical > 1.0e-4 ? vec4(sum / optical, clamp(optical, 0.0, 1.0)) : vec4(0.0);
    } else {
      // Scattering AOV: the lit smoke term of the beauty pass with no
      // emission and no background, matching the desktop scattering pass.
      float optical = 0.0;
      vec3 dataScatter = vec3(0.0);
      for (int i = 0; i < 160; i++) {
        if (i >= uSteps) break;
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = clamp(p / WORLD + 0.5, 0.001, 0.999);
        vec4 f = sampleFields(uv);
        float dens = max(f.r, 0.0);
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          float lit = shadowAt(p, uLightDir);
          vec3 smoke = mix(vec3(0.82, 0.83, 0.86), uShadeColour, clamp(uShadeOn, 0.0, 1.0)) * (1.0 - 0.85 * clamp(soot, 0.0, 1.0))
            * (ambCol + keyCol * uScatter * (0.02 + 0.98 * lit) * 0.28
              + volumeLightAt(p, rd, jitter) * 0.28) * densitySelfShadow(p, jitter);
          dataScatter += weight * smoke;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      acc = mix(bg, dataScatter / max(optical, 1.0e-4), clamp(optical, 0.0, 1.0));
    }
  }

  if (uMode == 11) {
    outColor = motionOut;
    return;
  }

  vec3 col;
  if (uMode == 0) {
    vec3 lit = pow(tonemap(acc * uExposure, uToneMap), vec3(1.0 / uGamma));
    vec3 backdrop = bg;
    if (uScene > 0.5) {
      // A real 3D scene: sky gradient with a horizon, and a lit checker floor
      // that the plume casts its shadow and fire glow onto.
      backdrop = skyColor(rd);
      if (rd.y < -0.0001) {
        float tFloor = (-HALF_BOX - ro.y) / rd.y;
        if (tFloor > 0.0) {
          vec3 groundPoint = ro + rd * tFloor;
          if (uShadowCatcher > 0.5) {
            // Invisible floor: only its volume shadow darkens the sky.
            float catcherShadow = floorShadow(groundPoint + vec3(0.0, 0.012, 0.0), uLightDir);
            backdrop = backdrop * (0.22 + 0.78 * catcherShadow);
          } else {
            backdrop = floorColor(groundPoint, rd, tFloor, backdrop);
          }
        }
      }
    }
    col = clamp(backdrop, 0.0, 1.0) * T + lit;
  } else if (uMode >= 6) {
    // New AOVs already mix the look background with the pass value by
    // coverage, as the desktop raymarch does; no tone map or gamma.
    col = clamp(acc, 0.0, 1.0);
  } else {
    col = clamp(bg * 0.20 + pow(clamp(acc, 0.0, 1.0), vec3(1.0 / 2.2)), 0.0, 1.0);
  }
  col += (hash12(gl_FragCoord.xy + 7.0) - 0.5) / 255.0;
  outColor = vec4(col, 1.0);
}`;


// HDR bloom and temporal accumulation passes (WebGL 2).
const POST_BRIGHT_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform float uThreshold;
out vec4 outColor;
void main() {
  vec3 c = texture(uTex, vUv).rgb;
  float l = max(c.r, max(c.g, c.b));
  float k = max(l - uThreshold, 0.0) / max(l, 0.0001);
  outColor = vec4(c * k, 1.0);
}`;
const POST_BLUR_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform vec2 uDir;
out vec4 outColor;
void main() {
  vec3 c = texture(uTex, vUv).rgb * 0.227027;
  c += texture(uTex, vUv + uDir * 1.3846).rgb * 0.316216;
  c += texture(uTex, vUv - uDir * 1.3846).rgb * 0.316216;
  c += texture(uTex, vUv + uDir * 3.2308).rgb * 0.070270;
  c += texture(uTex, vUv - uDir * 3.2308).rgb * 0.070270;
  outColor = vec4(c, 1.0);
}`;
const POST_ACCUM_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uHistory;
uniform float uHistoryWeight;
out vec4 outColor;
void main() {
  vec3 current = texture(uScene, vUv).rgb;
  vec3 history = texture(uHistory, vUv).rgb;
  outColor = vec4(mix(current, history, uHistoryWeight), 1.0);
}`;
const POST_MOTION_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uVelocity;
uniform float uShutter;
uniform vec2 uTexel;
out vec4 outColor;
void main() {
  vec3 center = texture(uScene, vUv).rgb;
  vec4 vd = texture(uVelocity, vUv);
  vec2 vel = vd.rg * uShutter;
  if (vd.a <= 0.001 || dot(vel, vel) < 1.0e-12) {
    outColor = vec4(center, 1.0);
    return;
  }
  // Velocity-based reconstruction: sample the beauty buffer along the
  // per-pixel velocity vector across the open shutter, rejecting taps whose
  // own velocity/depth is far from the centre sample (disocclusion guard).
  vec3 sum = vec3(0.0);
  float wsum = 0.0;
  for (int i = 0; i < 8; i++) {
    float t = (float(i) + 0.5) / 8.0 - 0.5;
    vec2 uv = clamp(vUv + vel * t, vec2(0.0), vec2(1.0));
    vec4 sv = texture(uVelocity, uv);
    float w = (1.0 - smoothstep(0.08, 0.35, abs(sv.b - vd.b))) * max(sv.a, 0.08);
    sum += texture(uScene, uv).rgb * w;
    wsum += w;
  }
  vec3 blurred = wsum > 1.0e-5 ? sum / wsum : center;
  // Blend by coverage so background pixels outside the volume stay sharp.
  outColor = vec4(mix(center, blurred, clamp(vd.a, 0.0, 1.0)), 1.0);
}`;
const POST_FINAL_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uBloom;
uniform float uBloomOn;
uniform float uBloomStrength;
out vec4 outColor;
void main() {
  vec3 c = texture(uScene, vUv).rgb + texture(uBloom, vUv).rgb * uBloomOn * uBloomStrength;
  outColor = vec4(clamp(c, 0.0, 1.0), 1.0);
}`;

const VERT_GL1 = `
attribute vec2 aPos;
varying vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}`;

function gl1Fragment(precision, steps) {
  return `${precision}
const float HALF_BOX = ${HALF.toFixed(3)};
const float WORLD = ${WORLD.toFixed(3)};
const int STEPS = ${steps};
uniform sampler2D uFields;
uniform sampler2D uVel;
uniform float uRes;
uniform float uCols;
uniform float uAtlas;
uniform vec3 uRo;
uniform vec3 uRight;
uniform vec3 uUp;
uniform vec3 uFwd;
uniform float uTanHalf;
uniform float uAspect;
uniform float uExposure;
uniform float uEmission;
uniform float uAbsorb;
uniform float uSplit;
uniform float uScatter;
uniform float uAmbient;
uniform float uVignette;
uniform float uGamma;
uniform float uRampPos;
uniform float uPressureScale;
uniform float uSoot;
uniform vec3 uLightDir;
uniform vec3 uBgTop;
uniform vec3 uBgBottom;
// 0.63.0 colour graph shade colour: when a wired colour node enables shading,
// the smoke albedo takes this tint (desktop look.shade_colour / shade_colour_on).
uniform vec3 uShadeColour;
uniform float uShadeOn;
// 0.75.0 Six Point terms shared with desktop look.rs / raymarch.wgsl mode 9:
// scatter albedo, scatter tint, Henyey-Greenstein anisotropy, look on and the
// colour-graph shade tint when wired.
uniform vec3 uSixAlbedo;
uniform vec3 uSixTint;
uniform float uSixAnisotropy;
uniform float uSixLookOn;
uniform float uSixTintOn;
uniform vec3 uSixTintColour;
// 0.64.0 flame colour ramp: evaluated colour-graph ramp when wired (on=1);
// otherwise the gas-temperature blackbody curve stays the fallback.
uniform vec4 uFlameRamp[4];
uniform float uFlameRampOn;
uniform float uFlameRampSource;
uniform float uFlameRampScale;
uniform int uMode;
uniform float uTime;
varying vec2 vUv;

float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

vec4 atlasSample(sampler2D tex, vec3 uv) {
  vec3 u = clamp(uv, 0.001, 0.999);
  float z = min(floor(u.z * uRes), uRes - 1.0);
  float x = min(floor(u.x * uRes), uRes - 1.0);
  float y = min(floor(u.y * uRes), uRes - 1.0);
  float tx = mod(z, uCols);
  float ty = floor(z / uCols);
  vec2 px = vec2(tx * uRes + x + 0.5, ty * uRes + y + 0.5);
  return texture2D(tex, px / uAtlas);
}

vec3 background(vec2 uv) {
  float g = smoothstep(0.0, 1.0, uv.y);
  vec3 col = mix(uBgBottom, uBgTop, g);
  vec2 c = (uv - vec2(0.5, 0.42)) * vec2(uAspect, 1.0);
  col += uBgTop * exp(-dot(c, c) * 4.2) * 0.6;
  float warm = smoothstep(0.0, 0.25, uEmission);
  vec2 f = (uv - vec2(0.5, -0.03)) * vec2(uAspect, 1.0);
  col += vec3(0.15, 0.055, 0.018) * exp(-f.x * f.x * 7.0 - f.y * f.y * 14.0) * warm * 0.9;
  vec2 q = uv - 0.5;
  col *= 1.0 - uVignette * dot(q, q) * 1.3;
  return max(col, vec3(0.0));
}

vec3 planck(float kelvin) {
  float t = clamp(kelvin, 800.0, 4000.0);
  float x = -0.2661239e9 / (t * t * t) - 0.2343589e6 / (t * t) + 0.8776956e3 / t + 0.179910;
  float y;
  if (t <= 2222.0) y = -1.1063814 * x * x * x - 1.34811020 * x * x + 2.18555832 * x - 0.20219683;
  else y = -0.9549476 * x * x * x - 1.37418593 * x * x + 2.09137015 * x - 0.16748867;
  float inv = 1.0 / max(y, 1.0e-4);
  float X = x * inv;
  float Z = (1.0 - x - y) * inv;
  vec3 c = vec3(
    3.2406 * X - 1.5372 - 0.4986 * Z,
    -0.9689 * X + 1.8758 + 0.0415 * Z,
    0.0557 * X - 0.2040 + 1.0570 * Z);
  c = max(c, vec3(0.0));
  return c / max(max(c.r, max(c.g, c.b)), 1.0e-3);
}

vec3 flameSpectrum(float temperature) {
  // 0.54.0 three-tone range: 0 to 4 temperature units maps to 900 K to 3800 K,
  // so cool gas is deep red, the body orange and the core yellow-white.
  float kelvin = 900.0 + clamp(temperature / 4.0, 0.0, 1.0) * 2900.0;
  float radiance = pow(clamp(kelvin / 1500.0, 0.20, 2.2), 3.0);
  return planck(kelvin) * radiance;
}

// Linear between the four packed ramp points, clamped at both ends. Same
// maths as desktop look_ramp and openember_render::LookSettings::ramp_color.
vec3 flameRampColour(float coordinate) {
  vec3 colour = uFlameRamp[0].yzw;
  float previous = uFlameRamp[0].x;
  for (int i = 1; i < 4; i++) {
    vec4 point = uFlameRamp[i];
    if (point.x > previous) {
      float k = clamp((coordinate - previous) / (point.x - previous), 0.0, 1.0);
      colour = mix(colour, point.yzw, k);
      previous = point.x;
    }
  }
  return colour;
}

// Flame colour for one sample: the wired evaluated ramp when present, with the
// desktop colour_map source semantics and blackbody fallback otherwise.
vec3 flameColour(float temperature, float density, vec3 p, vec3 vel, float age) {
  if (uFlameRampOn < 0.5) return flameSpectrum(temperature);
  float source = floor(uFlameRampSource + 0.5);
  if (source < 0.5) return flameRampColour(300.0 + temperature * 620.0);
  float value = density;
  if (source > 3.5) {
    value = age / 4.0;
  } else if (source > 1.5 && source < 2.5) {
    value = (p.y + HALF_BOX) / max(WORLD, 1.0e-4);
  } else if (source > 2.5 && source < 3.5) {
    value = length(vel) * 0.25;
  }
  return flameRampColour(clamp(value, 0.0, 1.0) * uFlameRampScale);
}

float shadowAt(vec3 p, vec3 ld) {
  float tau = 0.0;
  for (int i = 0; i < 2; i++) {
    vec3 q = p + ld * (0.085 * (float(i) + 0.7));
    vec3 uvw = q / WORLD + 0.5;
    if (uvw.x < 0.0 || uvw.y < 0.0 || uvw.z < 0.0 || uvw.x > 1.0 || uvw.y > 1.0 || uvw.z > 1.0) break;
    tau += atlasSample(uFields, uvw).r * 4.0;
  }
  return exp(-tau * 4.2);
}

vec3 aces(vec3 x) {
  return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}

void main() {
  vec2 ndc = vUv * 2.0 - 1.0;
  vec3 rd = normalize(uFwd + uRight * ndc.x * uAspect * uTanHalf + uUp * ndc.y * uTanHalf);
  vec3 ro = uRo;
  vec3 bg = background(vUv);
  vec3 acc = vec3(0.0);
  float T = 1.0;

  vec3 inv = 1.0 / rd;
  vec3 t0s = (-HALF_BOX - ro) * inv;
  vec3 t1s = (HALF_BOX - ro) * inv;
  vec3 tmin = min(t0s, t1s);
  vec3 tmax = max(t0s, t1s);
  float tN = max(max(tmin.x, tmin.y), tmin.z);
  float tF = min(min(tmax.x, tmax.y), tmax.z);

  if (tF > max(tN, 0.0)) {
    float tS = max(tN, 0.0);
    float span = tF - tS;
    float dt = span / float(STEPS);
    float jitter = hash12(gl_FragCoord.xy + uTime);
    vec3 keyCol = vec3(1.0, 0.82, 0.62);
    vec3 ambCol = vec3(0.34, 0.47, 0.72) * (0.035 + uAmbient * 1.5);

    if (uMode == 0) {
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        float temp = max(f.g, 0.0) * 8.0;
        float fuel = max(f.b, 0.0) * 4.0;
        float reaction = clamp(fuel * 3.0, 0.0, 1.0);
        float tnorm = clamp(temp / 4.0, 0.0, 1.0);
        float heatGate = smoothstep(0.12, 0.50, tnorm) * smoothstep(0.0004, 0.012, dens);
        float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
        float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0), 0.0, 1.0);
        vec3 fire = flameColour(temp, dens, p, (atlasSample(uVel, uv).rgb * 2.0 - 1.0) * 16.0, atlasSample(uFields, uv).a * 4.0) * (heatGate * (1.0 - 0.45 * soot) * (0.55 + 0.45 * reaction));
        float blueArg = (temp - 1.2) / 0.6;
          // Square the argument directly: pow(x, 2.0) with a negative base is
          // undefined in GLSL (IEEE NaN on some GPU compilers), which poisoned
          // the whole flame term in Render view for cool smoke samples.
          float blueBand = exp(-blueArg * blueArg) * reaction * smoothstep(0.02, 0.25, dens + fuel);
        fire += vec3(0.10, 0.36, 1.0) * (blueBand * 1.6 * heatGate);
        float hotCore = smoothstep(1.35, 2.35, temp);
        fire *= (1.0 - 0.45 * soot) * (1.0 + 2.2 * uSplit * hotCore) / max(0.15, 1.0 - 0.85 * uSplit * hotCore);
        acc += T * fire * uEmission * 13.0 * dt;
        if (dens > 0.0004) {
          float a = 1.0 - exp(-dens * (1.0 + soot * 0.9) * (1.0 - 0.85 * uSplit * hotCore) * uAbsorb * dt * 2.2);
          float lit = shadowAt(p, uLightDir);
          vec3 smoke = mix(vec3(0.82, 0.83, 0.86), uShadeColour, clamp(uShadeOn, 0.0, 1.0)) * (1.0 - 0.85 * clamp(soot, 0.0, 1.0)) * (ambCol + keyCol * uScatter * (0.02 + 0.98 * lit) * 0.40);
          smoke += fire * 0.07;
          acc += T * smoke * a;
          T *= 1.0 - a;
        }
        if (T < 0.012) break;
      }
    } else if (uMode == 1) {
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float dens = max(atlasSample(uFields, uv).r, 0.0) * 4.0;
        float a = 1.0 - exp(-dens * dt * 5.0);
        vec3 c = mix(vec3(0.10, 0.34, 0.88), vec3(0.82, 0.94, 1.0), clamp(dens * 0.7, 0.0, 1.0));
        acc += T * c * a * 1.7;
        T *= 1.0 - a;
      }
    } else if (uMode == 2) {
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        float temp = max(f.g, 0.0) * 8.0;
        float tn = clamp(temp / 4.5, 0.0, 1.0);
        acc += T * planck(850.0 + 2150.0 * clamp(tn * uRampPos, 0.0, 1.0)) * pow(tn, 1.25) * 2.4 * dt;
        T *= exp(-dens * 0.30 * dt * 2.0);
      }
    } else if (uMode == 4) {
      // Emission AOV on WebGL 1: the flame's own light from the 8-bit atlas.
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0) * 8.0;
          float fuel = max(f.b, 0.0) * 4.0;
          float reaction = clamp(fuel * 3.0, 0.0, 1.0);
          float tnorm = clamp(temp / 4.0, 0.0, 1.0);
          float heatGate = smoothstep(0.12, 0.50, tnorm) * smoothstep(0.0004, 0.012, dens);
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          vec3 fire = flameColour(temp, dens, p, (atlasSample(uVel, uv).rgb * 2.0 - 1.0) * 16.0, f.a * 4.0) * (heatGate * (1.0 - 0.45 * soot) * (0.55 + 0.45 * reaction));
          float blueArg = (temp - 1.2) / 0.6;
          float blueBand = exp(-blueArg * blueArg) * reaction * smoothstep(0.02, 0.25, dens + fuel);
          fire += vec3(0.10, 0.36, 1.0) * (blueBand * 1.6 * heatGate);
          float hotCore = smoothstep(1.35, 2.35, temp);
          fire *= (1.0 - 0.45 * soot) * (1.0 + 2.2 * uSplit * hotCore) / max(0.15, 1.0 - 0.85 * uSplit * hotCore);
          acc += T * fire * uEmission * 13.0 * dt;
          T *= exp(-dens * (1.0 + soot * 0.9) * (1.0 - 0.85 * uSplit * hotCore) * 0.35 * dt);
        }
      }
    } else if (uMode == 5) {
      // Depth AOV on WebGL 1: distance to the first dense voxel.
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float dens = max(atlasSample(uFields, uv).r, 0.0) * 4.0;
        float span = max(tF - tS, 0.0001);
        float d = clamp((t - tS) / span, 0.0, 1.0);
        float a = 1.0 - exp(-dens * dt * 8.0);
        acc += T * vec3(1.0 - d) * a;
        T *= 1.0 - a;
        if (T < 0.05) break;
      }
    } else if (uMode == 6) {
      // Fuel AOV on WebGL 1: the solver fuel atlas channel weighted by coverage.
      float optical = 0.0;
      float dataFuel = 0.0;
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float fuel = max(atlasSample(uFields, uv).b, 0.0) * 4.0;
        if (fuel > 0.0004) {
          float segment = exp(-fuel * 0.05 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataFuel += weight * fuel;
          T *= segment;
          if (T < 0.008) break;
        }
      }
      float value = clamp(dataFuel / max(optical, 1.0e-4), 0.0, 1.0);
      acc = mix(bg, vec3(value), clamp(optical, 0.0, 1.0));
    } else if (uMode == 7) {
      // Normal AOV on WebGL 1: -normalize(density gradient), mapped -1..1 to 0..1.
      float optical = 0.0;
      vec3 dataNormal = vec3(0.0);
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float dens = max(atlasSample(uFields, uv).r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(atlasSample(uFields, uv).g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          float h = WORLD * 0.015;
          float gx = max(atlasSample(uFields, (p + vec3(h, 0.0, 0.0)) / WORLD + 0.5).r, 0.0)
            - max(atlasSample(uFields, (p - vec3(h, 0.0, 0.0)) / WORLD + 0.5).r, 0.0);
          float gy = max(atlasSample(uFields, (p + vec3(0.0, h, 0.0)) / WORLD + 0.5).r, 0.0)
            - max(atlasSample(uFields, (p - vec3(0.0, h, 0.0)) / WORLD + 0.5).r, 0.0);
          float gz = max(atlasSample(uFields, (p + vec3(0.0, 0.0, h)) / WORLD + 0.5).r, 0.0)
            - max(atlasSample(uFields, (p - vec3(0.0, 0.0, h)) / WORLD + 0.5).r, 0.0);
          vec3 gradient = vec3(gx, gy, gz);
          vec3 normal = length(gradient) > 1.0e-7 ? -normalize(gradient) : -normalize(uLightDir);
          dataNormal += weight * normal;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      vec3 normal = optical > 1.0e-4 ? dataNormal / optical : -normalize(uLightDir);
      acc = mix(bg, 0.5 + 0.5 * normal, clamp(optical, 0.0, 1.0));
    } else if (uMode == 8) {
      // Motion Vector AOV on WebGL 1: flow X/Y biased to 0.5 in R/G, flow Z in B.
      float optical = 0.0;
      vec3 dataFlow = vec3(0.0);
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float dens = max(atlasSample(uFields, uv).r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(atlasSample(uFields, uv).g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataFlow += weight * ((atlasSample(uVel, uv).rgb * 2.0 - 1.0) * 16.0);
          T *= segment;
          if (T < 0.012) break;
        }
      }
      vec3 flow = dataFlow / max(optical, 1.0e-4);
      acc = mix(bg, vec3(0.5 + 0.5 * flow.x, 0.5 + 0.5 * flow.y, flow.z), clamp(optical, 0.0, 1.0));
    } else if (uMode == 9) {
      // Shadow AOV on WebGL 1: coverage-weighted shadow transmittance.
      float optical = 0.0;
      float dataShadow = 0.0;
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        float dens = max(atlasSample(uFields, uv).r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(atlasSample(uFields, uv).g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          dataShadow += weight * clamp(shadowAt(p, uLightDir), 0.0, 1.0);
          T *= segment;
          if (T < 0.012) break;
        }
      }
      float value = dataShadow / max(optical, 1.0e-4);
      acc = mix(bg, vec3(value), clamp(optical, 0.0, 1.0));
    } else if (uMode == 10) {
      // Scattering AOV on WebGL 1: the lit smoke term with the GL1 key light
      // shadow; GL1 has no volumetric lights or density self-shadow yet.
      float optical = 0.0;
      vec3 dataScatter = vec3(0.0);
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0) * uSoot, 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          optical += weight;
          float lit = shadowAt(p, uLightDir);
          vec3 smoke = mix(vec3(0.82, 0.83, 0.86), uShadeColour, clamp(uShadeOn, 0.0, 1.0)) * (1.0 - 0.85 * clamp(soot, 0.0, 1.0))
            * (ambCol + keyCol * uScatter * (0.02 + 0.98 * lit) * 0.28);
          dataScatter += weight * smoke;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      acc = mix(bg, dataScatter / max(optical, 1.0e-4), clamp(optical, 0.0, 1.0));
    } else if (uMode == 12) {
      // Pressure AOV on WebGL 1: the 8-bit velocity atlas alpha carries the
      // last projection pressure divided by its peak absolute value and mapped
      // from -1..1 to 0..1, decoded here with a half-step zero deadzone.
      float optical = 0.0;
      float dataPressure = 0.0;
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0), 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float weight = T * (1.0 - segment);
          float a = atlasSample(uVel, uv).a;
          float pn = (a - 0.5) * 2.0;
          float pressure = abs(pn) < 0.002 ? 0.0 : pn;
          optical += weight;
          dataPressure += weight * pressure;
          T *= segment;
          if (T < 0.012) break;
        }
      }
      float pressure = dataPressure / max(optical, 1.0e-4);
      float value = clamp(abs(pressure), 0.0, 1.0);
      float tint = 1.0 - smoothstep(0.0, 0.35, value);
      vec3 warm = vec3(0.95, 0.32, 0.18);
      vec3 cool = vec3(0.22, 0.45, 0.95);
      vec3 side = pressure >= 0.0 ? warm : cool;
      vec3 pressureColour = mix(vec3(value), side, 0.55 * tint);
      acc = mix(bg, pressureColour, clamp(optical, 0.0, 1.0));
    } else if (uMode == 13) {
      // Six Point AOV on WebGL 1: the same six density probes around each
      // point and the same opaque black background as the WebGL 2 pass.
      float trans = 1.0;
      vec3 scattered = vec3(0.0);
      float extent = WORLD * 1.7320508;
      float reach = extent * 0.06;
      vec3 lightDir = normalize(uLightDir);
      float facing = dot(rd, lightDir);
      float phase = 0.55 + 0.45 * max(facing, 0.0);
      float g = clamp(uSixAnisotropy, -0.95, 0.95);
      if (abs(g) >= 1.0e-5) phase *= (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * facing, 1.0e-4), 1.5);
      vec3 albedo = uSixTintOn > 0.5 ? uSixTintColour : (uSixLookOn > 0.5 ? uSixAlbedo : vec3(0.66, 0.68, 0.72));
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec4 f = atlasSample(uFields, uv);
        float dens = max(f.r, 0.0) * 4.0;
        if (dens > 0.0004) {
          float temp = max(f.g, 0.0) * 8.0;
          float cooling = 1.0 - 0.80 * clamp((temp - 2.4) / 2.6, 0.0, 1.0);
          float soot = clamp(2.0 * 0.45 * smoothstep(0.22, 0.9, temp) * cooling * clamp(dens * 1.2, 0.0, 1.0), 0.0, 1.0);
          float segment = exp(-dens * (1.0 + soot * 0.9) * uAbsorb * 0.35 * dt);
          float alpha = 1.0 - segment;
          float top = exp(-max(atlasSample(uFields, clamp((p + vec3(0.0, reach, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          float bottom = exp(-max(atlasSample(uFields, clamp((p - vec3(0.0, reach, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          float left = exp(-max(atlasSample(uFields, clamp((p - vec3(reach, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          float right = exp(-max(atlasSample(uFields, clamp((p + vec3(reach, 0.0, 0.0)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          float back = exp(-max(atlasSample(uFields, clamp((p - vec3(0.0, 0.0, reach)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          float front = exp(-max(atlasSample(uFields, clamp((p + vec3(0.0, 0.0, reach)) / WORLD + 0.5, 0.001, 0.999)).r, 0.0) * 32.0);
          vec3 six = vec3(top - 0.5 * bottom, left - 0.5 * right, back - 0.5 * front);
          vec3 lit = max(six, vec3(0.0)) * 2.0;
          scattered += trans * alpha * albedo * lit * phase * uSixTint;
          trans *= segment;
          if (trans < 0.012) break;
        }
      }
      acc = scattered;
    } else {
      for (int i = 0; i < STEPS; i++) {
        float t = tS + (float(i) + jitter) * dt;
        vec3 p = ro + rd * t;
        vec3 uv = p / WORLD + 0.5;
        vec3 v = (atlasSample(uVel, uv).rgb * 2.0 - 1.0) * 16.0;
        float speed = length(v);
        float a = 1.0 - exp(-speed * 0.30 * dt * 5.0);
        vec3 c = v / max(speed, 0.001) * 0.5 + 0.5;
        acc += T * c * a * 1.8;
        T *= 1.0 - a * 0.6;
      }
    }
  }

  vec3 col;
  if (uMode == 0) {
    vec3 lit = pow(aces(acc * uExposure), vec3(1.0 / uGamma));
    col = clamp(bg, 0.0, 1.0) * T + lit;
  } else if (uMode >= 6) {
    // WebGL 1 direct AOV passes (modes 6..13) use the same output as WebGL 2:
    // no gamma and no background blend after the pass mixes its own backdrop.
    col = clamp(acc, 0.0, 1.0);
  } else {
    col = clamp(bg * 0.20 + pow(clamp(acc, 0.0, 1.0), vec3(1.0 / 2.2)), 0.0, 1.0);
  }
  col += (hash12(gl_FragCoord.xy + 7.0) - 0.5) / 255.0;
  gl_FragColor = vec4(col, 1.0);
}`;
}

function compileShader(gl, type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
    const log = gl.getShaderInfoLog(shader);
    gl.deleteShader(shader);
    throw new Error("shader compile failed: " + log);
  }
  return shader;
}

function buildProgram(gl, vertSource, fragSource) {
  const vs = compileShader(gl, gl.VERTEX_SHADER, vertSource);
  const fs = compileShader(gl, gl.FRAGMENT_SHADER, fragSource);
  const program = gl.createProgram();
  gl.attachShader(program, vs);
  gl.attachShader(program, fs);
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    const log = gl.getProgramInfoLog(program);
    gl.deleteProgram(program);
    throw new Error("program link failed: " + log);
  }
  gl.deleteShader(vs);
  gl.deleteShader(fs);
  return program;
}

export class VolumeRenderer {
  constructor(canvas, { forceGL1 = false } = {}) {
    this.canvas = canvas;
    const attrs = {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      preserveDrawingBuffer: true,
      powerPreference: "high-performance",
    };
    this.gl2 = forceGL1 ? null : canvas.getContext("webgl2", attrs);
    this.gl = this.gl2 || canvas.getContext("webgl", attrs) || canvas.getContext("experimental-webgl", attrs);
    if (!this.gl) throw new Error("WebGL is not available in this browser");
    this.isGL2 = Boolean(this.gl2);
    this.api = this.isGL2 ? "webgl2" : "webgl1";
    this.gpuName = "";
    this.software = false;
    try {
      const dbg = this.gl.getExtension("WEBGL_debug_renderer_info");
      this.gpuName = dbg ? String(this.gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) || "") : "";
      this.software = /swiftshader|llvmpipe|softpipe|software|basic render/i.test(this.gpuName);
    } catch (err) { /* privacy modes hide the renderer name */ }
    this.res = 0;
    this.cells = 0;
    this.floatFormat = null;
    this.pressureScale = 1.0e-4;
    this.textureNote = "";
    this._setup();
  }

  _setup() {
    const gl = this.gl;
    if (this.isGL2) {
      this.program = buildProgram(gl, VERT_GL2, COMMON_GL2);
      this.uniforms = {};
      const count = gl.getProgramParameter(this.program, gl.ACTIVE_UNIFORMS);
      for (let i = 0; i < count; i++) {
        const info = gl.getActiveUniform(this.program, i);
        const loc = gl.getUniformLocation(this.program, info.name);
        this.uniforms[info.name] = loc;
        // Array uniforms report names like "uVolLightPos[0]"; keep the base
        // name too so the render path can set them without the suffix.
        this.uniforms[info.name.replace(/\[0\]$/, "")] = loc;
      }
      this.spriteProgram = buildProgram(gl, SPRITE_VS, SPRITE_FS);
      this.spriteUniforms = {};
      const scount = gl.getProgramParameter(this.spriteProgram, gl.ACTIVE_UNIFORMS);
      for (let i = 0; i < scount; i++) {
        const info = gl.getActiveUniform(this.spriteProgram, i);
        this.spriteUniforms[info.name] = gl.getUniformLocation(this.spriteProgram, info.name);
      }
      this.spriteVao = gl.createVertexArray();
      this.spriteBuffer = gl.createBuffer();
      gl.bindVertexArray(this.spriteVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.spriteBuffer);
      const stride = 11 * 4;
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, stride, 0);
      gl.vertexAttribDivisor(0, 1);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 4, gl.FLOAT, false, stride, 12);
      gl.vertexAttribDivisor(1, 1);
      gl.enableVertexAttribArray(2);
      gl.vertexAttribPointer(2, 4, gl.FLOAT, false, stride, 28);
      gl.vertexAttribDivisor(2, 1);
      gl.bindVertexArray(null);
      gl.bindVertexArray(this.vao);
      this._setupMeshOverlay();
      this._setupPost();
      this.fields3d = null;
      this.vel3d = null;
      this.shadow3d = null;
      this.shadowPack = null;
      this.shadowChannels = 1;
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    } else {
      const hp = gl.getShaderPrecisionFormat(gl.FRAGMENT_SHADER, gl.HIGH_FLOAT);
      this.precision = hp && hp.precision > 0 ? "precision highp float;" : "precision mediump float;";
      this.gl1Steps = 44;
      this._buildGL1Program();
      this._setupMeshOverlay();
      this.buffer = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      this.fields2d = gl.createTexture();
      this.vel2d = gl.createTexture();
      for (const tex of [this.fields2d, this.vel2d]) {
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      }
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    }
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
  }

  _buildGL1Program() {
    const gl = this.gl;
    this.program = buildProgram(gl, VERT_GL1, gl1Fragment(this.precision, this.gl1Steps));
    this.uniforms = {};
    const count = gl.getProgramParameter(this.program, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < count; i++) {
      const info = gl.getActiveUniform(this.program, i);
      const loc = gl.getUniformLocation(this.program, info.name);
      this.uniforms[info.name] = loc;
      this.uniforms[info.name.replace(/\[0\]$/, "")] = loc;
    }
    this.aPos = gl.getAttribLocation(this.program, "aPos");
  }

  _setupMeshOverlay() {
    const gl = this.gl;
    this.meshProgram = buildProgram(gl, this.isGL2 ? MESH_VS_GL2 : MESH_VS_GL1, this.isGL2 ? MESH_FS_GL2 : MESH_FS_GL1);
    this.meshPos = gl.getAttribLocation(this.meshProgram, "aPos");
    this.meshColor = gl.getAttribLocation(this.meshProgram, "aColor");
    this.meshSize = gl.getUniformLocation(this.meshProgram, "uSize");
    this.meshBuffer = gl.createBuffer();
    if (this.isGL2) {
      this.meshVao = gl.createVertexArray();
      gl.bindVertexArray(this.meshVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.meshBuffer);
      gl.enableVertexAttribArray(this.meshPos);
      gl.vertexAttribPointer(this.meshPos, 2, gl.FLOAT, false, 24, 0);
      gl.enableVertexAttribArray(this.meshColor);
      gl.vertexAttribPointer(this.meshColor, 4, gl.FLOAT, false, 24, 8);
      gl.bindVertexArray(null);
    }
  }

  _drawMeshOverlay(overlay) {
    if (!overlay || !this.meshProgram) return;
    const tris = overlay.tris;
    const lines = overlay.lines;
    const hasTris = tris && tris.length >= 18;
    const hasLines = lines && lines.length >= 12;
    if (!hasTris && !hasLines) return;
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.useProgram(this.meshProgram);
    gl.uniform2f(this.meshSize, this.canvas.width, this.canvas.height);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    const draw = (data, mode) => {
      if (!data || !data.length) return;
      gl.bindBuffer(gl.ARRAY_BUFFER, this.meshBuffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      if (this.isGL2) {
        gl.bindVertexArray(this.meshVao);
      } else {
        gl.enableVertexAttribArray(this.meshPos);
        gl.enableVertexAttribArray(this.meshColor);
        gl.vertexAttribPointer(this.meshPos, 2, gl.FLOAT, false, 24, 0);
        gl.vertexAttribPointer(this.meshColor, 4, gl.FLOAT, false, 24, 8);
      }
      gl.drawArrays(mode, 0, Math.floor(data.length / 6));
      if (this.isGL2) gl.bindVertexArray(null);
    };
    draw(lines, gl.LINES);
    draw(tris, gl.TRIANGLES);
    gl.disable(gl.BLEND);
    if (!this.isGL2) {
      gl.disableVertexAttribArray(this.meshPos);
      gl.disableVertexAttribArray(this.meshColor);
    }
    gl.useProgram(this.program);
  }

  _setupPost() {
    const gl = this.gl;
    this.postVao = gl.createVertexArray();
    const hdr = gl.getExtension("EXT_color_buffer_float");
    this.postFormat = hdr ? gl.RGBA16F : gl.RGBA8;
    this.postType = hdr ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE;
    this.postPrograms = {
      bright: buildProgram(gl, VERT_GL2, POST_BRIGHT_FS),
      blur: buildProgram(gl, VERT_GL2, POST_BLUR_FS),
      accum: buildProgram(gl, VERT_GL2, POST_ACCUM_FS),
      motion: buildProgram(gl, VERT_GL2, POST_MOTION_FS),
      final: buildProgram(gl, VERT_GL2, POST_FINAL_FS),
    };
    this.postUniforms = {};
    for (const [name, program] of Object.entries(this.postPrograms)) {
      const map = {};
      const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS);
      for (let i = 0; i < count; i++) {
        const info = gl.getActiveUniform(program, i);
        map[info.name] = gl.getUniformLocation(program, info.name);
      }
      this.postUniforms[name] = map;
    }
    this.postTargets = null;
    this.historyReset = true;
    this.historyValid = false;
    this.lastPost = { bloom: false, temporal: false, hdrFormat: hdr ? "rgba16f" : "rgba8", historyWeight: 0 };
  }

  _createPostTarget(w, h, format, type) {
    const gl = this.gl;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, format, w, h, 0, gl.RGBA, type, null);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { tex, fbo, w, h, ok };
  }

  _deletePostTargets() {
    const gl = this.gl;
    const T = this.postTargets;
    if (!T) return;
    for (const target of [T.scene, T.hist[0], T.hist[1], T.bloom[0], T.bloom[1], T.velocity, T.motion]) {
      if (target && target.tex) { gl.deleteTexture(target.tex); gl.deleteFramebuffer(target.fbo); }
    }
    this.postTargets = null;
  }

  _ensurePostTargets(w, h, needMotion = false) {
    const withMotion = Boolean(needMotion);
    if (this.postTargets && this.postTargets.w === w && this.postTargets.h === h && this.postTargets.motionWanted === withMotion) return;
    this._deletePostTargets();
    const bw = Math.max(2, Math.floor(w / 2));
    const bh = Math.max(2, Math.floor(h / 2));
    const build = (format, type, motionOn) => {
      const scene = this._createPostTarget(w, h, format, type);
      const hist = [this._createPostTarget(w, h, format, type), this._createPostTarget(w, h, format, type)];
      const bloom = [this._createPostTarget(bw, bh, format, type), this._createPostTarget(bw, bh, format, type)];
      const velocity = motionOn ? this._createPostTarget(w, h, format, type) : null;
      const motion = motionOn ? this._createPostTarget(w, h, format, type) : null;
      return { w, h, bw, bh, scene, hist, bloom, velocity, motion, motionWanted: motionOn, bloomIndex: 0, histIndex: 0, ok: scene.ok && hist.every((t) => t.ok) && bloom.every((t) => t.ok) && (!motionOn || (velocity.ok && motion.ok)) };
    };
    const hdr = this.postFormat !== this.gl.RGBA8;
    let T = build(this.postFormat, this.postType, withMotion && hdr);
    if (!T.ok && this.postFormat !== this.gl.RGBA8) {
      for (const target of [T.scene, T.hist[0], T.hist[1], T.bloom[0], T.bloom[1], T.velocity, T.motion]) { if (target && target.tex) { this.gl.deleteTexture(target.tex); this.gl.deleteFramebuffer(target.fbo); } }
      this.postFormat = this.gl.RGBA8;
      this.postType = this.gl.UNSIGNED_BYTE;
      T = build(this.postFormat, this.postType, false);
    }
    this.postTargets = T;
    this.historyReset = true;
    this.historyValid = false;
  }

  resetHistory() {
    this.historyReset = true;
  }

  _finishPost(width, height, look, bloom, temporal, cameraKey, motionShutter = 0, drawSprites = null) {
    const gl = this.gl;
    const T = this.postTargets;
    const U = this.postUniforms;
    const key = `${cameraKey},${width},${height}`;
    if (this._postCamKey !== key) { this.historyReset = true; this._postCamKey = key; }
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.postVao);
    let finalTex = T.scene.tex;
    let finalTarget = T.scene;
    let historyWeight = 0;
    if (motionShutter > 0 && T.velocity && T.motion && T.motion.ok) {
      // Reconstruction blur: scene + velocity/depth pass -> motion target.
      gl.bindFramebuffer(gl.FRAMEBUFFER, T.motion.fbo);
      gl.viewport(0, 0, width, height);
      gl.useProgram(this.postPrograms.motion);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, T.scene.tex);
      gl.uniform1i(U.motion.uScene, 0);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, T.velocity.tex);
      gl.uniform1i(U.motion.uVelocity, 1);
      gl.uniform1f(U.motion.uShutter, motionShutter);
      gl.uniform2f(U.motion.uTexel, 1 / width, 1 / height);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      finalTex = T.motion.tex;
      finalTarget = T.motion;
    }
    if (drawSprites) {
      // Sprites stay sharp: composite them after volume motion reconstruction
      // and before temporal accumulation and bloom.
      gl.bindFramebuffer(gl.FRAMEBUFFER, finalTarget.fbo);
      gl.viewport(0, 0, width, height);
      drawSprites();
      gl.bindVertexArray(this.postVao);
      gl.useProgram(this.postPrograms.accum);
      gl.disable(gl.BLEND);
    }
    if (temporal) {
      const cur = T.histIndex;
      const next = 1 - cur;
      const target = T.hist[next];
      const weight = (this.historyReset || !this.historyValid) ? 0 : 0.8;
      gl.bindFramebuffer(gl.FRAMEBUFFER, target.fbo);
      gl.viewport(0, 0, width, height);
      gl.useProgram(this.postPrograms.accum);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, finalTex);
      gl.uniform1i(U.accum.uScene, 0);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, T.hist[cur].tex);
      gl.uniform1i(U.accum.uHistory, 1);
      gl.uniform1f(U.accum.uHistoryWeight, weight);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      T.histIndex = next;
      this.historyValid = true;
      this.historyReset = false;
      finalTex = target.tex;
      historyWeight = weight;
    } else {
      this.historyValid = false;
    }
    let bloomTex = T.scene.tex;
    if (bloom) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, T.bloom[0].fbo);
      gl.viewport(0, 0, T.bw, T.bh);
      gl.useProgram(this.postPrograms.bright);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, finalTex);
      gl.uniform1i(U.bright.uTex, 0);
      gl.uniform1f(U.bright.uThreshold, 0.55);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      // Horizontal blur: bloom[0] -> bloom[1].
      gl.bindFramebuffer(gl.FRAMEBUFFER, T.bloom[1].fbo);
      gl.viewport(0, 0, T.bw, T.bh);
      gl.useProgram(this.postPrograms.blur);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, T.bloom[0].tex);
      gl.uniform1i(U.blur.uTex, 0);
      gl.uniform2f(U.blur.uDir, 1 / T.bw, 0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      // Vertical blur: bloom[1] -> bloom[0].
      gl.bindFramebuffer(gl.FRAMEBUFFER, T.bloom[0].fbo);
      gl.useProgram(this.postPrograms.blur);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, T.bloom[1].tex);
      gl.uniform2f(U.blur.uDir, 0, 1 / T.bh);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      bloomTex = T.bloom[0].tex;
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, width, height);
    gl.useProgram(this.postPrograms.final);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, finalTex);
    gl.uniform1i(U.final.uScene, 0);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, bloomTex);
    gl.uniform1i(U.final.uBloom, 1);
    gl.uniform1f(U.final.uBloomOn, bloom ? 1 : 0);
    gl.uniform1f(U.final.uBloomStrength, Math.max(0, Math.min(2, Number(look.bloomStrength ?? 0.65))));
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
    this.lastPost = { bloom, temporal, hdrFormat: this.postFormat === gl.RGBA16F ? "rgba16f" : "rgba8", historyWeight, width, height };
  }

  /** Device limits reported by the WebGL context and the browser. */
  deviceLimits() {
    const gl = this.gl;
    let maxTexture = 2048;
    try {
      if (this.isGL2) maxTexture = Number(gl.getParameter(gl.MAX_3D_TEXTURE_SIZE)) || maxTexture;
      else {
        const max2d = Number(gl.getParameter(gl.MAX_TEXTURE_SIZE)) || 2048;
        let best = 8;
        for (let r = 8; r <= 256; r++) {
          const cols = Math.ceil(Math.sqrt(r));
          if (cols * r <= max2d) best = r;
        }
        maxTexture = best;
      }
    } catch (err) { /* keep fallback */ }
    const mem = Number(navigator.deviceMemory);
    return { maxTexture, deviceMemoryGb: Number.isFinite(mem) && mem > 0 ? mem : null };
  }

  /** Sets the drawing buffer size in pixels. */
  resize(width, height) {
    const w = Math.max(2, Math.round(width));
    const h = Math.max(2, Math.round(height));
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }
    this.gl.viewport(0, 0, w, h);
    this.historyReset = true;
  }

  _make3DTexture(internalFormat, res = this.res) {
    const gl = this.gl;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_3D, tex);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_WRAP_R, gl.CLAMP_TO_EDGE);
    gl.texStorage3D(gl.TEXTURE_3D, 1, internalFormat, res, res, res);
    return tex;
  }

  _ensure3DTextures() {
    const gl = this.gl;
    if (this.fields3d) return;
    // RGBA16F is filterable in core WebGL 2 and half the memory of 32F.
    this.fields3d = this._make3DTexture(gl.RGBA16F);
    this.vel3d = this._make3DTexture(gl.RGBA16F);
    this.floatFormat = "rgba16f";
    if (gl.getError() !== gl.NO_ERROR) {
      this.fields3d = this._make3DTexture(gl.RGBA32F);
      this.vel3d = this._make3DTexture(gl.RGBA32F);
      this.floatFormat = "rgba32f";
      if (gl.getError() !== gl.NO_ERROR) throw new Error("3D float textures are not supported");
      if (!gl.getExtension("OES_texture_float_linear")) {
        for (const tex of [this.fields3d, this.vel3d]) {
          gl.bindTexture(gl.TEXTURE_3D, tex);
          gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
          gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
        }
        this.textureNote = "nearest sampling";
      }
    }
    // Half-resolution transmittance volume for the optional density self-shadow
    // march, baked from the full density field sampled at half-cell steps.
    const shadowRes = Math.max(1, this.res >> 1);
    // R16F holds one density channel in a quarter of the RGBA16F storage and
    // is filterable in core WebGL 2. Fall back to RGBA16F/32F if the driver
    // rejects it.
    gl.getError();
    this.shadow3d = this._make3DTexture(gl.R16F, shadowRes);
    this.shadowChannels = 1;
    if (gl.getError() !== gl.NO_ERROR) {
      gl.deleteTexture(this.shadow3d);
      const shadowFormat = this.floatFormat === "rgba32f" ? gl.RGBA32F : gl.RGBA16F;
      this.shadow3d = this._make3DTexture(shadowFormat, shadowRes);
      this.shadowChannels = 4;
      if (gl.getError() !== gl.NO_ERROR) {
        gl.deleteTexture(this.shadow3d);
        this.shadow3d = null;
      }
    }
    this.shadowRes = shadowRes;
    this.shadowPack = null;
    this.shadowKey = "";
  }

  // Copies the full density field so the half-resolution shadow volume can be
  // baked when the key light, absorption or shadow steps change.
  _storeShadowDensity(densityAt, res) {
    const cells = res * res * res;
    if (!this.shadowDensity || this.shadowDensity.length !== cells) this.shadowDensity = new Float32Array(cells);
    const out = this.shadowDensity;
    for (let i = 0; i < cells; i++) out[i] = Math.max(0, densityAt(i));
    this.shadowDensityRes = res;
    this.shadowKey = "";
  }

  // Nearest full-resolution density cell at a world point. The baked table is
  // half resolution and is sampled linearly by the shader, so the bake avoids
  // a trilinear read per tap and stays cheap on the worker.
  _sampleShadowDensity(px, py, pz) {
    const res = this.shadowDensityRes;
    const ix = Math.max(0, Math.min(res - 1, Math.round((px / WORLD + 0.5) * res - 0.5)));
    const iy = Math.max(0, Math.min(res - 1, Math.round((py / WORLD + 0.5) * res - 0.5)));
    const iz = Math.max(0, Math.min(res - 1, Math.round((pz / WORLD + 0.5) * res - 0.5)));
    return this.shadowDensity[ix + iy * res + iz * res * res];
  }

  // Bakes the half-resolution density self-shadow volume: for every half cell
  // the same density-weighted march toward the key light as the beauty shader,
  // stored as one transmittance value per cell.
  _buildHalfShadowVolume(light, absorb, steps, distance, strength) {
    const res = this.shadowDensityRes;
    if (!this.shadowDensity || !res || !this.shadow3d || steps <= 0 || strength <= 0) return;
    const key = [res, light[0].toFixed(4), light[1].toFixed(4), light[2].toFixed(4),
      absorb.toFixed(3), steps, distance.toFixed(3), strength.toFixed(3)].join(",");
    if (this.shadowKey === key) return;
    const gl = this.gl;
    const hr = Math.max(1, res >> 1);
    const channels = this.shadowChannels === 4 ? 4 : 1;
    if (this.shadowRes !== hr || !this.shadowPack || this.shadowPack.length !== hr * hr * hr * channels) {
      if (this.shadow3d) gl.deleteTexture(this.shadow3d);
      const shadowFormat = channels === 1 ? gl.R16F : (this.floatFormat === "rgba32f" ? gl.RGBA32F : gl.RGBA16F);
      this.shadow3d = this._make3DTexture(shadowFormat, hr);
      this.shadowRes = hr;
      this.shadowPack = new Float32Array(hr * hr * hr * channels);
    }
    const t0 = performance.now();
    const pack = this.shadowPack;
    const extent = WORLD * 1.7320508;
    const stepLen = extent * distance / steps;
    const lx = light[0], ly = light[1], lz = light[2];
    const clampStrength = Math.max(0, Math.min(1, strength));
    for (let hz = 0; hz < hr; hz++) {
      const pz = ((hz + 0.5) / hr - 0.5) * WORLD;
      for (let hy = 0; hy < hr; hy++) {
        const py = ((hy + 0.5) / hr - 0.5) * WORLD;
        for (let hx = 0; hx < hr; hx++) {
          const px = ((hx + 0.5) / hr - 0.5) * WORLD;
          let qx = px + lx * stepLen * 0.4;
          let qy = py + ly * stepLen * 0.4;
          let qz = pz + lz * stepLen * 0.4;
          let optical = 0.0;
          for (let i = 0; i < steps; i++) {
            if (qx < -HALF || qx > HALF || qy < -HALF || qy > HALF || qz < -HALF || qz > HALF) break;
            const d = Math.max(0, this._sampleShadowDensity(qx, qy, qz));
            optical += d * (1.0 + 0.8 * d) * (1.0 + 0.5 * absorb);
            qx += lx * stepLen; qy += ly * stepLen; qz += lz * stepLen;
          }
          const term = Math.exp(-optical * stepLen * absorb * 1.60);
          const o = (hx + hy * hr + hz * hr * hr) * channels;
          pack[o] = 1.0 + (term - 1.0) * clampStrength;
          if (channels === 4) {
            pack[o + 1] = 0.0;
            pack[o + 2] = 0.0;
            pack[o + 3] = 0.0;
          }
        }
      }
    }
    gl.bindTexture(gl.TEXTURE_3D, this.shadow3d);
    gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, hr, hr, hr, channels === 1 ? gl.RED : gl.RGBA, gl.FLOAT, pack);
    this.shadowKey = key;
    this.lastShadowBuildMs = performance.now() - t0;
    this.shadowBuildMsThisFrame = this.lastShadowBuildMs;
  }

  /**
   * Uploads the solver fields from wasm memory.
   * `fields` holds Float32Array views that are read, never kept.
   */
  upload(fields) {
    const { res, cells } = fields;
    if (Number.isFinite(Number(fields.pressureScale))) this.pressureScale = Math.max(Number(fields.pressureScale), 1.0e-4);
    if (res !== this.res) {
      this.res = res;
      this.cells = cells;
      this.packed = new Float32Array(cells * 4);
      if (this.isGL2) {
        const gl = this.gl;
        if (this.fields3d) {
          gl.deleteTexture(this.fields3d);
          gl.deleteTexture(this.vel3d);
        }
        if (this.shadow3d) gl.deleteTexture(this.shadow3d);
        this.fields3d = null;
        this.vel3d = null;
        this.shadow3d = null;
        this.shadowPack = null;
        this._ensure3DTextures();
      } else {
        this.cols = Math.ceil(Math.sqrt(res));
        this.rows = Math.ceil(res / this.cols);
        this.atlas = this.cols * res;
        this.packA = new Uint8Array(this.atlas * this.atlas * 4);
        this.packB = new Uint8Array(this.atlas * this.atlas * 4);
        const gl = this.gl;
        for (const tex of [this.fields2d, this.vel2d]) {
          gl.bindTexture(gl.TEXTURE_2D, tex);
          gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, this.atlas, this.atlas, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
        }
      }
    }
    const n = cells;
    if (this.isGL2) {
      const gl = this.gl;
      if (fields.fields) {
        // Already packed inside wasm: no JavaScript copy before the upload.
        gl.bindTexture(gl.TEXTURE_3D, this.fields3d);
        gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, res, res, res, gl.RGBA, gl.FLOAT, fields.fields);
        gl.bindTexture(gl.TEXTURE_3D, this.vel3d);
        gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, res, res, res, gl.RGBA, gl.FLOAT, fields.velocity);
        const packedFields = fields.fields;
        this._storeShadowDensity((i) => packedFields[i * 4], res);
        return;
      }
      const { density, temperature, velocity, fuel, age } = fields;
      const packed = this.packed;
      const ageField = age instanceof Float32Array ? age : null;
      for (let i = 0; i < n; i++) {
        packed[i * 4] = density[i];
        packed[i * 4 + 1] = temperature[i];
        packed[i * 4 + 2] = fuel[i];
        packed[i * 4 + 3] = ageField ? ageField[i] : 0;
      }
      gl.bindTexture(gl.TEXTURE_3D, this.fields3d);
      gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, res, res, res, gl.RGBA, gl.FLOAT, packed);
      for (let i = 0; i < n; i++) {
        packed[i * 4] = velocity[i * 3];
        packed[i * 4 + 1] = velocity[i * 3 + 1];
        packed[i * 4 + 2] = velocity[i * 3 + 2];
        packed[i * 4 + 3] = 0;
      }
      gl.bindTexture(gl.TEXTURE_3D, this.vel3d);
      gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, res, res, res, gl.RGBA, gl.FLOAT, packed);
      this._storeShadowDensity((i) => density[i], res);
    } else {
      const { density, temperature, velocity, fuel, age, pressure } = fields;
      this._uploadGL1(density, temperature, fuel, velocity, res, age, pressure);
    }
  }

  _uploadGL1(density, temperature, fuel, velocity, res, age, pressure) {
    const gl = this.gl;
    const { cols, atlas } = this;
    const A = this.packA;
    const B = this.packB;
    const pressureScale = Math.max(Number(this.pressureScale) || 1.0e-4, 1.0e-4);
    for (let i = 0; i < res * res * res; i++) {
      const z = Math.floor(i / (res * res));
      const rem = i - z * res * res;
      const y = Math.floor(rem / res);
      const x = rem - y * res;
      const px = (z % cols) * res + x;
      const py = Math.floor(z / cols) * res + y;
      const o = (py * atlas + px) * 4;
      A[o] = Math.round(Math.max(0, Math.min(1, density[i] / 4)) * 255);
      A[o + 1] = Math.round(Math.max(0, Math.min(1, temperature[i] / 8)) * 255);
      A[o + 2] = Math.round(Math.max(0, Math.min(1, fuel[i] / 4)) * 255);
      A[o + 3] = Math.round(Math.max(0, Math.min(1, (age instanceof Float32Array ? age[i] : 0) / 4)) * 255);
      B[o] = Math.round((Math.max(-1, Math.min(1, velocity[i * 3] / 16)) * 0.5 + 0.5) * 255);
      B[o + 1] = Math.round((Math.max(-1, Math.min(1, velocity[i * 3 + 1] / 16)) * 0.5 + 0.5) * 255);
      B[o + 2] = Math.round((Math.max(-1, Math.min(1, velocity[i * 3 + 2] / 16)) * 0.5 + 0.5) * 255);
      // Pressure AOV on WebGL 1: signed pressure divided by the solver's peak
      // absolute pressure, mapped from -1..1 to 0..1 in the velocity alpha byte.
      const p = pressure instanceof Float32Array ? pressure[i] : 0;
      B[o + 3] = Math.round((Math.max(-1, Math.min(1, p / pressureScale)) * 0.5 + 0.5) * 255);
    }
    gl.bindTexture(gl.TEXTURE_2D, this.fields2d);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, atlas, atlas, gl.RGBA, gl.UNSIGNED_BYTE, A);
    gl.bindTexture(gl.TEXTURE_2D, this.vel2d);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, atlas, atlas, gl.RGBA, gl.UNSIGNED_BYTE, B);
  }

  /** Removes the uploaded volume so a cleared scene draws only the background. */
  clearVolume() {
    this.res = 0;
    this.cells = 0;
    this.resetHistory();
  }

  /**
   * Draws one frame.
   * camera: { yaw, pitch, zoom } ; look: renderer settings ; view: 0..3
   */
  render({ camera, look, view = 0, steps = 64, shadowSteps = 2, time = 0, sprites = null, toneMap = 0, atlasQuant = false }) {
    const gl = this.gl;
    this.shadowBuildMsThisFrame = 0;
    gl.useProgram(this.program);
    const u = this.uniforms;

    // Camera basis: one effective camera shared with the viewport gizmos, so
    // the field of view, lens zoom and roll line up with the volume.
    const cam = effectiveCamera(camera, this.canvas.width, this.canvas.height);
    const yaw = camera.yaw;
    const pitch = camera.pitch;
    const zoom = Math.max(0.2, camera.zoom || 1);
    const ro = cam.eye;
    const fwd = cam.fwd;
    const right = cam.right;
    const up = cam.up;
    const aspect = cam.aspect;
    const beauty = view === 0;
    const wantPost = this.isGL2 && beauty;
    const wantMotionShutter = Math.max(0, Math.min(4, Number(look.motionShutter ?? 0) || 0));
    if (wantPost) this._ensurePostTargets(this.canvas.width, this.canvas.height, wantMotionShutter > 0);
    const postOn = wantPost && Boolean(this.postTargets && this.postTargets.ok);
    const useBloom = postOn && look.bloom !== false;
    const useTemporal = postOn && look.temporal !== false;
    // RGBA8 fallback cannot store signed velocity, so motion blur is skipped.
    const motionShutter = postOn && beauty && this.postFormat !== this.gl.RGBA8 && this.postTargets.velocity && this.postTargets.motion ? wantMotionShutter : 0;
    const lookKey = [
      look.exposure, look.emissionStrength, look.smokeAbsorption, look.smokeFireSplit, look.scatter, look.ambient,
      look.vignette, look.gamma, look.rampPos, look.lightAzimuth, look.lightElevation, ...(look.keyDirection || []), look.lookOn ? 1 : 0, look.shadeOn ? 1 : 0, ...(look.sixAlbedo || []), ...(look.sixTint || []), look.sixAnisotropy, ...(look.shadeColour || []), look.shadeColourOn ? 1 : 0,
      ...(look.bgTop || []), ...(look.bgBottom || []), look.scene, look.detail, look.soot,
      ...(look.groundA || []), ...(look.groundB || []), look.groundChecker, look.groundRoughness, look.shadowCatcher,
      look.skyHdrOn, ...(look.skyTop || []), ...(look.skyHorizon || []), ...(look.skyBottom || []), toneMap,
      JSON.stringify(look.volumeLights || []), look.selfShadow !== false ? 1 : 0,
      Math.max(0, Math.min(16, Math.round(Number(look.selfShadowSteps ?? 4)))),
      Number(look.selfShadowDistance ?? 0.65), Number(look.selfShadowStrength ?? 1.0),
      look.selfShadowHalf === true ? 1 : 0,
      Math.max(0, Math.min(4, Number(look.motionShutter ?? 0))), Number(look.frameSeconds ?? 1 / 60),
      ...(look.shadeColour || []), look.shadeColourOn ? 1 : 0, JSON.stringify(look.colourGraph?.ramp || []),
      look.flameRamp?.on ? 1 : 0, Number(look.flameRamp?.source ?? 0), Number(look.flameRamp?.scale ?? 1), JSON.stringify(look.flameRamp?.ramp || []),
    ].join(",");
    if (postOn) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.postTargets.scene.fbo);
      gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    } else {
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    }

    const az = ((look.lightAzimuth ?? -38) * Math.PI) / 180;
    const el = ((look.lightElevation ?? 46) * Math.PI) / 180;
    const kd = Array.isArray(look.keyDirection) ? look.keyDirection.map(Number) : null;
    const keyOn = kd && kd.length === 3 && Math.hypot(kd[0] || 0, kd[1] || 0, kd[2] || 0) > 1.0e-5;
    const light = keyOn ? normalize([kd[0] || 0, kd[1] || 0, kd[2] || 0]) : normalize([Math.cos(el) * Math.sin(az), Math.sin(el), Math.cos(el) * Math.cos(az)]);

    gl.uniform3fv(u.uRo, ro);
    gl.uniform3fv(u.uRight, right);
    gl.uniform3fv(u.uUp, up);
    gl.uniform3fv(u.uFwd, fwd);
    gl.uniform1f(u.uTanHalf, 1 / cam.f);
    gl.uniform1f(u.uAspect, aspect);
    gl.uniform1f(u.uExposure, look.exposure ?? 1.5);
    gl.uniform1f(u.uEmission, look.emissionStrength ?? 0.175);
    gl.uniform1f(u.uAbsorb, look.smokeAbsorption ?? 2.0);
    gl.uniform1f(u.uSplit, Math.max(0.0, Math.min(1.0, Number(look.smokeFireSplit ?? 0))));
    gl.uniform1f(u.uScatter, look.scatter ?? 1.0);
    gl.uniform1f(u.uAmbient, look.ambient ?? 0.04);
    gl.uniform1f(u.uVignette, look.vignette ?? 0.35);
    gl.uniform1f(u.uGamma, look.gamma ?? 2.2);
    gl.uniform1f(u.uRampPos, look.rampPos ?? 1.0);
    gl.uniform3fv(u.uShadeColour, Array.isArray(look.shadeColour) ? look.shadeColour : [0.82, 0.83, 0.86]);
    gl.uniform1f(u.uShadeOn, look.shadeColourOn ? 1.0 : 0.0);
    if (u.uSixAlbedo) gl.uniform3fv(u.uSixAlbedo, look.sixAlbedo || [0.88, 0.92, 0.96]);
    if (u.uSixTint) gl.uniform3fv(u.uSixTint, look.sixTint || [1, 1, 1]);
    if (u.uSixAnisotropy) gl.uniform1f(u.uSixAnisotropy, Math.max(-0.95, Math.min(0.95, Number(look.sixAnisotropy ?? 0) || 0)));
    if (u.uSixLookOn) gl.uniform1f(u.uSixLookOn, look.lookOn === false ? 0.0 : 1.0);
    if (u.uSixTintOn) gl.uniform1f(u.uSixTintOn, look.shadeColourOn ? 1.0 : 0.0);
    if (u.uSixTintColour) gl.uniform3fv(u.uSixTintColour, look.shadeColour || [0.88, 0.92, 0.96]);
    const flameRamp = look.flameRamp || {};
    const flameRampPoints = Array.isArray(flameRamp.ramp) ? flameRamp.ramp : [];
    const flameRampData = new Float32Array(16);
    for (let i = 0; i < 4; i++) {
      const pt = flameRampPoints[i];
      if (!Array.isArray(pt)) continue;
      flameRampData[i * 4] = Number(pt[0]) || 0;
      flameRampData[i * 4 + 1] = Number(pt[1]) || 0;
      flameRampData[i * 4 + 2] = Number(pt[2]) || 0;
      flameRampData[i * 4 + 3] = Number(pt[3]) || 0;
    }
    if (u.uFlameRamp) gl.uniform4fv(u.uFlameRamp, flameRampData);
    if (u.uFlameRampOn) gl.uniform1f(u.uFlameRampOn, flameRamp.on ? 1.0 : 0.0);
    if (u.uFlameRampSource) gl.uniform1f(u.uFlameRampSource, Number(flameRamp.source ?? 0));
    if (u.uFlameRampScale) gl.uniform1f(u.uFlameRampScale, Math.max(1.0e-4, Number(flameRamp.scale ?? 1000)));
    if (u.uScene) gl.uniform1f(u.uScene, look.scene === false ? 0.0 : 1.0);
    if (u.uDetail) gl.uniform1f(u.uDetail, Math.max(0, Math.min(2, Number(look.detail ?? 1.0))));
    if (u.uSoot) gl.uniform1f(u.uSoot, Math.max(0, Math.min(4, Number(look.soot ?? 1.0))));
    if (this.isGL2) {
      gl.uniform1f(u.uGroundChecker, Math.max(0, Math.min(1, Number(look.groundChecker ?? 0.85))));
      gl.uniform3fv(u.uGroundA, look.groundA ?? [0.20, 0.20, 0.22]);
      gl.uniform3fv(u.uGroundB, look.groundB ?? [0.07, 0.07, 0.08]);
      gl.uniform1f(u.uGroundRough, Math.max(0, Math.min(1, Number(look.groundRoughness ?? 0.85))));
      gl.uniform1f(u.uShadowCatcher, look.shadowCatcher ? 1.0 : 0.0);
      gl.uniform3fv(u.uSkyTop, look.skyTop ?? [0.1, 0.13, 0.17]);
      gl.uniform3fv(u.uSkyHorizon, look.skyHorizon ?? [0.12, 0.12, 0.14]);
      gl.uniform3fv(u.uSkyBottom, look.skyBottom ?? [0.03, 0.04, 0.055]);
      gl.uniform1f(u.uSkyHdrOn, look.skyHdrOn ? 1.0 : 0.0);
      const lights = (Array.isArray(look.volumeLights) ? look.volumeLights : []).slice(0, 4);
      const lp = new Float32Array(16), ld = new Float32Array(16), lc = new Float32Array(16), ls = new Float32Array(16);
      lights.forEach((l, i) => {
        const p = l.position || [0, 0, 0];
        const d = l.direction || [0, -1, 0];
        const dl = Math.hypot(d[0] || 0, d[1] || 0, d[2] || 0) || 1;
        const c = l.color || [1, 1, 1];
        lp.set([Number(p[0]) || 0, Number(p[1]) || 0, Number(p[2]) || 0, l.directional ? 1 : 0], i * 4);
        ld.set([(d[0] || 0) / dl, (d[1] || 0) / dl, (d[2] || 0) / dl, Math.max(0, Number(l.intensity) || 0)], i * 4);
        lc.set([Math.max(0, Math.min(1, Number(c[0]) || 0)), Math.max(0, Math.min(1, Number(c[1]) || 0)), Math.max(0, Math.min(1, Number(c[2]) || 0)), Math.max(1.0e-3, Number(l.falloff) || 1)], i * 4);
        ls.set([Math.max(0, Math.min(89, Number(l.angle) || 0)), Math.max(0, Math.min(4, Number(l.shadowDensity) || 0)), 0, 0], i * 4);
      });
      if (u.uVolLightCount) gl.uniform1i(u.uVolLightCount, lights.length);
      const volLightTaps = Math.max(0, Math.min(16, Math.round(Number(look.selfShadowSteps ?? 4))));
      if (u.uVolLightShadowTaps) gl.uniform1i(u.uVolLightShadowTaps, volLightTaps);
      if (u.uVolLightPos) gl.uniform4fv(u.uVolLightPos, lp);
      if (u.uVolLightDir) gl.uniform4fv(u.uVolLightDir, ld);
      if (u.uVolLightCol) gl.uniform4fv(u.uVolLightCol, lc);
      if (u.uVolLightShape) gl.uniform4fv(u.uVolLightShape, ls);
      const selfShadowSteps = look.selfShadow === false ? 0 : Math.max(0, Math.min(16, Math.round(Number(look.selfShadowSteps ?? 4))));
      if (u.uSelfShadowSteps) gl.uniform1i(u.uSelfShadowSteps, selfShadowSteps);
      if (u.uSelfShadowDistance) gl.uniform1f(u.uSelfShadowDistance, Math.max(0.05, Math.min(4, Number(look.selfShadowDistance ?? 0.65))));
      if (u.uSelfShadowStrength) gl.uniform1f(u.uSelfShadowStrength, Math.max(0, Math.min(1, Number(look.selfShadowStrength ?? 1.0))));
      const halfShadowReady = look.selfShadowHalf === true && Boolean(this.shadow3d);
      if (u.uSelfShadowHalf) gl.uniform1i(u.uSelfShadowHalf, halfShadowReady ? 1 : 0);
      if (halfShadowReady && selfShadowSteps > 0) {
        const selfShadowAbsorb = Math.max(0, Number(look.smokeAbsorption ?? 2.0));
        const selfShadowDistance = Math.max(0.05, Math.min(4, Number(look.selfShadowDistance ?? 0.65)));
        const selfShadowStrength = Math.max(0, Math.min(1, Number(look.selfShadowStrength ?? 1.0)));
        this._buildHalfShadowVolume(light, selfShadowAbsorb, selfShadowSteps, selfShadowDistance, selfShadowStrength);
      }
    }
    if (this.isGL2 && u.uFrameSeconds) gl.uniform1f(u.uFrameSeconds, Math.max(1.0e-4, Number(look.frameSeconds ?? 1 / 60)));
    if (u.uPressureScale) gl.uniform1f(u.uPressureScale, Math.max(Number(this.pressureScale) || 1.0e-4, 1.0e-4));
    gl.uniform3fv(u.uLightDir, light);
    gl.uniform3fv(u.uBgTop, look.bgTop ?? [0.1, 0.13, 0.17]);
    gl.uniform3fv(u.uBgBottom, look.bgBottom ?? [0.03, 0.04, 0.055]);
    gl.uniform1f(u.uTime, time);
    if (u.uAtlasQuant) gl.uniform1f(u.uAtlasQuant, atlasQuant ? 1 : 0);
    // WebGL 1 draws all thirteen desktop AOVs natively (no Render fallback).
    gl.uniform1i(u.uMode, view);
    if (this.isGL2) gl.uniform1i(u.uToneMap, Math.max(0, Math.min(3, Math.round(toneMap) || 0)));

    gl.clearColor(0.02, 0.025, 0.035, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);

    if (this.isGL2) {
      gl.uniform1i(u.uSteps, Math.max(8, Math.min(160, steps)));
      gl.uniform1i(u.uShadowSteps, Math.max(0, Math.min(4, shadowSteps)));
      if (this.res > 0 && this.fields3d) {
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_3D, this.fields3d);
        gl.uniform1i(u.uFields, 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_3D, this.vel3d);
        gl.uniform1i(u.uVel, 1);
        if (this.shadow3d) {
          gl.activeTexture(gl.TEXTURE2);
          gl.bindTexture(gl.TEXTURE_3D, this.shadow3d);
          gl.uniform1i(u.uShadowFields, 2);
        }
      }
      gl.bindVertexArray(this.vao);
      if (motionShutter > 0 && postOn && this.postTargets.velocity && this.postTargets.velocity.ok) {
        // Velocity/depth pass for motion blur, then back to the beauty target.
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.postTargets.velocity.fbo);
        gl.viewport(0, 0, this.canvas.width, this.canvas.height);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.uniform1i(u.uMode, 11);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.postTargets.scene.fbo);
        gl.viewport(0, 0, this.canvas.width, this.canvas.height);
        gl.clearColor(0.02, 0.025, 0.035, 1);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.uniform1i(u.uMode, view);
      }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.bindVertexArray(null);
      const drawSprites = (sprites && sprites.count > 0 && sprites.data && sprites.data.length >= sprites.count * 11) ? () => {
        const su = this.spriteUniforms;
        gl.useProgram(this.spriteProgram);
        gl.uniform3fv(su.uRo, ro);
        gl.uniform3fv(su.uRight, right);
        gl.uniform3fv(su.uUp, up);
        gl.uniform3fv(su.uFwd, fwd);
        gl.uniform1f(su.uTanHalf, 1 / cam.f);
        gl.uniform1f(su.uAspect, aspect);
        gl.uniform1f(su.uExposure, look.exposure ?? 1.5);
        gl.uniform1f(su.uGamma, look.gamma ?? 2.2);
        gl.bindVertexArray(this.spriteVao);
        gl.bindBuffer(gl.ARRAY_BUFFER, this.spriteBuffer);
        gl.bufferData(gl.ARRAY_BUFFER, sprites.data, gl.DYNAMIC_DRAW);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, Math.min(sprites.count, Math.floor(sprites.data.length / 11)));
        gl.disable(gl.BLEND);
        gl.bindVertexArray(null);
        gl.useProgram(this.program);
      } : null;
      if (postOn) {
        this._finishPost(this.canvas.width, this.canvas.height, look, useBloom, useTemporal, `${yaw},${pitch},${zoom},${cam.fov},${cam.roll},${cam.lensZoom},${lookKey}`, motionShutter, drawSprites);
      } else if (drawSprites) {
        drawSprites();
      }
    } else {
      gl.uniform1f(u.uRes, this.res || 1);
      gl.uniform1f(u.uCols, this.cols || 1);
      gl.uniform1f(u.uAtlas, this.atlas || 1);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.fields2d);
      gl.uniform1i(u.uFields, 0);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, this.vel2d);
      gl.uniform1i(u.uVel, 1);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.enableVertexAttribArray(this.aPos);
      gl.vertexAttribPointer(this.aPos, 2, gl.FLOAT, false, 0, 0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    this._drawMeshOverlay(look.meshOverlay);
  }
}

// Desktop Six Point terms (look.rs + raymarch.wgsl mode 9): light direction,
// albedo, scatter tint and Henyey-Greenstein phase for one camera ray. The
// shader uses the same uniforms and the same maths; check-web compares this
// number to number with the Rust fixture in openember-render::look.
export function sixPointTerms(look, ray) {
  const az = ((look.lightAzimuth ?? -38) * Math.PI) / 180;
  const el = ((look.lightElevation ?? 46) * Math.PI) / 180;
  const kd = Array.isArray(look.keyDirection) ? look.keyDirection.map(Number) : null;
  const keyOn = kd && kd.length === 3 && Math.hypot(kd[0] || 0, kd[1] || 0, kd[2] || 0) > 1.0e-5;
  const light = keyOn ? normalize([kd[0] || 0, kd[1] || 0, kd[2] || 0]) : normalize([Math.cos(el) * Math.sin(az), Math.sin(el), Math.cos(el) * Math.cos(az)]);
  const rd = normalize(Array.isArray(ray) ? ray.map(Number) : [0, 0, -1]);
  const cosine = rd[0] * light[0] + rd[1] * light[1] + rd[2] * light[2];
  const g = Math.max(-0.95, Math.min(0.95, Number(look.sixAnisotropy ?? 0) || 0));
  const base = 0.55 + 0.45 * Math.max(cosine, 0);
  const phase = Math.abs(g) < 1.0e-5 ? base : base * ((1 - g * g) / Math.pow(Math.max(1 + g * g - 2 * g * cosine, 1.0e-4), 1.5));
  const albedo = look.shadeColourOn ? (look.shadeColour || [0.88, 0.92, 0.96]) : ((look.shadeOn || look.lookOn !== false) ? (look.sixAlbedo || [0.88, 0.92, 0.96]) : [0.66, 0.68, 0.72]);
  const tint = look.sixTint || [1, 1, 1];
  return { light, ray: rd, cosine, phase, albedo: albedo.slice(), tint: tint.slice(), anisotropy: g, lit1: albedo.map((v, i) => v * tint[i] * phase) };
}

function normalize(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
}

function cross(a, b) {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}
