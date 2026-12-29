//! Deterministic particle flight: emission, birth shape, initial speed,
//! forces, colliders and bounds.
//!
//! A puff is not a body in the grid solver: it is placed from its age, the
//! same way on every frame. This module walks its flight in fixed steps so a
//! given seed, time and environment always gives the same position.

use crate::CompiledForce;
use crate::masks::CompiledMask;
use crate::params::{
    ColliderKind, ColliderParams, ForceFalloff, ForceKind, ParticleBlend, ParticleBounds,
    ParticleEmissionStyle, ParticleParams, ParticleSpawnShape, ParticleSpeedType, ShapeKind,
};
use crate::sample::shape;

/// Steps per second the puff flight is walked in.
const STEP_HZ: f32 = 60.0;
/// Most steps one puff may take, so a long life stays cheap.
const MAX_STEPS: u32 = 1_200;

/// One puff of a particle emitter, placed for one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Puff {
    /// Centre in metres from the box centre.
    pub at: [f32; 3],
    /// Radius in metres.
    pub radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    pub life: f32,
    /// Active age in seconds; it pauses while the puff is frozen.
    pub age_seconds: f32,
    /// Velocity in metres per second.
    pub velocity: [f32; 3],
    /// Still frozen, so it holds at its birth point and injects nothing.
    pub frozen: bool,
}

/// One sprite of a particle emitter: where it is, how big, and where it sits
/// in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePuff {
    /// Centre in metres from the box centre.
    pub at: [f32; 3],
    /// Radius in metres, already scaled by the size over life.
    pub radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    pub life: f32,
    /// Active age in seconds; it pauses while the puff is frozen.
    pub age_seconds: f32,
    /// Colour over life at this point.
    pub colour: [f32; 3],
    /// Opacity at this point, 0 to 1.
    pub opacity: f32,
    /// Blend mode of the sprite.
    pub blend: ParticleBlend,
    /// Velocity in metres per second.
    pub velocity: [f32; 3],
}

/// Every puff of a particle emitter at `time`, for the sprite pass.
pub fn sprite_puffs(params: &ParticleParams, time: f32) -> Vec<SpritePuff> {
    sprite_puffs_with_env(params, time, &[], &[], &[], None)
}

/// Every puff of a particle emitter with its linked mesh samples, forces,
/// colliders and box bounds. The simulation and the viewport share it, so both
/// see the same positions for the same time and seed.
pub fn sprite_puffs_with_env(
    params: &ParticleParams,
    time: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
) -> Vec<SpritePuff> {
    sprite_puffs_with_scene(params, time, samples, forces, colliders, bounds, &[])
}

/// As [`sprite_puffs_with_scene`], including the emitter's masks so an
/// unfreeze-on-mask row can act on frozen puffs.
pub fn sprite_puffs_with_scene(
    params: &ParticleParams,
    time: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    masks: &[CompiledMask],
) -> Vec<SpritePuff> {
    puffs_with_env(params, time, samples, forces, colliders, bounds, masks)
        .into_iter()
        .map(|puff| SpritePuff {
            at: puff.at,
            radius: puff.radius,
            life: puff.life,
            age_seconds: puff.age_seconds,
            colour: params.sprite_colour_at(puff.life),
            opacity: params.opacity_at(puff.life),
            blend: params.blend,
            velocity: puff.velocity,
        })
        .collect()
}

/// Every puff of a particle emitter at `time`, in seconds, with its environment.
///
/// Each puff starts at a deterministic sample point on the spawn shape, flies
/// with its own initial speed inside the cone, and is integrated with drag,
/// gravity, the linked forces and the colliders over its age. The same seed,
/// time and environment always give the same cloud.
pub(crate) fn puffs_with_env(
    params: &ParticleParams,
    time: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    masks: &[CompiledMask],
) -> Vec<Puff> {
    let mut out = Vec::new();
    let (life_min, life_max) = params.lifetime_range();
    let (size_min, size_max) = params.size_range();
    let sample_time = if params.subframe_emission {
        time
    } else {
        (time * STEP_HZ).floor() / STEP_HZ
    };
    if params.continuous_emission {
        let count = params.live_count();
        for index in 0..count {
            let r_life = hash_unit(params.seed, index, 11);
            let life = life_min + (life_max - life_min) * r_life;
            let timing = hash_unit(params.seed, index, 12) - 0.5;
            let phase = (index as f32 / count as f32
                + timing * params.timing_randomness.max(0.0) / count as f32)
                .rem_euclid(1.0);
            let age = (sample_time / life.max(0.05) + phase).rem_euclid(1.0) * life;
            if let Some(puff) = fly(
                params,
                index,
                age,
                life,
                size_min,
                size_max,
                samples,
                forces,
                colliders,
                bounds,
                masks,
                time - age,
                false,
            ) {
                out.push(puff);
            }
        }
    }
    if params.burst_emission {
        let count = params
            .burst_size
            .clamp(1, crate::params::PARTICLE_COUNT_MAX);
        for index in 0..count {
            let r_life = hash_unit(params.seed, index, 21);
            let life = life_min + (life_max - life_min) * r_life;
            let timing = (hash_unit(params.seed, index, 22) - 0.5)
                * params.timing_randomness.max(0.0)
                * (1.0 / STEP_HZ);
            let age = sample_time - params.burst_time - timing;
            if age < 0.0 || age > life {
                continue;
            }
            if let Some(puff) = fly(
                params,
                1_000_000 + index,
                age,
                life,
                size_min,
                size_max,
                samples,
                forces,
                colliders,
                bounds,
                masks,
                params.burst_time + timing,
                true,
            ) {
                out.push(puff);
            }
        }
    }
    out
}

/// Flies one puff from its birth to `age`.
#[allow(clippy::too_many_arguments)]
fn fly(
    params: &ParticleParams,
    index: u32,
    age: f32,
    life: f32,
    size_min: f32,
    size_max: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    masks: &[CompiledMask],
    birth_time: f32,
    burst: bool,
) -> Option<Puff> {
    let mut at = spawn_point(params, index, samples, burst);
    let mut velocity = initial_velocity(params, index);
    let steps = ((age * STEP_HZ).ceil() as u32).min(MAX_STEPS);
    let dt = if steps == 0 { 0.0 } else { age / steps as f32 };
    let (freeze_speed, unfreeze_speed) = params.speed_freeze_range();
    let mut frozen = params.emit_frozen;
    // True when the puff was stopped by the speed freeze threshold rather
    // than emitted frozen. A speed-held puff lets forces act on its velocity
    // so it can rise above the unfreeze threshold and move again.
    let mut held_by_speed = false;
    let mut unfrozen_at = 0.0f32;
    for step in 0..steps {
        let now = birth_time + step as f32 * dt;
        // A puff that is already slower than the freeze speed holds before
        // its first step, so a below-threshold birth does not drift.
        if !frozen && freeze_speed > 0.0 && speed_of(&velocity) < freeze_speed {
            frozen = true;
            held_by_speed = true;
        }
        if frozen {
            let speed_due =
                held_by_speed && freeze_speed > 0.0 && speed_of(&velocity) > unfreeze_speed;
            let reason = speed_due || unfreeze_due(params, at, forces, masks, colliders);
            if reason {
                frozen = false;
                held_by_speed = false;
                unfrozen_at = step as f32 * dt;
            } else {
                if held_by_speed {
                    let mut held = at;
                    crate::params::particle_step(
                        &mut held,
                        &mut velocity,
                        params.drag,
                        params.gravity,
                        dt,
                    );
                    apply_forces(&mut at, &mut velocity, forces, now, dt);
                }
                continue;
            }
        }
        let prev = at;
        crate::params::particle_step(&mut at, &mut velocity, params.drag, params.gravity, dt);
        apply_forces(&mut at, &mut velocity, forces, now, dt);
        if !resolve_colliders(&mut at, &mut velocity, params, colliders, bounds, prev).alive {
            return None;
        }
        if freeze_speed > 0.0 && speed_of(&velocity) < freeze_speed {
            frozen = true;
            held_by_speed = true;
        }
    }
    let active_age = if params.emit_frozen && params.pause_until_unfreeze {
        (age - unfrozen_at).max(0.0)
    } else {
        age
    };
    let life_fraction = if params.emit_frozen && params.pause_until_unfreeze && frozen {
        0.0
    } else {
        (active_age / life.max(0.05)).clamp(0.0, 1.0)
    };
    let r_size = hash_unit(params.seed, index, 31);
    let size = size_min + (size_max - size_min) * r_size;
    Some(Puff {
        at,
        radius: (size * params.size_at(life_fraction)).max(1.0e-4),
        life: life_fraction,
        age_seconds: life_fraction * life,
        velocity,
        frozen,
    })
}

