//! The render passes: one march, nine possible outputs.

/// One output of the raymarch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pass {
    /// The graded look: smoke, fire, lights and background.
    #[default]
    Beauty,
    /// Smoke density as a greyscale image.
    Density,
    /// Temperature through the fire ramp.
    Temperature,
    /// Flow direction as red, green and blue, or speed through the ramp.
    Velocity,
    /// The pressure field of the last projection solve, grey with a warm and
    /// cool sign tint. It is not the divergence: it carries the pressure that
    /// removes the divergence, so a swirl shows a dipole where the smoke turns.
    Pressure,
    /// White coverage on a transparent background.
    Matte,
    /// Distance to the first smoke sample on a transparent background.
    Depth,
    /// The smoke surface at a threshold, shaded from the density gradient.
    Isosurface,
    /// The graded look with a stronger light term, for shape over glow.
    Shaded,
    /// The volume lit from six directions around each sample.
    SixPoint,
    /// The solver fuel field through the Fuel tab range and colour.
    Fuel,
    /// The light the volume gives off, with no scattering or background.
    Emission,
    /// Screen-biased flow vector: red X, green Y, blue depth.
    MotionVector,
    /// Density gradient normal, mapped from -1..1 to 0..1.
    Normal,
    /// Shadow transmittance of each sample: 1 is fully lit, 0 in shadow.
    Shadow,
    /// Light the smoke scatters with no emission term.
    Scattering,
}

impl Pass {
    /// Every pass, in id order.
    pub const ALL: [Self; 16] = [
        Self::Beauty,
        Self::Density,
        Self::Temperature,
        Self::Velocity,
        Self::Pressure,
        Self::Matte,
        Self::Depth,
        Self::Isosurface,
        Self::Shaded,
        Self::SixPoint,
        Self::Fuel,
        Self::Emission,
        Self::MotionVector,
        Self::Normal,
        Self::Shadow,
        Self::Scattering,
    ];

    /// The id the shader reads, the index in [`Self::ALL`].
    pub fn id(self) -> u32 {
        match self {
            Self::Beauty => 0,
            Self::Density => 1,
            Self::Temperature => 2,
            Self::Velocity => 3,
            Self::Pressure => 4,
            Self::Matte => 5,
            Self::Depth => 6,
            Self::Isosurface => 7,
            Self::Shaded => 8,
            Self::SixPoint => 9,
            Self::Fuel => 10,
            Self::Emission => 11,
            Self::MotionVector => 12,
            Self::Normal => 13,
            Self::Shadow => 14,
            Self::Scattering => 15,
        }
    }

    /// The name saved in a scene file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Beauty => "beauty",
            Self::Density => "density",
            Self::Temperature => "temperature",
            Self::Velocity => "velocity",
            Self::Pressure => "pressure",
            Self::Matte => "matte",
            Self::Depth => "depth",
            Self::Isosurface => "isosurface",
            Self::Shaded => "shaded",
            Self::SixPoint => "six-point",
            Self::Fuel => "fuel",
            Self::Emission => "emission",
            Self::MotionVector => "motion-vector",
            Self::Normal => "normal",
            Self::Shadow => "shadow",
            Self::Scattering => "scattering",
        }
    }

    /// The name shown on a button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Beauty => "Beauty",
            Self::Density => "Density",
            Self::Temperature => "Temperature",
            Self::Velocity => "Velocity",
            Self::Pressure => "Pressure",
            Self::Matte => "Matte",
            Self::Depth => "Depth",
            Self::Isosurface => "Isosurface",
            Self::Shaded => "Shaded",
            Self::SixPoint => "Six Point",
            Self::Fuel => "Fuel",
            Self::Emission => "Emission",
            Self::MotionVector => "Motion Vector",
            Self::Normal => "Normal",
            Self::Shadow => "Shadow",
            Self::Scattering => "Scattering",
        }
    }

    /// The pass with this saved name, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL.into_iter().find(|pass| pass.name() == name)
    }

    /// True when the pass shows raw field values instead of the graded look.
    pub fn is_data(self) -> bool {
        !matches!(self, Self::Beauty | Self::Shaded | Self::SixPoint)
    }

    /// True when the pass writes a transparent background.
    pub fn is_cutout(self) -> bool {
        matches!(self, Self::Matte | Self::Depth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pass_name_maps_back() {
        for (index, pass) in Pass::ALL.into_iter().enumerate() {
            assert_eq!(pass.id() as usize, index, "ids follow ALL");
            assert_eq!(Pass::from_name(pass.name()), Some(pass));
        }
        assert_eq!(Pass::from_name("nope"), None);
        assert_eq!(Pass::default(), Pass::Beauty);
    }
}
