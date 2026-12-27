//! What a render pass shows and writes: the EmberGen pass choices.
//!
//! EmberGen gives every render pass a small dropdown with four outputs:
//! Combined, Motion Vector, Six Point and Data. The choice names the picture in
//! the corner of the viewport, the tag of the written file and the channels of
//! that file, so a Motion Vector pass writes velocity and a Data pass writes
//! the raw fields.

use std::collections::BTreeMap;

use openember_library::settings::ViewSettings;
use openember_render::Pass;

/// One slot in the settings for every pass of the renderer.
///
/// It is `Pass::ALL.len()`: the settings crate takes no dependency on the
/// renderer, so a test in this file holds the two numbers together.
#[cfg(test)]
pub const PASS_SLOTS: usize = 11;

/// A slot that holds no choice yet, so the pass keeps its own default.
pub const UNSET: u8 = u8::MAX;

/// What a pass shows and writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassKind {
    /// The graded look: smoke, fire, lights and background.
    #[default]
    Combined,
    /// The flow velocity as red, green and blue.
    MotionVector,
    /// The volume lit from six points, for shape over glow.
    SixPoint,
    /// The raw fields, density and temperature, with no lighting.
    Data,
}

impl PassKind {
    /// Every kind, in the EmberGen order.
    pub const ALL: [Self; 4] = [
        Self::Combined,
        Self::MotionVector,
        Self::SixPoint,
        Self::Data,
    ];

    /// The id saved in the settings file.
    pub fn id(self) -> u8 {
        match self {
            Self::Combined => 0,
            Self::MotionVector => 1,
            Self::SixPoint => 2,
            Self::Data => 3,
        }
    }

    /// The kind of a saved id, if any.
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// The name saved in the settings file and the export map.
    pub fn name(self) -> &'static str {
        match self {
            Self::Combined => "combined",
            Self::MotionVector => "motion-vector",
            Self::SixPoint => "six-point",
            Self::Data => "data",
        }
    }

    /// The EmberGen name on the dropdown.
    pub fn label(self) -> &'static str {
        match self {
            Self::Combined => "Combined",
            Self::MotionVector => "Motion Vector",
            Self::SixPoint => "Six Point",
            Self::Data => "Data",
        }
    }

    /// One line about the kind, in the words EmberGen uses.
    pub fn note(self) -> &'static str {
        match self {
            Self::Combined => "the combined image: smoke, fire, lights and background",
            Self::MotionVector => "the motion vectors of the flow as red, green and blue",
            Self::SixPoint => "six point lighting: the volume lit from six sides",
            Self::Data => "the data fields, density and temperature, with no lighting",
        }
    }

    /// The file name tag of the kind.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Combined => "combined",
            Self::MotionVector => "motion_vector",
            Self::SixPoint => "six_point",
            Self::Data => "data",
        }
    }

    /// The channels a file of this kind carries.
    pub fn channels(self) -> &'static [&'static str] {
        match self {
            Self::Combined => &["r", "g", "b", "a"],
            Self::MotionVector => &["vx", "vy", "vz"],
            Self::SixPoint => &["r", "g", "b"],
            Self::Data => &["density", "temperature"],
        }
    }

    /// The layers a multi-layer file holds, in the order they are written.
    ///
    /// The beauty layer comes from the frame itself; the others are rendered
    /// from the same fields the pass views read.
    pub fn layer_passes(self) -> &'static [(&'static str, Pass)] {
        match self {
            Self::Combined => &[
                ("beauty", Pass::Beauty),
                ("density", Pass::Density),
                ("temperature", Pass::Temperature),
                ("velocity", Pass::Velocity),
                ("pressure", Pass::Pressure),
            ],
            Self::MotionVector => &[("motion_vector", Pass::Velocity)],
            Self::SixPoint => &[("six_point", Pass::SixPoint)],
            Self::Data => &[
                ("density", Pass::Density),
                ("temperature", Pass::Temperature),
            ],
        }
    }

    /// The pass the kind renders.
    pub fn pass(self) -> Pass {
        match self {
            Self::Combined => Pass::Beauty,
            Self::MotionVector => Pass::Velocity,
            Self::SixPoint => Pass::SixPoint,
            Self::Data => Pass::Density,
        }
    }

    /// The real renderer pass this choice shows for a pass row. Combined keeps
    /// the pass the row names, so a row without a kind of its own still shows
    /// its native image; the other kinds show the pass they name.
    pub fn view_pass(self, native: Pass) -> Pass {
        match self {
            Self::Combined => native,
            other => other.pass(),
        }
    }

    /// The kind a pass shows when nothing else is chosen.
    ///
    /// The passes without a kind of their own, such as pressure or matte, show
    /// the combined image.
    pub fn from_pass(pass: Pass) -> Self {
        match pass {
            Pass::Beauty => Self::Combined,
            Pass::Velocity => Self::MotionVector,
            Pass::Shaded => Self::SixPoint,
            Pass::SixPoint => Self::SixPoint,
            Pass::Density => Self::Data,
            Pass::Fuel => Self::Data,
            _ => Self::Combined,
        }
    }

    /// The kind with this saved name, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// The kind a pass shows in this view. A name that is not a pass shows the