/// Length of a velocity vector in metres per second.
fn speed_of(velocity: &[f32; 3]) -> f32 {
    (velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2]).sqrt()
}

/// Whether a frozen puff should unfreeze now: a force threshold, a mask
/// intersection or a collider contact.
fn unfreeze_due(
    params: &ParticleParams,
    at: [f32; 3],
    forces: &[CompiledForce],
    masks: &[CompiledMask],
    colliders: &[ColliderParams],
) -> bool {
    if params.unfreeze_min_sim_force > 0.0
        && force_strength_at(forces, at, true) > params.unfreeze_min_sim_force
    {
        return true;
    }
    if params.unfreeze_min_particles_force > 0.0
        && force_strength_at(forces, at, false) > params.unfreeze_min_particles_force
    {
        return true;
    }
    if params.unfreeze_on_mask
        && masks
            .iter()
            .any(|mask| shape::weight(&mask.shape, at) > 0.0)
    {
        return true;
    }
    if params.unfreeze_on_collision {
        for collider in colliders {
            let mut probe_at = at;
            let mut probe_velocity = [0.0; 3];
            let hit = hit_collider(&mut probe_at, &mut probe_velocity, params, collider, at);
            if hit.killed || hit.hit {
                return true;
            }
        }
    }
    false
}

/// Sum of the active force weights at one point: volumetric forces when
/// `volume` is true, particle forces otherwise.
fn force_strength_at(forces: &[CompiledForce], at: [f32; 3], volume: bool) -> f32 {
    let mut sum = 0.0;
    for force in forces {
        let relevant = if volume {
            force.mode.hits_volume()
        } else {
            force.mode.hits_particles()
        };
        if !relevant || force.strength == 0.0 {
            continue;
        }
        sum += force.strength.abs() * force_weight(force, at);
    }
    sum
}

/// A deterministic number in 0..1 for one particle and one purpose.
fn hash_unit(seed: u64, index: u32, salt: u64) -> f32 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index as u64)
        .wrapping_mul(0xBF58_476D_1CE4_E5B9)
        .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f32 / (1u64 << 53) as f32
}

/// The birth position of one puff on the spawn shape.
///
/// When a Shape node is linked to the emitter, the puffs are born on that
/// shape itself: its primitive kind (box, sphere, cylinder, cone, torus, plane,
/// capsule or mesh), its placement, rotation and scale stand in for the Spawn
/// shape row, the EmberGen way. Without a linked shape the node's own Spawn
/// shape fallback is used, exactly as before.
fn spawn_point(params: &ParticleParams, index: u32, samples: &[[f32; 3]], burst: bool) -> [f32; 3] {
    if params.linked_shape {
        return linked_spawn_point(params, index, samples, burst);
    }
    let origin = params.shape.position;
    let scale = if params.shape.scale.is_finite() && params.shape.scale > 1.0e-4 {
        params.shape.scale
    } else {
        1.0
    };
    let mut local = [0.0f32; 3];
    match params.spawn_shape {
        ParticleSpawnShape::Point => {}
        ParticleSpawnShape::Box => {
            let mut p = [
                hash_unit(params.seed, index, 41) - 0.5,
                hash_unit(params.seed, index, 42) - 0.5,
                hash_unit(params.seed, index, 43) - 0.5,
            ];
            if params.spawn_on_surface {
                let axis = (hash_unit(params.seed, index, 44) * 3.0).floor().min(2.0) as usize;
                p[axis] = if hash_unit(params.seed, index, 45) < 0.5 {
                    -0.5
                } else {
                    0.5
                };
            }
            local = [
                p[0] * params.shape.size[0] * scale,
                p[1] * params.shape.size[1] * scale,
                p[2] * params.shape.size[2] * scale,
            ];
        }
        ParticleSpawnShape::Sphere => {
            let dir = random_unit_sphere(params.seed, index);
            let radius = params.shape.radius.max(0.0) * scale;
            let r = if params.spawn_on_surface {
                radius
            } else {
                radius * hash_unit(params.seed, index, 46).cbrt()
            };
            local = [dir[0] * r, dir[1] * r, dir[2] * r];
        }
        ParticleSpawnShape::MeshSurface => {
            if !samples.is_empty() {
                let n = samples.len() as u32;
                let pick = ((hash_unit(params.seed, index, 47) * n as f32) as u32).min(n - 1);
                local = samples[pick as usize];
            } else if params.shape.mesh.active() || params.shape.kind == ShapeKind::Sphere {
                let dir = random_unit_sphere(params.seed, index);
                let radius = params.shape.radius.max(0.0) * scale;
                local = [dir[0] * radius, dir[1] * radius, dir[2] * radius];
            }
        }
    }
    if params.spawn_shape != ParticleSpawnShape::MeshSurface || samples.is_empty() {
        local = rotate_shape(params.shape.rotation, local);
    }
    let jitter = scattering(params, index, burst);
    [
        origin[0] + local[0] + jitter[0],
        origin[1] + local[1] + jitter[1],
        origin[2] + local[2] + jitter[2],
    ]
}

/// The deterministic emission-style scatter around the spawn point, in metres.
fn scattering(params: &ParticleParams, index: u32, burst: bool) -> [f32; 3] {
    let jitter: [f32; 3] = match params.emission_style {
        ParticleEmissionStyle::Regular => scatter(params.seed, index),
        ParticleEmissionStyle::Entangled => {
            let group = index / params.entanglement_count.max(2);
            let base = scatter(params.seed, group + 500_000);
            let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            let spread = params.spread.max(0.0);
            [
                base[0] + side * 0.25 * spread,
                base[1] + side * 0.15 * spread,
                base[2] - side * 0.25 * spread,
            ]
        }
        ParticleEmissionStyle::Clumped => {
            let group = index / params.clumped_count.max(1);
            let clump = scatter(params.seed, group + 900_000);
            let radius = params.clump_size.max(0.0);
            let inner = scatter(params.seed, index + 1_500_000);
            [
                clump[0] * radius + inner[0] * params.spread.max(0.0) * 0.15,
                clump[1] * radius + inner[1] * params.spread.max(0.0) * 0.15,
                clump[2] * radius + inner[2] * params.spread.max(0.0) * 0.15,
            ]
        }
    };
    let burst_jitter = if burst {
        [
            (hash_unit(params.seed, index, 48) - 0.5) * params.spread.max(0.0),
            (hash_unit(params.seed, index, 49) - 0.5) * params.spread.max(0.0),
            (hash_unit(params.seed, index, 50) - 0.5) * params.spread.max(0.0),
        ]
    } else {
        [0.0; 3]
    };
    let spread = params.spread.max(0.0) * 0.35;
    [
        jitter[0] * spread + burst_jitter[0],
        jitter[1] * spread + burst_jitter[1],
        jitter[2] * spread + burst_jitter[2],
    ]
}

