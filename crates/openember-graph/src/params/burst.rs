//! Shapes: Burst: one packet of particles emitted into the volume.

use serde::{Deserialize, Serialize};

/// A Shapes: Burst node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BurstParams {
    /// Set emits the burst.
    pub active: bool,
    /// Number of particles in the burst.
    pub count: u32,
    /// Time of the burst, in seconds.
    pub burst_time: f32,
    /// Seconds the spawn spreads over.
    pub duration: f32,
    /// Radius the particles spawn inside, in metres.
    pub radius: f32,
    /// 0 to 1 scatter of the spawn radius.
    pub radius_randomness: f32,
    /// Shape the burst starts from, a unit direction.
    pub position: [f32; 3],
    /// Main direction of the burst.
    pub direction: [f32; 3],
    /// 0 to 1 spread around the direction.
    pub direction_spread: f32,
    /// Launch speed in metres per second.
    pub velocity: f32,
    /// 0 to 1 scatter of the launch speed.
    pub velocity_randomness: f32,
    /// Particle size at birth in metres.
    pub size: f32,
    /// 0 to 1 scatter of the size.
    pub size_randomness: f32,
    /// Life of each particle in seconds.
    pub lifespan: f32,
    /// 0 to 1 scatter of the lifespan.
    pub lifespan_randomness: f32,
    /// Fuel each particle adds to the volume.
    pub fuel: f32,
    /// Heat each particle adds to the volume.
    pub heat: f32,
    /// Blend weight of the burst in the emitter mix, 0 to 1.
    pub weight: f32,
    /// Seed of the scatter.
    pub seed: u64,
}

impl Default for BurstParams {
    fn default() -> Self {
        Self {
            active: true,
            count: 80,
            burst_time: 0.0,
            duration: 0.1,
            radius: 0.15,
            radius_randomness: 0.5,
            position: [0.0, -0.4, 0.0],
            direction: [0.0, 1.0, 0.0],
            direction_spread: 0.35,
            velocity: 2.5,
            velocity_randomness: 0.3,
            size: 0.08,
            size_randomness: 0.2,
            lifespan: 1.5,
            lifespan_randomness: 0.2,
            fuel: 1.0,
            heat: 2.0,
            weight: 1.0,
            seed: 11,
        }
    }
}

impl BurstParams {
    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "{} at {:.2}s · {:.2}s life",
            self.count, self.burst_time, self.lifespan
        )
    }
}

/// One particle of a burst at a moment in time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurstParticle {
    /// Centre in metres from the box centre.
    pub at: [f32; 3],
    /// Speed in metres per second.
    pub velocity: [f32; 3],
    /// Radius in metres.
    pub radius: f32,
    /// Age since birth in seconds.
    pub age: f32,
    /// Life left, 0 at birth and 1 at death.
    pub life: f32,
}

/// Computes the live particles of a burst at `time`, in seconds.
pub fn burst_particles(params: &BurstParams, time: f32) -> Vec<BurstParticle> {
    if !params.active || params.count == 0 {
        return Vec::new();
    }
    let count = params.count as usize;
    let span = params.duration.max(0.0);
    let dir = unit(params.direction);
    let mut out = Vec::new();
    for index in 0..count {
        let u = roll(params.seed, index, 0);
        let born = params.burst_time + span * (index as f32 / count as f32);
        let age = time - born;
        let life_scale = 1.0 + (u * 2.0 - 2.0) * 0.0;
        let life = params.lifespan
            * life_scale
            * (1.0 + (roll(params.seed, index, 1) * 2.0 - 1.0) * params.lifespan_randomness);
        let life = life.max(0.01);
        if age < 0.0 || age >= life {
            continue;
        }
        // Radius and direction scatter.
        let a = roll(params.seed, index, 2) * 2.0 - 1.0;
        let b = roll(params.seed, index, 3) * 2.0 - 1.0;
        let c = roll(params.seed, index, 4) * 2.0 - 1.0;
        let r = params.radius
            * (1.0 + (roll(params.seed, index, 5) * 2.0 - 1.0) * params.radius_randomness);
        let at0 = [
            params.position[0] + a * r,
            params.position[1] + b * r,
            params.position[2] + c * r,
        ];
        let s1 = roll(params.seed, index, 6) * 2.0 - 1.0;
        let s2 = roll(params.seed, index, 7) * 2.0 - 1.0;
        let s3 = roll(params.seed, index, 8) * 2.0 - 1.0;
        let spread = params.direction_spread.clamp(0.0, 1.0);
        let vdir = unit([
            dir[0] + s1 * spread,
            dir[1] + s2 * spread,
            dir[2] + s3 * spread,
        ]);
        let speed = params.velocity
            * (1.0 + (roll(params.seed, index, 9) * 2.0 - 1.0) * params.velocity_randomness);
        let velocity = [vdir[0] * speed, vdir[1] * speed, vdir[2] * speed];
        let radius = params.size
            * (1.0 + (roll(params.seed, index, 10) * 2.0 - 1.0) * params.size_randomness);
        out.push(BurstParticle {
            at: [
                at0[0] + velocity[0] * age,
                at0[1] + velocity[1] * age,
                at0[2] + velocity[2] * age,
            ],
            velocity,
            radius: radius.max(1.0e-3),
            age,
            life: age / life,
        });
    }
    out
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l <= 1.0e-6 {
        [0.0, 1.0, 0.0]
    } else {
        [v[0] / l, v[1] / l, v[2] / l]
    }
}

fn roll(seed: u64, index: usize, channel: u32) -> f32 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((index as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add((channel as u64).wrapping_mul(0x94D0_49BB_1331_11EB));
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f32 / (1u64 << 53) as f32
}
