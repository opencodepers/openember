//! What the library knows about each preset, and how it is filtered.

use std::path::PathBuf;

/// Where a preset card comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetSource {
    /// A shipped preset built into the app.
    Builtin,
    /// A shipped example file in `assets/samples/` or `assets/examples/`.
    Example,
    /// A `.ember` or `.oeg` file in the user's preset folder.
    Saved,
}

impl PresetSource {
    /// Word shown on the source filter.
    pub fn label(self) -> &'static str {
        match self {
            Self::Builtin => "built-in",
            Self::Example => "example",
            Self::Saved => "saved",
        }
    }

    /// All three, in menu order.
    pub const ALL: [PresetSource; 3] = [Self::Builtin, Self::Example, Self::Saved];
}

/// One preset as the library lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetInfo {
    /// Preset name, also the id used for favourites and use counts.
    pub id: String,
    /// Title on the card.
    pub title: String,
    /// One line about the effect.
    pub description: String,
    /// Search words.
    pub tags: Vec<String>,
    /// Solver resolution.
    pub resolution: u32,
    /// Frames in the timeline range.
    pub frames: u32,
    /// True for a shipped preset, false for a file in the preset folder.
    pub builtin: bool,
    /// True for a shipped example file under `assets/samples` or `assets/examples`.
    pub example: bool,
    /// File on disk, for a user preset.
    pub path: Option<PathBuf>,
    /// Folder of a saved preset under the presets folder, `""` for a shipped
    /// preset or a file directly in the presets folder.
    pub folder: String,
    /// True when the preset has a star.
    pub favourite: bool,
    /// How many times it was opened.
    pub uses: u32,
    /// Seconds since the epoch, for the newest sort.
    pub modified: u64,
}

impl PresetInfo {
    /// Where this card comes from.
    pub fn source(&self) -> PresetSource {
        if self.builtin {
            PresetSource::Builtin
        } else if self.example {
            PresetSource::Example
        } else {
            PresetSource::Saved
        }
    }
}

/// The broad kind of an effect, read from the tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A flame.
    Fire,
    /// Smoke, steam, mist or dust.
    Smoke,
    /// A blast.
    Explosion,
    /// Loose particles.
    Particles,
}

impl Kind {
    /// The tag that marks this kind.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Smoke => "smoke",
            Self::Explosion => "explosion",
            Self::Particles => "particles",
        }
    }

    /// Word shown on the filter button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Smoke => "smoke",
            Self::Explosion => "explosion",
            Self::Particles => "particles",
        }
    }

    /// All four, in menu order.
    pub const ALL: [Kind; 4] = [Self::Fire, Self::Smoke, Self::Explosion, Self::Particles];
}

/// How the grid is ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    /// Title, A to Z.
    #[default]
    Name,
    /// Newest file first.
    Newest,
    /// Most opened first.
    MostUsed,
}

impl Sort {
    /// Word shown on the sort button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Newest => "newest",
            Self::MostUsed => "most used",
        }
    }

    /// All three, in menu order.
    pub const ALL: [Sort; 3] = [Self::Name, Self::Newest, Self::MostUsed];
}

/// What the user typed and picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// Words to match against title, description and tags.
    pub query: String,
    /// Tag chips that must all match.
    pub tags: Vec<String>,
    /// Exact solver resolution, or any.
    pub size: Option<u32>,
    /// Broad kind, or any.
    pub kind: Option<Kind>,
    /// Where the card comes from, or any.
    pub source: Option<PresetSource>,
    /// Grid order.
    pub sort: Sort,
}