/// The birth position on the linked Shape node, in world metres.
///
/// The point is drawn in the shape's own local space, on its surface when
/// `spawn_on_surface` is set or inside its volume otherwise, then turned by the
/// shape rotation, scaled and moved to the shape position. A mesh shape draws
/// from the surface samples the compiler resolved, and falls back to its
/// primitive when the samples are missing.
fn linked_spawn_point(
    params: &ParticleParams,
    index: u32,
    samples: &[[f32; 3]],
    burst: bool,
) -> [f32; 3] {
    let shape = &params.shape;
    let scale = if shape.scale.is_finite() && shape.scale > 1.0e-4 {
        shape.scale
    } else {
        1.0
    };
    let surface = params.spawn_on_surface;
    let mut local = if shape.mesh.active() && !samples.is_empty() {
        let n = samples.len() as u32;
        let pick = ((hash_unit(params.seed, index, 71) * n as f32) as u32).min(n - 1);
        samples[pick as usize]
    } else {
        match shape.kind {
            ShapeKind::Box => {
                let mut p = [
                    hash_unit(params.seed, index, 72) - 0.5,
                    hash_unit(params.seed, index, 73) - 0.5,
                    hash_unit(params.seed, index, 74) - 0.5,
                ];
                if surface {
                    let axis = (hash_unit(params.seed, index, 75) * 3.0).floor().min(2.0) as usize;
                    p[axis] = if hash_unit(params.seed, index, 76) < 0.5 {
                        -0.5
                    } else {
                        0.5
                    };
                }
                [
                    p[0] * shape.size[0],
                    p[1] * shape.size[1],
                    p[2] * shape.size[2],
                ]
            }
            ShapeKind::Sphere => {
                let dir = random_unit_sphere(params.seed, index);
                let radius = shape.radius.max(0.0);
                let r = if surface {
                    radius
                } else {
                    radius * hash_unit(params.seed, index, 77).cbrt()
                };
                [dir[0] * r, dir[1] * r, dir[2] * r]
            }
            ShapeKind::Cylinder => {
                let radius = shape.radius.max(0.0);
                let half = shape.height * 0.5;
                let angle = hash_unit(params.seed, index, 78) * std::f32::consts::TAU;
                let (y, r) = if surface {
                    // Pick the wall or a cap by area so the surface is even.
                    let wall = std::f32::consts::TAU * radius * (shape.height * 2.0).max(0.0);
                    let caps = std::f32::consts::PI * radius * radius * 2.0;
                    let total = wall + caps;
                    let pick = hash_unit(params.seed, index, 79) * total.max(1.0e-6);
                    if pick < wall {
                        (
                            (hash_unit(params.seed, index, 80) - 0.5) * shape.height,
                            radius,
                        )
                    } else {
                        (
                            if hash_unit(params.seed, index, 81) < 0.5 {
                                -half
                            } else {
                                half
                            },
                            radius * hash_unit(params.seed, index, 82).sqrt(),
                        )
                    }
                } else {
                    (
                        (hash_unit(params.seed, index, 80) - 0.5) * shape.height,
                        radius * hash_unit(params.seed, index, 82).sqrt(),
                    )
                };
                [r * angle.cos(), y, r * angle.sin()]
            }
            ShapeKind::Cone => {
                let half = shape.height * 0.5;
                let t = hash_unit(params.seed, index, 78);
                let y = -half + t * shape.height;
                let ring = shape.radius.max(0.0) * (1.0 - t);
                let r = if surface {
                    ring
                } else {
                    ring * hash_unit(params.seed, index, 82).sqrt()
                };
                let angle = hash_unit(params.seed, index, 79) * std::f32::consts::TAU;
                [r * angle.cos(), y, r * angle.sin()]
            }
            ShapeKind::Ring => {
                let inner = shape.ring_inner.max(0.0);
                let outer = inner + shape.ring_width.max(0.0);
                let half = shape.ring_thickness.max(0.0) * 0.5;
                let angle = hash_unit(params.seed, index, 78) * std::f32::consts::TAU;
                let r = if surface {
                    if hash_unit(params.seed, index, 79) < 0.5 {
                        inner
                    } else {
                        outer
                    }
                } else {
                    inner + (outer - inner) * hash_unit(params.seed, index, 82)
                };
                let y = (hash_unit(params.seed, index, 80) - 0.5) * 2.0 * half;
                [r * angle.cos(), y, r * angle.sin()]
            }
            ShapeKind::Torus => {
                let theta = hash_unit(params.seed, index, 78) * std::f32::consts::TAU;
                let phi = hash_unit(params.seed, index, 79) * std::f32::consts::TAU;
                let minor = shape.minor_radius.max(0.0);
                let tube = if surface {
                    minor
                } else {
                    minor * hash_unit(params.seed, index, 82).cbrt()
                };
                let r = shape.major_radius + tube * phi.cos();
                [r * theta.cos(), tube * phi.sin(), r * theta.sin()]
            }
            ShapeKind::Plane => {
                let thickness = shape.shell.max(0.01);
                let y = if surface {
                    if hash_unit(params.seed, index, 76) < 0.5 {
                        -0.5
                    } else {
                        0.5
                    }
                } else {
                    hash_unit(params.seed, index, 73) - 0.5
                };
                [
                    (hash_unit(params.seed, index, 72) - 0.5) * shape.size[0],
                    y * thickness,
                    (hash_unit(params.seed, index, 74) - 0.5) * shape.size[2],
                ]
            }
            ShapeKind::Capsule => {
                let radius = shape.radius.max(0.0);
                let half = shape.height * 0.5;
                let dir = random_unit_sphere(params.seed, index);
                if surface {
                    let shaft = std::f32::consts::TAU * radius * (shape.height * 2.0).max(0.0);
                    let caps = 4.0 * std::f32::consts::PI * radius * radius;
                    if hash_unit(params.seed, index, 79) * (shaft + caps).max(1.0e-6) < shaft {
                        let angle = hash_unit(params.seed, index, 78) * std::f32::consts::TAU;
                        let y = (hash_unit(params.seed, index, 80) - 0.5) * shape.height;
                        [radius * angle.cos(), y, radius * angle.sin()]
                    } else {
                        let cap_y = if hash_unit(params.seed, index, 81) < 0.5 {
                            -half
                        } else {
                            half
                        };
                        [dir[0] * radius, cap_y + dir[1] * radius, dir[2] * radius]
                    }
                } else {
                    let shaft_share = shape.height.max(0.0)
                        / (shape.height.max(0.0) + 4.0 / 3.0 * radius).max(1.0e-6);
                    if hash_unit(params.seed, index, 79) < shaft_share {
                        let angle = hash_unit(params.seed, index, 78) * std::f32::consts::TAU;
                        let r = radius * hash_unit(params.seed, index, 82).sqrt();
                        let y = (hash_unit(params.seed, index, 80) - 0.5) * shape.height;
                        [r * angle.cos(), y, r * angle.sin()]
                    } else {
                        let cap_y = if hash_unit(params.seed, index, 81) < 0.5 {
                            -half
                        } else {
                            half
                        };
                        let r = radius * hash_unit(params.seed, index, 82).cbrt();
                        [dir[0] * r, cap_y + dir[1] * r, dir[2] * r]
                    }
                }
            }
        }
    };
    local = [local[0] * scale, local[1] * scale, local[2] * scale];
    let local = rotate_shape(shape.rotation, local);
    let jitter = scattering(params, index, burst);
    [
        shape.position[0] + local[0] + jitter[0],
        shape.position[1] + local[1] + jitter[1],
        shape.position[2] + local[2] + jitter[2],
    ]
}

