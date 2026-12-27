//! The particles node: a cloud of small puffs that writes into the same
//! density and temperature fields the solver already reads.

use serde::{Deserialize, Serialize};

use super::ShapeParams;

/// How the viewport draws the puffs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleRender {
    /// A soft camera-facing card, lit or glowing.
    #[default]
    Sprite,
    /// A hard little dot, for a spark or a grain of dust.
    Point,
}

impl ParticleRender {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sprite => "camera aligned",
            Self::Point => "point",
        }
    }

    /// Every render mode, in menu order.
    pub const ALL: [ParticleRender; 2] = [Self::Sprite, Self::Point];
}

/// How a sprite blends with the volume behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleBlend {
    /// Alpha blending: the sprite covers what is behind it by its opacity.
    Translucent,
    /// Add light: the sprite adds its colour to what is behind it.
    #[default]
    Additive,
    /// Additive light that also fades the volume behind it by its alpha.
    TranslucentAdditive,
}

impl ParticleBlend {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Translucent => "Translucent",
            Self::Additive => "Additive",
            Self::TranslucentAdditive => "Translucent Additive",
        }
    }

    /// The code packed into the sprite instance.
    pub fn code(self) -> f32 {
        match self {
            Self::Translucent => 0.0,
            Self::Additive => 1.0,
            Self::TranslucentAdditive => 2.0,
        }
    }

    /// Every blend mode, in menu order.
    pub const ALL: [ParticleBlend; 3] =
        [Self::Translucent, Self::Additive, Self::TranslucentAdditive];
}

/// Where a puff is born.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleSpawnShape {
    /// One point at the emitter position.
    Point,
    /// A box of the shape size.
    Box,
    /// A sphere of the shape radius.
    #[default]
    Sphere,
    /// A point on the linked mesh surface.
    MeshSurface,
}

impl ParticleSpawnShape {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Point => "Point",
            Self::Box => "Box",
            Self::Sphere => "Sphere",
            Self::MeshSurface => "Mesh surface",
        }
    }

    /// Every spawn shape, in menu order.
    pub const ALL: [ParticleSpawnShape; 4] =
        [Self::Point, Self::Box, Self::Sphere, Self::MeshSurface];
}

/// How the initial speed of a puff is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleSpeedType {
    /// No initial push.
    None,
    /// A speed in a range along the emitter direction.
    #[default]
    Range,
    /// A speed in a range, spread inside a cone around the direction.
    Cone,
}

impl ParticleSpeedType {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Range => "Range",
            Self::Cone => "Cone",
        }
    }

    /// Every speed type, in menu order.
    pub const ALL: [Self; 3] = [Self::None, Self::Range, Self::Cone];
}

/// What a particle does when it reaches a simulation boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleBounds {
    /// Pass through the boundary.
    #[default]
    Ignore,
    /// Remove the particle.
    Kill,
    /// Stop at the wall and keep sliding along it.
    Stop,
    /// Reflect off the wall with the particle bounciness.
    Bounce,
}

impl ParticleBounds {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Ignore => "Ignore",
            Self::Kill => "Kill",
            Self::Stop => "Stop",
            Self::Bounce => "Bounce",
        }
    }

    /// Every bound mode, in menu order.
    pub const ALL: [Self; 4] = [Self::Ignore, Self::Kill, Self::Stop, Self::Bounce];
}

/// How the birth positions of a continuous stream are arranged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleEmissionStyle {
    /// An even stream.
    #[default]
    Regular,
    /// Pairs of puffs tied together.
    Entangled,
    /// Groups of puffs born together.
    Clumped,
}

impl ParticleEmissionStyle {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::Entangled => "Entangled",
            Self::Clumped => "Clumped",
        }
    }

    /// Every style, in menu order.
    pub const ALL: [Self; 3] = [Self::Regular, Self::Entangled, Self::Clumped];
}