/// combined image.
pub fn kind_for(view: &ViewSettings, pass_name: &str) -> PassKind {
    let Some(pass) = Pass::from_name(pass_name) else {
        return PassKind::Combined;
    };
    match view.pass_kinds.get(pass.id() as usize).copied() {
        Some(id) if id != UNSET => PassKind::from_id(id).unwrap_or(PassKind::Combined),
        _ => PassKind::from_pass(pass),
    }
}

/// Stores the kind of one pass in the view settings.
pub fn set_kind(view: &mut ViewSettings, pass_name: &str, kind: PassKind) {
    let Some(pass) = Pass::from_name(pass_name) else {
        return;
    };
    if let Some(slot) = view.pass_kinds.get_mut(pass.id() as usize) {
        *slot = kind.id();
    }
}

/// The choices of the view, as the map an export run reads.
pub fn export_map(view: &ViewSettings) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for pass in Pass::ALL {
        let kind = kind_for(view, pass.name());
        out.insert(pass.name().to_string(), kind.name().to_string());
    }
    out
}

/// The kind an export run uses for one pass name.
pub fn from_settings(map: &BTreeMap<String, String>, pass_name: &str) -> PassKind {
    map.get(pass_name)
        .and_then(|name| PassKind::from_name(name))
        .unwrap_or_else(|| PassKind::from_pass(Pass::from_name(pass_name).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_kinds_are_in_embergen_order() {
        let labels: Vec<&str> = PassKind::ALL.iter().map(|kind| kind.label()).collect();
        assert_eq!(
            labels,
            ["Combined", "Motion Vector", "Six Point", "Data"],
            "the dropdown order is the EmberGen one"
        );
    }

    #[test]
    fn every_kind_keeps_its_name_and_id() {
        for (index, kind) in PassKind::ALL.into_iter().enumerate() {
            assert_eq!(kind.id() as usize, index, "ids follow ALL");
            assert_eq!(PassKind::from_id(kind.id()), Some(kind));
            assert_eq!(PassKind::from_name(kind.name()), Some(kind));
            assert!(!kind.tag().is_empty());
            assert!(!kind.note().is_empty());
        }
        assert_eq!(PassKind::from_name("nope"), None);
        assert_eq!(PassKind::from_id(99), None);
        assert_eq!(PassKind::default(), PassKind::Combined);
    }

    #[test]
    fn a_pass_maps_back_to_its_kind() {
        assert_eq!(PassKind::from_pass(Pass::Beauty), PassKind::Combined);
        assert_eq!(PassKind::from_pass(Pass::Velocity), PassKind::MotionVector);
        assert_eq!(PassKind::from_pass(Pass::Shaded), PassKind::SixPoint);
        assert_eq!(PassKind::from_pass(Pass::Density), PassKind::Data);
        // The passes without a kind of their own show the combined image.
        for pass in [Pass::Pressure, Pass::Matte, Pass::Depth, Pass::Isosurface] {
            assert_eq!(PassKind::from_pass(pass), PassKind::Combined);
        }
        // The three data kinds render the pass they name.
        assert_eq!(PassKind::MotionVector.pass(), Pass::Velocity);
        assert_eq!(PassKind::SixPoint.pass(), Pass::SixPoint);
        assert_eq!(PassKind::Data.pass(), Pass::Density);
        assert_eq!(PassKind::Combined.pass(), Pass::Beauty);
        assert_eq!(PassKind::Combined.view_pass(Pass::Velocity), Pass::Velocity);
        assert_eq!(
            PassKind::MotionVector.view_pass(Pass::Beauty),
            Pass::Velocity
        );
        assert_eq!(PassKind::SixPoint.view_pass(Pass::Beauty), Pass::SixPoint);
        assert_eq!(PassKind::Data.view_pass(Pass::Beauty), Pass::Density);
    }

    #[test]
    fn the_channels_of_each_kind() {
        assert_eq!(PassKind::Combined.channels(), ["r", "g", "b", "a"]);
        assert_eq!(PassKind::MotionVector.channels(), ["vx", "vy", "vz"]);
        assert_eq!(PassKind::SixPoint.channels(), ["r", "g", "b"]);
        assert_eq!(PassKind::Data.channels(), ["density", "temperature"]);
    }

    #[test]
    fn the_layers_of_a_motion_vector_and_a_data_file() {
        assert_eq!(
            PassKind::MotionVector.layer_passes(),
            &[("motion_vector", Pass::Velocity)],
            "a motion vector file holds velocity only"
        );
        assert_eq!(
            PassKind::Data.layer_passes(),
            &[
                ("density", Pass::Density),
                ("temperature", Pass::Temperature)
            ],
            "a data file holds the raw fields"
        );
        assert_eq!(
            PassKind::SixPoint.layer_passes(),
            &[("six_point", Pass::SixPoint)]
        );
        let combined: Vec<&str> = PassKind::Combined
            .layer_passes()
            .iter()
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(
            combined,
            ["beauty", "density", "temperature", "velocity", "pressure"]
        );
    }

    #[test]
    fn a_choice_round_trips_through_the_view_settings() {
        let mut view = ViewSettings::default();
        // Nothing chosen: every pass keeps its own default.
        assert_eq!(kind_for(&view, "beauty"), PassKind::Combined);
        assert_eq!(kind_for(&view, "velocity"), PassKind::MotionVector);
        set_kind(&mut view, "velocity", PassKind::Data);
        assert_eq!(kind_for(&view, "velocity"), PassKind::Data);
        set_kind(&mut view, "beauty", PassKind::SixPoint);
        assert_eq!(kind_for(&view, "beauty"), PassKind::SixPoint);
        // The map an export run reads carries both choices.
        let map = export_map(&view);
        assert_eq!(map.get("velocity").map(String::as_str), Some("data"));
        assert_eq!(map.get("beauty").map(String::as_str), Some("six-point"));
        // An unknown pass name changes nothing.
        set_kind(&mut view, "nope", PassKind::Data);
        assert_eq!(kind_for(&view, "nope"), PassKind::Combined);
    }

    #[test]
    fn the_export_map_picks_the_kind_of_a_pass() {
        let mut map = BTreeMap::new();
        map.insert("velocity".to_string(), "motion-vector".to_string());
        assert_eq!(from_settings(&map, "velocity"), PassKind::MotionVector);
        // No choice: the pass name decides.
        assert_eq!(from_settings(&map, "density"), PassKind::Data);
        assert_eq!(from_settings(&map, "beauty"), PassKind::Combined);
        // A broken name falls back to the pass default.
        let mut broken = BTreeMap::new();
        broken.insert("beauty".to_string(), "nope".to_string());
        assert_eq!(from_settings(&broken, "beauty"), PassKind::Combined);
    }

    #[test]
    fn the_settings_have_one_slot_per_pass() {
        assert_eq!(
            PASS_SLOTS,
            Pass::ALL.len(),
            "the settings file keeps one kind per render pass"
        );
    }
}