/// A deterministic point in the unit ball.
fn random_unit_sphere(seed: u64, index: u32) -> [f32; 3] {
    let z = hash_unit(seed, index, 51) * 2.0 - 1.0;
    let a = hash_unit(seed, index, 52) * std::f32::consts::TAU;
    let r = (1.0 - z * z).max(0.0).sqrt();
    [r * a.cos(), r * a.sin(), z]
}

/// Turns a local offset by the shape rotation.
fn rotate_shape(degrees: [f32; 3], local: [f32; 3]) -> [f32; 3] {
    let m = shape::rotation_matrix(degrees);
    [
        m[0][0] * local[0] + m[0][1] * local[1] + m[0][2] * local[2],
        m[1][0] * local[0] + m[1][1] * local[1] + m[1][2] * local[2],
        m[2][0] * local[0] + m[2][1] * local[1] + m[2][2] * local[2],
    ]
}

/// The initial velocity of one puff.
fn initial_velocity(params: &ParticleParams, index: u32) -> [f32; 3] {
    let (min, max) = params.speed_range();
    let speed = min + (max - min) * hash_unit(params.seed, index, 61);
    let mut axis = unit(params.velocity);
    if axis == [0.0; 3] {
        axis = [0.0, 1.0, 0.0];
    }
    let direction = match params.speed_type {
        ParticleSpeedType::None => [0.0; 3],
        ParticleSpeedType::Range => axis,
        ParticleSpeedType::Cone => {
            let spread = params.cone_spreading.clamp(0.0, 180.0).to_radians();
            if spread <= 1.0e-4 {
                axis
            } else {
                let up = if axis[1].abs() > 0.99 {
                    [1.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0]
                };
                let side = normalise(cross(up, axis));
                let lift = normalise(cross(axis, side));
                let cos_max = spread.cos();
                let cos_angle = 1.0 - hash_unit(params.seed, index, 62) * (1.0 - cos_max);
                let sin_angle = (1.0 - cos_angle * cos_angle).max(0.0).sqrt();
                let phi = hash_unit(params.seed, index, 63) * std::f32::consts::TAU;
                let fill = 1.0 - params.cone_filling.clamp(0.0, 1.0) * 0.75;
                let radial = sin_angle * fill;
                normalise([
                    axis[0] * cos_angle + (side[0] * phi.cos() + lift[0] * phi.sin()) * radial,
                    axis[1] * cos_angle + (side[1] * phi.cos() + lift[1] * phi.sin()) * radial,
                    axis[2] * cos_angle + (side[2] * phi.cos() + lift[2] * phi.sin()) * radial,
                ])
            }
        }
    };
    [
        direction[0] * speed,
        direction[1] * speed,
        direction[2] * speed,
    ]
}

/// Applies every linked force to one puff for one step.
fn apply_forces(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    forces: &[CompiledForce],
    time: f32,
    dt: f32,
) {
    if dt <= 0.0 {
        return;
    }
    for force in forces {
        if force.strength == 0.0
            || !force.mode.hits_particles()
            || force.mask.velocity.iter().all(|&on| !on)
        {
            continue;
        }
        let weight = force_weight(force, *at);
        if weight <= 0.0 {
            continue;
        }
        let strength = force.strength * weight;
        let mut delta = [0.0f32; 3];
        match force.kind {
            ForceKind::Wind => {
                delta = [
                    force.axis[0] * strength,
                    force.axis[1] * strength,
                    force.axis[2] * strength,
                ];
            }
            ForceKind::Drag => {
                let damping = (-strength.abs() * dt).exp();
                velocity[0] *= damping;
                velocity[1] *= damping;
                velocity[2] *= damping;
            }
            ForceKind::Vortex => {
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let axis = unit(force.axis);
                let swirl = cross(axis, rel);
                let radius = force.radius.max(0.05);
                let swirl_len = (swirl[0] * swirl[0] + swirl[1] * swirl[1] + swirl[2] * swirl[2])
                    .sqrt()
                    .max(1.0e-4);
                let swirl_weight = (radius / (radius + swirl_len * 0.5)).min(1.0);
                for axis_i in 0..3 {
                    delta[axis_i] += swirl[axis_i] / swirl_len * strength * swirl_weight;
                    delta[axis_i] += rel[axis_i] / radius.max(1.0e-4) * force.pull * strength;
                }
            }
            ForceKind::Turbulence => {
                let scale = force.scale.max(0.01);
                let p = [
                    at[0] / scale + time * force.speed,
                    at[1] / scale - time * force.speed * 0.7,
                    at[2] / scale + time * force.speed * 0.4,
                ];
                delta = noise_vector(p, force.seed);
                let amp = strength * 0.5;
                delta = [delta[0] * amp, delta[1] * amp, delta[2] * amp];
            }
            ForceKind::Point => {
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let distance = (rel[0] * rel[0] + rel[1] * rel[1] + rel[2] * rel[2])
                    .sqrt()
                    .max(1.0e-4);
                let radius = force.radius.max(0.05);
                let falloff = match force.falloff_mode {
                    ForceFalloff::Linear => (1.0 - distance / radius).clamp(0.0, 1.0),
                    ForceFalloff::InverseSquare => 1.0 / (1.0 + (distance / radius).powi(2)),
                    ForceFalloff::Smooth => {
                        let x = (1.0 - distance / radius).clamp(0.0, 1.0);
                        x * x * (3.0 - 2.0 * x)
                    }
                };
                let sign = if force.attract { -1.0 } else { 1.0 };
                let amount = strength * falloff * sign;
                for axis_i in 0..3 {
                    delta[axis_i] += rel[axis_i] / distance * amount;
                }
            }
            ForceKind::Line => {
                // A push along the axis, strongest on the line itself. The
                // same math the solver's force pass runs.
                let axis = unit(force.axis);
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let along = rel[0] * axis[0] + rel[1] * axis[1] + rel[2] * axis[2];
                if along.abs() <= force.length.max(1.0e-4) {
                    let radial = [
                        rel[0] - axis[0] * along,
                        rel[1] - axis[1] * along,
                        rel[2] - axis[2] * along,
                    ];
                    let distance =
                        (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2])
                            .sqrt();
                    let t = (distance / force.radius.max(1.0e-4)).clamp(0.0, 1.0);
                    let w = falloff_amount(force.falloff_mode, t) * weight;
                    delta = [
                        axis[0] * strength * w,
                        axis[1] * strength * w,
                        axis[2] * strength * w,
                    ];
                }
            }
            ForceKind::Toroidal => {
                // A swirl around a ring, with a pull towards the ring.
                let axis = unit(force.axis);
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let along = rel[0] * axis[0] + rel[1] * axis[1] + rel[2] * axis[2];
                let radial = [
                    rel[0] - axis[0] * along,
                    rel[1] - axis[1] * along,
                    rel[2] - axis[2] * along,
                ];
                let ring = safe_normal(radial);
                let nearest = [
                    force.centre[0] + ring[0] * force.radius,
                    force.centre[1] + ring[1] * force.radius,
                    force.centre[2] + ring[2] * force.radius,
                ];
                let to_ring = [nearest[0] - at[0], nearest[1] - at[1], nearest[2] - at[2]];
                let tube = (force.radius * 0.5).max(1.0e-4);
                let distance =
                    (to_ring[0] * to_ring[0] + to_ring[1] * to_ring[1] + to_ring[2] * to_ring[2])
                        .sqrt();
                let t = (distance / tube).clamp(0.0, 1.0);
                let w = falloff_amount(force.falloff_mode, t) * weight;
                let tangent = safe_normal(cross(axis, ring));
                let pull = safe_normal(to_ring);
                for axis_i in 0..3 {
                    delta[axis_i] += tangent[axis_i] * strength * force.swirl * w;
                    delta[axis_i] += pull[axis_i] * strength * force.pull * w;
                }
            }
            ForceKind::VectorField => {
                // A fixed field of directions, the same every frame.
                let field = noise_direction(*at, force.scale, force.octaves, 0.0, 0.0, force.seed);
                delta = [
                    field[0] * strength,
                    field[1] * strength,
                    field[2] * strength,
                ];
            }
            ForceKind::Vorticles => {
                // A seeded set of small vortices, the same every frame.
                let count = force.vorticles.min(32);
                if count > 0 {
                    let mut sum = [0.0f32; 3];
                    for i in 0..count {
                        let centre = [
                            force.centre[0] + hash_signed(force.seed, i * 3 + 1) * force.size[0],
                            force.centre[1] + hash_signed(force.seed, i * 3 + 2) * force.size[1],
                            force.centre[2] + hash_signed(force.seed, i * 3 + 3) * force.size[2],
                        ];
                        let axis = safe_normal([
                            hash_signed(force.seed, i * 3 + 11) * 2.0,
                            hash_signed(force.seed, i * 3 + 12) * 2.0 + 0.001,
                            hash_signed(force.seed, i * 3 + 13) * 2.0,
                        ]);
                        let rel = [at[0] - centre[0], at[1] - centre[1], at[2] - centre[2]];
                        let along = rel[0] * axis[0] + rel[1] * axis[1] + rel[2] * axis[2];
                        let radial = [
                            rel[0] - axis[0] * along,
                            rel[1] - axis[1] * along,
                            rel[2] - axis[2] * along,
                        ];
                        let distance =
                            (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2])
                                .sqrt();
                        let t = (distance / force.vorticle_size.max(1.0e-4)).clamp(0.0, 1.0);
                        let w = falloff_amount(force.falloff_mode, t);
                        let swirl = safe_normal(cross(axis, radial));
                        for axis_i in 0..3 {
                            sum[axis_i] += swirl[axis_i] * w * force.spin;
                        }
                    }
                    let gain = strength / (count as f32).sqrt();
                    delta = [sum[0] * gain, sum[1] * gain, sum[2] * gain];
                }
            }
        }
        for axis_i in 0..3 {
            velocity[axis_i] += delta[axis_i] * dt;
        }
    }
}