/// Longest life the panel offers, in seconds.
pub const PARTICLE_LIFE_MAX: f32 = 20.0;
/// Most puffs one emitter may have alive.
pub const PARTICLE_COUNT_MAX: u32 = 20_000;

/// One stop of the colour over life ramp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourStop {
    /// Where it sits in the life, 0 at birth and 1 at death.
    pub at: f32,
    /// Red, green and blue, 0 to 1.
    pub rgb: [f32; 3],
}

impl Default for ColourStop {
    fn default() -> Self {
        Self {
            at: 0.0,
            rgb: [1.0, 1.0, 1.0],
        }
    }
}

impl ColourStop {
    /// A stop at `at` with a colour.
    pub fn new(at: f32, rgb: [f32; 3]) -> Self {
        Self { at, rgb }
    }
}

/// A particle emitter: many small puffs, each with a life, a size and a colour.
///
/// The puffs are not simulated as bodies. Each one is placed from its own age,
/// so the same frame always gives the same cloud, and the cloud is splatted
/// into the density and temperature fields the solver reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleParams {
    /// Puffs born per second. A rate of zero falls back to `count`.
    pub rate: f32,
    /// Puffs alive at any moment, used when `rate` is zero.
    pub count: u32,
    /// Seconds a puff lives.
    pub life: f32,
    /// Radius of a puff at birth, in metres.
    pub size: f32,
    /// Fuel each puff adds, 0 to 1.
    pub fuel: f32,
    /// Heat each puff adds.
    pub heat: f32,
    /// Direction the puffs leave along.
    pub velocity: [f32; 3],
    /// Speed of that push, in metres per second.
    pub velocity_rate: f32,
    /// How much the speed falls each second, in 1/s.
    pub drag: f32,
    /// Downward pull on every puff, in m/s².
    pub gravity: f32,
    /// How far the birth points scatter, in metres.
    pub spread: f32,
    /// Seed of the scatter; the same seed gives the same cloud.
    pub seed: u64,
    /// How the viewport draws the puffs.
    pub render: ParticleRender,
    /// Lit puffs catch the key, ambient and point lights; unlit puffs only glow.
    pub lit: bool,
    /// Sprite shadows: puffs cast shadows in the light pass and volume march.
    pub shadows: bool,
    /// How dark the sprite's cast shadow is, 0 to 1.
    pub shadow_strength: f32,
    /// 0 is a square puff, 1 is a round one.
    pub roundness: f32,
    /// 0 is a soft puff, 1 has a crisp edge.
    pub sharpness: f32,
    /// Size multiplier at 0, 1/3, 2/3 and 1 of the life.
    pub size_over_life: [f32; 4],
    /// Colour over the life, as stops.
    pub colour_over_life: Vec<ColourStop>,
    /// Size multiplier on top of the size over life curve.
    pub size_scale: f32,
    /// How much the sprites glow, 0 turns them off.
    pub brightness: f32,
    /// Shape used when no Shape node is linked.
    pub shape: ShapeParams,
    /// Continuous emission on, the steady stream.
    pub continuous_emission: bool,
    /// Burst emission on, one one-shot release at time zero.
    pub burst_emission: bool,
    /// Puffs in the one-shot burst.
    pub burst_size: u32,
    /// Seconds after the start when the burst fires.
    pub burst_time: f32,
    /// Birth points sit on the spawn shape surface.
    pub spawn_on_surface: bool,
    /// Arrangement of the continuous stream.
    pub emission_style: ParticleEmissionStyle,
    /// Puffs in one entangled pair group.
    pub entanglement_count: u32,
    /// Puffs in one clump.
    pub clumped_count: u32,
    /// Radius of one clump, in metres.
    pub clump_size: f32,
    /// Shortest life, in seconds. Zero uses `life`.
    pub life_min: f32,
    /// Randomness of the birth moment, 0 to 1 of a particle spacing.
    pub timing_randomness: f32,
    /// Sample the emission at sub-frame times, so a fast emitter stays smooth.
    pub subframe_emission: bool,
    /// How the initial speed is chosen.
    pub speed_type: ParticleSpeedType,
    /// Shortest birth speed, in metres per second. Zero uses `velocity_rate`.
    pub min_speed: f32,
    /// Longest birth speed, in metres per second. Zero uses `velocity_rate`.
    pub max_speed: f32,
    /// Half angle of the birth cone, in degrees.
    pub cone_spreading: f32,
    /// Fraction of the cone filled near its centre, 0 to 1.
    pub cone_filling: f32,
    /// Smallest puff radius, in metres. Zero uses `size`.
    pub size_min: f32,
    /// Largest puff radius, in metres. Zero uses `size`.
    pub size_max: f32,
    /// Overall sprite opacity, 0 to 1.
    pub opacity: f32,
    /// How much opacity falls off to the end of life, 0 to 1.
    pub alpha_attenuation: f32,
    /// How much colour falls to grey at the end of life, 0 to 1.
    pub color_attenuation: f32,
    /// How a sprite blends with the volume.
    pub blend: ParticleBlend,
    /// Where a puff is born.
    pub spawn_shape: ParticleSpawnShape,
    /// What a puff does at the non-ground box bounds.
    pub bounds_mode: ParticleBounds,
    /// What a puff does at the ground bound (the bottom face).
    pub ground_bound: ParticleBounds,
    /// Normal velocity kept after a boundary or collider hit, 0 to 1.
    pub bounce: f32,
    /// Tangential velocity kept after a boundary or collider hit, 0 to 1.
    pub friction: f32,
    /// Draw the puffs in the viewport and the render pass.
    pub render_particles: bool,
    /// Emit frozen puffs, without their flight.
    pub emit_frozen: bool,
    /// Pause particle life until a frozen puff unfreezes.
    pub pause_until_unfreeze: bool,
    /// A moving puff whose speed falls below this value stops until its speed
    /// rises above `unfreeze_threshold`, in metres per second. Zero disables.
    pub freeze_threshold: f32,
    /// A frozen puff moves again when its speed rises above this value, in
    /// metres per second. Zero uses `freeze_threshold`.
    pub unfreeze_threshold: f32,
    /// Smallest volumetric force that unfreezes a frozen puff. Zero disables
    /// this condition.
    pub unfreeze_min_sim_force: f32,
    /// Smallest force-node strength that unfreezes a frozen puff. Zero
    /// disables this condition.
    pub unfreeze_min_particles_force: f32,
    /// Unfreeze a frozen puff when it touches a collider.
    pub unfreeze_on_collision: bool,
    /// Unfreeze a frozen puff when it enters a linked mask shape.
    pub unfreeze_on_mask: bool,
    /// Blend weight of this emitter in the mix, 0 to 1. Several emitters that
    /// cover the same cell mix in proportion to their weights, and zero removes
    /// the emitter from the mix.
    #[serde(default = "one")]
    pub weight: f32,
    /// True when a Shape node is wired into this emitter's Shape pin. The
    /// compiler sets this on its own copy so the puff birth points follow that
    /// shape (its primitive, placement and surface) the EmberGen way. It is
    /// not saved in `.ember`; compile rebuilds it from the links.
    #[serde(skip)]
    pub linked_shape: bool,
}