/// How a force fades with distance from its line, ring or centre: 1 at the
/// centre and 0 at the radius, using the same three curves as the solver.
fn falloff_amount(mode: ForceFalloff, t: f32) -> f32 {
    let left = (1.0 - t).clamp(0.0, 1.0);
    match mode {
        ForceFalloff::Linear => left,
        ForceFalloff::Smooth => left * left,
        ForceFalloff::InverseSquare => {
            let near = left * left;
            let far = t * t * 0.25;
            near / (near + far + 1.0e-6)
        }
    }
}

/// Unit vector, or zero when the input is too short.
fn safe_normal(v: [f32; 3]) -> [f32; 3] {
    let len = v[0].hypot(v[1]).hypot(v[2]);
    if len < 1.0e-6 || !len.is_finite() {
        return [0.0; 3];
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// A repeatable number in 0..1 from a seed and an index, the same hash the
/// solver's vorticle pass uses.
fn hash_force(seed: u32, index: u32) -> f32 {
    let mut h = seed
        .wrapping_mul(747_796_405)
        .wrapping_add(index.wrapping_mul(2_891_336_453));
    h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(3_266_489_917);
    h ^= h >> 16;
    h as f32 / 4_294_967_295.0
}

/// A repeatable number in -0.5..0.5 from a seed and an index.
fn hash_signed(seed: u32, index: u32) -> f32 {
    hash_force(seed, index) - 0.5
}

/// Trilinear value at one lattice cell, the solver's hash.
fn hash_value(p: [i32; 3], seed: u32) -> f32 {
    let mut h = (p[0] as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((p[1] as u32).wrapping_mul(668_265_263))
        .wrapping_add((p[2] as u32).wrapping_mul(2_147_483_647))
        .wrapping_add(seed.wrapping_mul(97_463_448));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

/// Trilinear value noise in 0..1, the solver's `value_noise`.
fn value_noise(p: [f32; 3], seed: u32) -> f32 {
    let base = [
        p[0].floor() as i32,
        p[1].floor() as i32,
        p[2].floor() as i32,
    ];
    let f = [
        p[0] - p[0].floor(),
        p[1] - p[1].floor(),
        p[2] - p[2].floor(),
    ];
    let w = [
        f[0] * f[0] * (3.0 - 2.0 * f[0]),
        f[1] * f[1] * (3.0 - 2.0 * f[1]),
        f[2] * f[2] * (3.0 - 2.0 * f[2]),
    ];
    let at =
        |dx: i32, dy: i32, dz: i32| hash_value([base[0] + dx, base[1] + dy, base[2] + dz], seed);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = mix(at(0, 0, 0), at(1, 0, 0), w[0]);
    let x10 = mix(at(0, 1, 0), at(1, 1, 0), w[0]);
    let x01 = mix(at(0, 0, 1), at(1, 0, 1), w[0]);
    let x11 = mix(at(0, 1, 1), at(1, 1, 1), w[0]);
    mix(mix(x00, x10, w[1]), mix(x01, x11, w[1]), w[2])
}

/// A three-channel noise vector in -1..1, a unit direction, the solver's
/// `noise_direction` used by turbulence and vector fields.
fn noise_direction(
    point: [f32; 3],
    scale: f32,
    octaves_in: u32,
    time: f32,
    speed: f32,
    seed: u32,
) -> [f32; 3] {
    let span = scale.max(1.0e-4);
    let octaves = octaves_in.clamp(1, 4);
    let mut sum = [0.0f32; 3];
    let mut amplitude = 1.0f32;
    let mut frequency = 1.0f32;
    let mut total = 0.0f32;
    for o in 0..octaves {
        let shift = time * speed;
        let p = [
            point[0] * (frequency / span) + shift,
            point[1] * (frequency / span) + shift,
            point[2] * (frequency / span) + shift,
        ];
        let channel = [
            value_noise(p, seed),
            value_noise([p[0] + 31.7, p[1], p[2]], seed.wrapping_add(7)),
            value_noise([p[0], p[1] + 57.3, p[2]], seed.wrapping_add(13)),
        ];
        for axis in 0..3 {
            sum[axis] += (channel[axis] * 2.0 - 1.0) * amplitude;
        }
        total += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
        let _ = o;
    }
    if total <= 0.0 {
        return [0.0; 3];
    }
    safe_normal([sum[0] / total, sum[1] / total, sum[2] / total])
}

/// How strongly a force acts at `at`, from its falloff shape and region.
fn force_weight(force: &CompiledForce, at: [f32; 3]) -> f32 {
    let rel = [
        at[0] - force.centre[0],
        at[1] - force.centre[1],
        at[2] - force.centre[2],
    ];
    let half = [
        force.size[0].abs() * 0.5,
        force.size[1].abs() * 0.5,
        force.size[2].abs() * 0.5,
    ];
    let box_weight = match force.falloff_shape {
        crate::ForceFalloffShape::Sphere => {
            let radius = half[0].max(1.0e-4);
            let d = (rel[0] * rel[0] + rel[1] * rel[1] + rel[2] * rel[2]).sqrt() / radius;
            if d >= 1.0 {
                0.0
            } else if force.falloff > 0.0 {
                (1.0 - d).powf(1.0 + force.falloff * 2.0)
            } else {
                1.0
            }
        }
        crate::ForceFalloffShape::Cylinder => {
            let radial = (rel[0] * rel[0] + rel[2] * rel[2]).sqrt() / half[0].max(1.0e-4);
            let axial = rel[1].abs() / half[1].max(1.0e-4);
            let edge = (1.0 - radial.max(axial)).clamp(0.0, 1.0);
            if edge <= 0.0 {
                0.0
            } else if force.falloff > 0.0 {
                edge.powf(1.0 + force.falloff * 2.0)
            } else {
                1.0
            }
        }
        crate::ForceFalloffShape::Box => {
            let mut edge = 1.0f32;
            for axis in 0..3 {
                if half[axis] > 1.0e-5 {
                    let d = (rel[axis].abs() / half[axis]).min(1.0);
                    edge = edge.min(1.0 - d);
                }
            }
            if edge <= 0.0 {
                return 0.0;
            }
            if force.falloff > 0.0 {
                edge.powf(1.0 + force.falloff * 2.0)
            } else {
                1.0
            }
        }
    };
    if box_weight <= 0.0 {
        return 0.0;
    }
    let region_weight = if force.region.is_set() {
        let rr = [
            at[0] - force.region.centre[0],
            at[1] - force.region.centre[1],
            at[2] - force.region.centre[2],
        ];
        match force.region.kind {
            2 => {
                let radius = (force.region.size[0] * 0.5).max(1.0e-4);
                let d = (rr[0] * rr[0] + rr[1] * rr[1] + rr[2] * rr[2]).sqrt();
                (1.0 - d / (radius + force.region.softness.max(0.0))).clamp(0.0, 1.0)
            }
            1 => {
                let mut w: f32 = 1.0;
                let soft = force.region.softness.max(0.0);
                for (size, r) in force.region.size.iter().zip(rr.iter()) {
                    let half = (size * 0.5).max(1.0e-4) + soft;
                    w = w.min(((half - r.abs()) / soft.max(1.0e-4)).clamp(0.0, 1.0));
                }
                w
            }
            _ => 1.0,
        }
    } else {
        1.0
    };
    (box_weight * region_weight).max(0.0)
}

/// A smooth deterministic noise vector in -1..1.
fn noise_vector(p: [f32; 3], seed: u32) -> [f32; 3] {
    let s = seed as f32 * 0.123_45;
    [
        (p[1] * 1.37 + s).sin() * (p[2] * 0.91 + s * 0.7).cos(),
        (p[2] * 1.13 + s * 1.3).sin() * (p[0] * 0.83 + s).cos(),
        (p[0] * 1.29 + s * 0.6).sin() * (p[1] * 0.97 + s * 1.1).cos(),
    ]
}

/// What one collision pass did.
#[derive(Clone, Copy, Debug, Default)]
struct HitResult {
    /// The puff survived the pass.
    alive: bool,
    /// The puff touched a collider or bound.
    hit: bool,
}

/// Resolves every collider and the box bounds for one puff.
fn resolve_colliders(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    params: &ParticleParams,
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    prev: [f32; 3],
) -> HitResult {
    let mut result = HitResult {
        alive: true,
        hit: false,
    };
    for collider in colliders {
        let hit = hit_collider(at, velocity, params, collider, prev);
        result.hit |= hit.hit;
        if hit.killed {
            result.alive = false;
            return result;
        }
    }
    let Some(half) = bounds else {
        return result;
    };
    let bounce = params.bounce.clamp(0.0, 1.0);
    let friction = params.friction.clamp(0.0, 1.0);
    for axis in 0..3 {
        let mode = if axis == 1 && at[1] < 0.0 {
            params.ground_bound
        } else {
            params.bounds_mode
        };
        if mode == ParticleBounds::Ignore {
            continue;
        }
        let limit = half[axis].max(0.0);
        let beyond_high = at[axis] > limit;
        let beyond_low = at[axis] < -limit;
        if !beyond_high && !beyond_low {
            continue;
        }
        let normal = if beyond_high { 1.0 } else { -1.0 };
        result.hit = true;
        match mode {
            ParticleBounds::Ignore => {}
            ParticleBounds::Kill => {
                result.alive = false;
                return result;
            }
            ParticleBounds::Stop => {
                at[axis] = normal * limit;
                velocity[axis] = 0.0;
                for (other, value) in velocity.iter_mut().enumerate() {
                    if other != axis {
                        *value *= 1.0 - friction;
                    }
                }
            }
            ParticleBounds::Bounce => {
                at[axis] = normal * limit;
                if velocity[axis] * normal > 0.0 {
                    velocity[axis] = -velocity[axis] * bounce;
                }
                for (other, value) in velocity.iter_mut().enumerate() {
                    if other != axis {
                        *value *= 1.0 - friction;
                    }
                }
            }
        }
    }
    result
}

/// What one collider did to a puff.
#[derive(Clone, Copy, Debug, Default)]
struct HitOutcome {
    /// The puff was killed on contact.
    killed: bool,
    /// The puff touched the collider.
    hit: bool,
}

/// Resolves one collider. `prev` is the puff position before this step, so a
/// fast puff cannot tunnel through a mesh triangle.
fn hit_collider(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    params: &ParticleParams,
    collider: &ColliderParams,
    prev: [f32; 3],
) -> HitOutcome {
    let m = shape::rotation_matrix(collider.rotation);
    let d = [
        at[0] - collider.position[0],
        at[1] - collider.position[1],
        at[2] - collider.position[2],
    ];
    // Inverse rotation: world into collider local space.
    let local = [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ];
    let lv = [
        m[0][0] * velocity[0] + m[1][0] * velocity[1] + m[2][0] * velocity[2],
        m[0][1] * velocity[0] + m[1][1] * velocity[1] + m[2][1] * velocity[2],
        m[0][2] * velocity[0] + m[1][2] * velocity[1] + m[2][2] * velocity[2],
    ];
    let bounce = collider.bounce.max(params.bounce).clamp(0.0, 1.0);
    let friction = collider.friction.clamp(0.0, 1.0);
    if collider.kind == ColliderKind::Mesh {
        let dp = [
            prev[0] - collider.position[0],
            prev[1] - collider.position[1],
            prev[2] - collider.position[2],
        ];
        let prev_local = [
            m[0][0] * dp[0] + m[1][0] * dp[1] + m[2][0] * dp[2],
            m[0][1] * dp[0] + m[1][1] * dp[1] + m[2][1] * dp[2],
            m[0][2] * dp[0] + m[1][2] * dp[1] + m[2][2] * dp[2],
        ];
        let response = if !collider.triangles.is_empty() {
            mesh_response(collider, prev_local, local, lv, bounce, friction)
        } else {
            proxy_response(&collider.shape, local, lv, bounce, friction)
        };
        let Some((local_after, lv_after)) = response else {
            return HitOutcome::default();
        };
        if collider.kill_on_contact {
            return HitOutcome {
                killed: true,
                hit: true,
            };
        }
        // Back to world space.
        let world = [
            m[0][0] * local_after[0] + m[0][1] * local_after[1] + m[0][2] * local_after[2],
            m[1][0] * local_after[0] + m[1][1] * local_after[1] + m[1][2] * local_after[2],
            m[2][0] * local_after[0] + m[2][1] * local_after[1] + m[2][2] * local_after[2],
        ];
        let world_v = [
            m[0][0] * lv_after[0] + m[0][1] * lv_after[1] + m[0][2] * lv_after[2],
            m[1][0] * lv_after[0] + m[1][1] * lv_after[1] + m[1][2] * lv_after[2],
            m[2][0] * lv_after[0] + m[2][1] * lv_after[1] + m[2][2] * lv_after[2],
        ];
        *at = [
            collider.position[0] + world[0],
            collider.position[1] + world[1],
            collider.position[2] + world[2],
        ];
        *velocity = world_v;
        return HitOutcome {
            killed: false,
            hit: true,
        };
    }
    let mut pushed = None;
    match collider.kind {
        ColliderKind::Box => {
            let mut half = [
                collider.size[0].abs() * 0.5,
                collider.size[1].abs() * 0.5,
                collider.size[2].abs() * 0.5,
            ];
            for h in &mut half {
                *h = h.max(1.0e-4);
            }
            if local[0].abs() < half[0] && local[1].abs() < half[1] && local[2].abs() < half[2] {
                let mut axis = 0usize;
                let mut best = f32::MAX;
                for i in 0..3 {
                    let pen = half[i] - local[i].abs();
                    if pen < best {
                        best = pen;
                        axis = i;
                    }
                }
                let sign = if local[axis] >= 0.0 { 1.0 } else { -1.0 };
                pushed = Some((axis, sign * half[axis]));
            }
        }
        ColliderKind::Sphere => {
            let distance = (local[0] * local[0] + local[1] * local[1] + local[2] * local[2])
                .sqrt()
                .max(1.0e-5);
            if distance < collider.radius {
                pushed = Some((3, collider.radius));
            }
        }
        ColliderKind::Plane => {
            let n = unit(collider.normal);
            let signed = local[0] * n[0] + local[1] * n[1] + local[2] * n[2];
            let thickness = collider.radius.abs().max(1.0e-4);
            if signed.abs() < thickness {
                pushed = Some((4, signed));
            }
        }
        ColliderKind::Cylinder => {
            let radial = local[0].hypot(local[2]);
            let half_height = collider.size[1].abs() * 0.5;
            if radial < collider.radius && local[1].abs() < half_height {
                let pen_r = collider.radius - radial;
                let pen_y = half_height - local[1].abs();
                if pen_y < pen_r {
                    let sign = if local[1] >= 0.0 { 1.0 } else { -1.0 };
                    pushed = Some((1, sign * half_height));
                } else {
                    let r = radial.max(1.0e-5);
                    pushed = Some((5, collider.radius / r));
                }
            }
        }
        ColliderKind::Mesh => {}
    }
    let Some((axis, amount)) = pushed else {
        return HitOutcome::default();
    };
    if collider.kill_on_contact {
        return HitOutcome {
            killed: true,
            hit: true,
        };
    }
    let mut local_after = local;
    let mut normal_local = [0.0f32; 3];
    match axis {
        0..=2 => {
            let sign = if amount >= 0.0 { 1.0 } else { -1.0 };
            local_after[axis] = amount;
            normal_local[axis] = sign;
        }
        3 => {
            let distance = (local[0] * local[0] + local[1] * local[1] + local[2] * local[2])
                .sqrt()
                .max(1.0e-5);
            let scale = amount / distance;
            for i in 0..3 {
                local_after[i] = local[i] * scale;
                normal_local[i] = local_after[i] / amount.max(1.0e-5);
            }
        }
        4 => {
            let n = unit(collider.normal);
            let signed = local[0] * n[0] + local[1] * n[1] + local[2] * n[2];
            let sign = if signed >= 0.0 { 1.0 } else { -1.0 };
            let delta = sign * collider.radius.abs() - signed;
            for i in 0..3 {
                local_after[i] += n[i] * delta;
                normal_local[i] = sign * n[i];
            }
        }
        5 => {
            let r = amount;
            local_after[0] *= r;
            local_after[2] *= r;
            let radial = local_after[0].hypot(local_after[2]).max(1.0e-5);
            normal_local[0] = local_after[0] / radial;
            normal_local[2] = local_after[2] / radial;
        }
        _ => {}
    }
    // Reflect the local normal velocity and damp the tangent.
    let normal_speed = lv[0] * normal_local[0] + lv[1] * normal_local[1] + lv[2] * normal_local[2];
    let mut lv_after = lv;
    if normal_speed < 0.0 {
        for i in 0..3 {
            let tangent = lv[i] - normal_local[i] * normal_speed;
            lv_after[i] = tangent * (1.0 - friction) - normal_local[i] * normal_speed * bounce;
        }
    } else {
        for i in 0..3 {
            let tangent = lv[i] - normal_local[i] * normal_speed;
            lv_after[i] = tangent * (1.0 - friction * 0.25) + normal_local[i] * normal_speed;
        }
    }
    // Back to world space.
    let world = [
        m[0][0] * local_after[0] + m[0][1] * local_after[1] + m[0][2] * local_after[2],
        m[1][0] * local_after[0] + m[1][1] * local_after[1] + m[1][2] * local_after[2],
        m[2][0] * local_after[0] + m[2][1] * local_after[1] + m[2][2] * local_after[2],
    ];
    let world_v = [
        m[0][0] * lv_after[0] + m[0][1] * lv_after[1] + m[0][2] * lv_after[2],
        m[1][0] * lv_after[0] + m[1][1] * lv_after[1] + m[1][2] * lv_after[2],
        m[2][0] * lv_after[0] + m[2][1] * lv_after[1] + m[2][2] * lv_after[2],
    ];
    *at = [
        collider.position[0] + world[0],
        collider.position[1] + world[1],
        collider.position[2] + world[2],
    ];
    *velocity = world_v;
    HitOutcome {
        killed: false,
        hit: true,
    }
}

/// Real per-triangle collision in the collider's local frame: a swept test so
/// a fast puff cannot tunnel, then a nearest-point push out of the surface.
fn mesh_response(
    collider: &ColliderParams,
    prev: [f32; 3],
    local: [f32; 3],
    lv: [f32; 3],
    bounce: f32,
    friction: f32,
) -> Option<([f32; 3], [f32; 3])> {
    const SKIN: f32 = 0.006;
    let segment = [local[0] - prev[0], local[1] - prev[1], local[2] - prev[2]];
    let reach =
        (segment[0] * segment[0] + segment[1] * segment[1] + segment[2] * segment[2]).sqrt();
    let mut best: Option<(f32, [f32; 3], [f32; 3])> = None;
    if reach > 1.0e-6 {
        for triangle in &collider.triangles {
            if let Some((t, point)) = segment_triangle(prev, segment, reach, *triangle) {
                let n = triangle_normal(*triangle);
                if n == [0.0; 3] {
                    continue;
                }
                let mut normal = n;
                if dot(normal, segment) > 0.0 {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
                if best.is_none_or(|(best_t, _, _)| t < best_t) {
                    best = Some((t, point, normal));
                }
            }
        }
    }
    if let Some((_, point, normal)) = best {
        let local_after = [
            point[0] + normal[0] * SKIN,
            point[1] + normal[1] * SKIN,
            point[2] + normal[2] * SKIN,
        ];
        return Some((local_after, reflect(lv, normal, bounce, friction)));
    }
    // Already touching or inside the skin of a triangle: push out along the
    // nearest-point normal.
    let mut nearest: Option<(f32, [f32; 3], [f32; 3])> = None;
    for triangle in &collider.triangles {
        let closest = closest_on_triangle(local, *triangle);
        let offset = [
            local[0] - closest[0],
            local[1] - closest[1],
            local[2] - closest[2],
        ];
        let distance =
            (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
        if distance <= SKIN && nearest.is_none_or(|(best_d, _, _)| distance < best_d) {
            let mut normal = safe_normal(offset);
            if normal == [0.0; 3] {
                normal = triangle_normal(*triangle);
                if dot(normal, lv) > 0.0 {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
            }
            nearest = Some((distance, closest, normal));
        }
    }
    let (_, closest, normal) = nearest?;
    let local_after = [
        closest[0] + normal[0] * SKIN,
        closest[1] + normal[1] * SKIN,
        closest[2] + normal[2] * SKIN,
    ];
    Some((local_after, reflect(lv, normal, bounce, friction)))
}

/// Reflection of a local velocity off a triangle normal with the collider's
/// bounce and friction, the same response the analytic colliders use.
fn reflect(lv: [f32; 3], normal: [f32; 3], bounce: f32, friction: f32) -> [f32; 3] {
    let normal_speed = dot(lv, normal);
    if normal_speed < 0.0 {
        let mut out = [0.0; 3];
        for i in 0..3 {
            let tangent = lv[i] - normal[i] * normal_speed;
            out[i] = tangent * (1.0 - friction) - normal[i] * normal_speed * bounce;
        }
        out
    } else {
        lv
    }
}

/// A primitive mesh collider with no OBJ file: analytic surface response on
/// its Shape, in the collider's own frame.
fn proxy_response(
    shape: &crate::params::ShapeParams,
    local: [f32; 3],
    lv: [f32; 3],
    bounce: f32,
    friction: f32,
) -> Option<([f32; 3], [f32; 3])> {
    let p = [
        local[0] - shape.position[0],
        local[1] - shape.position[1],
        local[2] - shape.position[2],
    ];
    match shape.kind {
        ShapeKind::Box => {
            let half = [
                shape.size[0].abs() * 0.5,
                shape.size[1].abs() * 0.5,
                shape.size[2].abs() * 0.5,
            ];
            if p[0].abs() < half[0] && p[1].abs() < half[1] && p[2].abs() < half[2] {
                let mut axis = 0usize;
                let mut best = f32::MAX;
                for i in 0..3 {
                    let pen = half[i] - p[i].abs();
                    if pen < best {
                        best = pen;
                        axis = i;
                    }
                }
                let sign = if p[axis] >= 0.0 { 1.0 } else { -1.0 };
                let mut after = local;
                after[axis] = shape.position[axis] + sign * half[axis];
                let mut normal = [0.0; 3];
                normal[axis] = sign;
                Some((after, reflect(lv, normal, bounce, friction)))
            } else {
                None
            }
        }
        ShapeKind::Sphere => {
            let radius = shape.radius.abs().max(1.0e-4);
            let distance = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            if distance < radius {
                let normal = if distance > 1.0e-5 {
                    [p[0] / distance, p[1] / distance, p[2] / distance]
                } else {
                    [0.0, 1.0, 0.0]
                };
                let after = [
                    shape.position[0] + normal[0] * radius,
                    shape.position[1] + normal[1] * radius,
                    shape.position[2] + normal[2] * radius,
                ];
                Some((after, reflect(lv, normal, bounce, friction)))
            } else {
                None
            }
        }
        ShapeKind::Cylinder | ShapeKind::Capsule => {
            let radius = shape.radius.abs().max(1.0e-4);
            let half = shape.height.abs() * 0.5;
            let radial = p[0].hypot(p[2]);
            if radial < radius && p[1].abs() < half {
                let mut after = local;
                let normal;
                if half - p[1].abs() < radius - radial {
                    let sign = if p[1] >= 0.0 { 1.0 } else { -1.0 };
                    after[1] = shape.position[1] + sign * half;
                    normal = [0.0, sign, 0.0];
                } else {
                    let r = radial.max(1.0e-5);
                    normal = [p[0] / r, 0.0, p[2] / r];
                    after[0] = shape.position[0] + normal[0] * radius;
                    after[2] = shape.position[2] + normal[2] * radius;
                }
                Some((after, reflect(lv, normal, bounce, friction)))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Nearest point on one triangle.
fn closest_on_triangle(p: [f32; 3], t: [[f32; 3]; 3]) -> [f32; 3] {
    let (a, b, c) = (t[0], t[1], t[2]);
    let ab = sub3(b, a);
    let ac = sub3(c, a);
    let ap = sub3(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub3(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return add3(a, scale3(ab, v));
    }
    let cp = sub3(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return add3(a, scale3(ac, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add3(b, scale3(sub3(c, b), w));
    }
    let sum = va + vb + vc;
    if !sum.is_finite() || sum == 0.0 {
        return a;
    }
    let v = vb / sum;
    let w = vc / sum;
    add3(a, add3(scale3(ab, v), scale3(ac, w)))
}

/// Ray or swept segment against one triangle, Möller–Trumbore. Returns the
/// distance along the segment and the hit point.
fn segment_triangle(
    origin: [f32; 3],
    segment: [f32; 3],
    reach: f32,
    t: [[f32; 3]; 3],
) -> Option<(f32, [f32; 3])> {
    let edge1 = sub3(t[1], t[0]);
    let edge2 = sub3(t[2], t[0]);
    let pvec = cross(segment, edge2);
    let det = dot(edge1, pvec);
    if det.abs() < 1.0e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub3(origin, t[0]);
    let u = dot(tvec, pvec) * inv;
    if !(-1.0e-6..=1.0 + 1.0e-6).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, edge1);
    let v = dot(segment, qvec) * inv;
    if v < -1.0e-6 || u + v > 1.0 + 1.0e-6 {
        return None;
    }
    // The triple product gives the fraction along the segment, not metres.
    let along = dot(edge2, qvec) * inv;
    if !(-1.0e-5..=1.0 + 1.0e-5).contains(&along) {
        return None;
    }
    let along = along.clamp(0.0, 1.0);
    Some((along * reach, add3(origin, scale3(segment, along))))
}

fn triangle_normal(t: [[f32; 3]; 3]) -> [f32; 3] {
    safe_normal(cross(sub3(t[1], t[0]), sub3(t[2], t[0])))
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale3(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Cross product of two vectors.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Normalises a vector, or zero when it has no length.
fn normalise(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 1.0e-8 {
        return [0.0; 3];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// Unit vector in the direction of `v`, or zero when `v` has no length.
fn unit(v: [f32; 3]) -> [f32; 3] {
    normalise(v)
}

/// A point in a unit ball, the same for the same seed and index every time.
fn scatter(seed: u64, index: u32) -> [f32; 3] {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index as u64);
    let mut next = || {
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
        (h >> 11) as f32 / (1u64 << 53) as f32
    };
    let a = next() * 2.0 - 1.0;
    let b = next() * 2.0 - 1.0;
    let c = next() * 2.0 - 1.0;
    [a, b, c]
}