/// Default blend weight of a particle emitter, for files written before weights.
fn one() -> f32 {
    1.0
}

impl Default for ParticleParams {
    fn default() -> Self {
        Self {
            rate: 250.0,
            count: 400,
            life: 1.6,
            size: 0.05,
            fuel: 0.5,
            heat: 1.0,
            velocity: [0.0, 1.0, 0.0],
            velocity_rate: 1.2,
            drag: 0.4,
            gravity: 0.15,
            spread: 0.12,
            seed: 7,
            render: ParticleRender::Sprite,
            lit: true,
            shadows: true,
            shadow_strength: 1.0,
            roundness: 0.8,
            sharpness: 0.5,
            size_over_life: [0.4, 1.0, 0.8, 0.2],
            colour_over_life: vec![
                ColourStop::new(0.0, [1.0, 0.85, 0.55]),
                ColourStop::new(0.5, [1.0, 0.45, 0.15]),
                ColourStop::new(1.0, [0.25, 0.22, 0.22]),
            ],
            size_scale: 1.0,
            brightness: 1.0,
            shape: ShapeParams::sphere(0.12, [0.0, -0.8, 0.0]),
            continuous_emission: true,
            burst_emission: false,
            burst_size: 100,
            burst_time: 0.0,
            spawn_on_surface: false,
            emission_style: ParticleEmissionStyle::Regular,
            entanglement_count: 8,
            clumped_count: 16,
            clump_size: 0.25,
            life_min: 0.0,
            timing_randomness: 0.0,
            subframe_emission: true,
            speed_type: ParticleSpeedType::Range,
            min_speed: 0.0,
            max_speed: 0.0,
            cone_spreading: 0.0,
            cone_filling: 0.0,
            size_min: 0.0,
            size_max: 0.0,
            opacity: 1.0,
            alpha_attenuation: 0.0,
            color_attenuation: 0.0,
            blend: ParticleBlend::Additive,
            spawn_shape: ParticleSpawnShape::Sphere,
            bounds_mode: ParticleBounds::Ignore,
            ground_bound: ParticleBounds::Ignore,
            bounce: 0.35,
            friction: 0.2,
            render_particles: true,
            emit_frozen: false,
            pause_until_unfreeze: false,
            freeze_threshold: 0.0,
            unfreeze_threshold: 0.0,
            unfreeze_min_sim_force: 0.0,
            unfreeze_min_particles_force: 0.0,
            unfreeze_on_collision: false,
            unfreeze_on_mask: false,
            weight: 1.0,
            linked_shape: false,
        }
    }
}

impl ParticleParams {
    /// Puffs alive at one moment: the rate times the life, or the count when
    /// the rate is zero, kept in a range the splat can afford.
    pub fn live_count(&self) -> u32 {
        let rate = if self.rate.is_finite() && self.rate > 0.0 {
            (self.rate * self.life.max(0.05)).round()
        } else {
            self.count as f32
        };
        (rate.max(1.0) as u32).min(PARTICLE_COUNT_MAX)
    }

    /// Shortest and longest life, in seconds.
    pub fn lifetime_range(&self) -> (f32, f32) {
        let max = self.life.max(0.05);
        let min = if self.life_min > 0.0 {
            self.life_min.clamp(0.01, max)
        } else {
            max
        };
        (min, max)
    }

    /// Smallest and largest birth size, in metres.
    pub fn size_range(&self) -> (f32, f32) {
        let max = if self.size_max > 0.0 {
            self.size_max.max(0.0)
        } else {
            self.size.max(0.0)
        };
        let min = if self.size_min > 0.0 {
            self.size_min.clamp(0.0, max.max(0.0))
        } else {
            max
        };
        (min.max(1.0e-4), max.max(1.0e-4))
    }

    /// Freeze and unfreeze speed thresholds, in metres per second. A zero
    /// unfreeze threshold uses the freeze threshold so one value gives a
    /// single cut-off. Both zero disables speed freezing.
    pub fn speed_freeze_range(&self) -> (f32, f32) {
        let freeze = if self.freeze_threshold.is_finite() {
            self.freeze_threshold.max(0.0)
        } else {
            0.0
        };
        let unfreeze = if self.unfreeze_threshold.is_finite() && self.unfreeze_threshold > 0.0 {
            self.unfreeze_threshold.max(freeze)
        } else {
            freeze
        };
        (freeze, unfreeze)
    }

    /// Shortest and longest birth speed, in metres per second.
    pub fn speed_range(&self) -> (f32, f32) {
        let max = if self.max_speed > 0.0 {
            self.max_speed
        } else {
            self.velocity_rate.max(0.0)
        };
        let min = if self.min_speed > 0.0 {
            self.min_speed.min(max)
        } else {
            max
        };
        (min.max(0.0), max.max(0.0))
    }

    /// Opacity multiplier at `life`, from the opacity and its attenuation.
    pub fn opacity_at(&self, life: f32) -> f32 {
        let t = life.clamp(0.0, 1.0);
        let attenuation = self.alpha_attenuation.clamp(0.0, 1.0);
        (self.opacity.clamp(0.0, 1.0) * (1.0 - attenuation * t)).clamp(0.0, 1.0)
    }

    /// Colour at `life`, with the colour attenuation applied.
    pub fn sprite_colour_at(&self, life: f32) -> [f32; 3] {
        let rgb = self.colour_at(life);
        let attenuation = self.color_attenuation.clamp(0.0, 1.0);
        let t = life.clamp(0.0, 1.0) * attenuation;
        let grey = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        [
            rgb[0] + (grey - rgb[0]) * t,
            rgb[1] + (grey - rgb[1]) * t,
            rgb[2] + (grey - rgb[2]) * t,
        ]
    }

    /// Size multiplier at `life`, 0 at birth and 1 at death.
    pub fn size_at(&self, life: f32) -> f32 {
        let t = life.clamp(0.0, 1.0) * 3.0;
        let index = (t.floor() as usize).min(2);
        let f = t - index as f32;
        let a = self.size_over_life[index];
        let b = self.size_over_life[index + 1];
        a + (b - a) * f
    }

    /// Colour at `life`, blended between the two stops around it.
    pub fn colour_at(&self, life: f32) -> [f32; 3] {
        if self.colour_over_life.is_empty() {
            return [1.0; 3];
        }
        let mut stops = self.colour_over_life.clone();
        stops.sort_by(|a, b| a.at.total_cmp(&b.at));
        let life = life.clamp(0.0, 1.0);
        if life <= stops[0].at {
            return stops[0].rgb;
        }
        for pair in stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if life <= b.at {
                let span = (b.at - a.at).max(1.0e-5);
                let f = (life - a.at) / span;
                return [
                    a.rgb[0] + (b.rgb[0] - a.rgb[0]) * f,
                    a.rgb[1] + (b.rgb[1] - a.rgb[1]) * f,
                    a.rgb[2] + (b.rgb[2] - a.rgb[2]) * f,
                ];
            }
        }
        stops[stops.len() - 1].rgb
    }

    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "{:.0} puffs/s, {:.2}s life, {} · {}",
            self.rate.max(0.0),
            self.life,
            self.render.label(),
            if self.lit { "lit" } else { "unlit" },
        )
    }
}

/// One step of a puff: the drag pulls the speed down, the gravity pulls it
/// down along y, then the puff moves. A fixed step keeps a frame repeatable.
pub fn step(at: &mut [f32; 3], velocity: &mut [f32; 3], drag: f32, gravity: f32, dt: f32) {
    let dt = dt.max(0.0);
    let drag = drag.max(0.0);
    let damping = (-drag * dt).exp();
    for speed in velocity.iter_mut() {
        *speed *= damping;
    }
    velocity[1] -= gravity * dt;
    for (place, speed) in at.iter_mut().zip(velocity.iter()) {
        *place += speed * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_and_the_life_set_how_many_puffs_are_alive() {
        let params = ParticleParams {
            rate: 100.0,
            life: 2.0,
            ..ParticleParams::default()
        };
        assert_eq!(params.live_count(), 200);
        // A zero rate falls back to the count, and an empty cloud is never
        // smaller than one puff.
        let params = ParticleParams {
            rate: 0.0,
            count: 37,
            ..ParticleParams::default()
        };
        assert_eq!(params.live_count(), 37);
        let params = ParticleParams {
            rate: 0.0,
            count: 0,
            ..ParticleParams::default()
        };
        assert_eq!(params.live_count(), 1);
        let params = ParticleParams {
            rate: 1.0e9,
            ..ParticleParams::default()
        };
        assert_eq!(params.live_count(), PARTICLE_COUNT_MAX);
    }
}
