//! Export variations: one seed, four numbers, and a patched document.
//!
//! A variation is a row of the export variations window. Its seed sets the
//! resolution, the frame count, the emitter rate and the colour, so the same
//! seed always gives the same run. [`Variation::apply`] returns a copy of the
//! document with those four values in place; the artist's document is not
//! touched.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::document::Document;
use crate::node::NodeKind;

/// Resolutions a variation picks from, longest axis in cells.
pub const VARIATION_RESOLUTIONS: [u32; 4] = [64, 96, 128, 160];

/// Frame counts a variation picks from.
pub const VARIATION_FRAMES_MIN: u32 = 8;
/// Longest run a variation picks, in frames.
pub const VARIATION_FRAMES_MAX: u32 = 24;

/// Rate multiplier a variation picks from.
pub const VARIATION_RATE_MIN: f32 = 0.5;
/// Largest rate multiplier a variation picks.
pub const VARIATION_RATE_MAX: f32 = 2.0;

/// One variation of the export: a name, a seed and the values the seed set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Variation {
    /// Name of the row and of the folder it writes.
    pub name: String,
    /// Seed that sets the four values below.
    pub seed: u32,
    /// Grid resolution on the longest axis.
    pub resolution: u32,
    /// Frames the run writes.
    pub frames: u32,
    /// Multiplier on the fuel of every emitter and on every particle rate.
    pub rate: f32,
    /// Fire colour, 0 is the coolest and 1 the hottest end of the ramp.
    pub colour: f32,
}

impl Default for Variation {
    fn default() -> Self {
        Self::from_seed(1)
    }
}

impl Variation {
    /// A row for `seed`, with the four values that seed picks.
    pub fn from_seed(seed: u32) -> Self {
        let mut variation = Self {
            name: format!("seed {seed}"),
            seed,
            resolution: 128,
            frames: 16,
            rate: 1.0,
            colour: 0.5,
        };
        variation.reroll();
        variation
    }

    /// Picks the four values again from the seed. The name stays.
    pub fn reroll(&mut self) {
        let mut rng = Rng::new(self.seed);
        let pick = rng.below(VARIATION_RESOLUTIONS.len() as u32) as usize;
        self.resolution = VARIATION_RESOLUTIONS[pick];
        let span = VARIATION_FRAMES_MAX - VARIATION_FRAMES_MIN + 1;
        self.frames = VARIATION_FRAMES_MIN + rng.below(span);
        let rate = VARIATION_RATE_MIN + rng.unit() * (VARIATION_RATE_MAX - VARIATION_RATE_MIN);
        self.rate = round2(rate);
        self.colour = round2(rng.unit());
    }

    /// The document with this variation in place.
    ///
    /// The resolution goes to the Simulation node, the rate scales the fuel of
    /// every emitter and the birth rate of every particle emitter, and the
    /// colour moves the fire ramp of the Render node.
    pub fn apply(&self, document: &Document) -> Document {
        let mut out = document.clone();
        out.graph.set_resolution(self.resolution.max(2));
        let ids: Vec<crate::NodeId> = out.graph.nodes().iter().map(|node| node.id).collect();
        for id in ids {
            let Some(node) = out.graph.node_mut(id) else {
                continue;
            };
            match &mut node.kind {
                NodeKind::Emitter(params) => {
                    params.fuel = (params.fuel * self.rate).max(0.0);
                }
                NodeKind::ParticleEmitter(params) => {
                    params.rate = (params.rate * self.rate).max(0.0);
                }
                NodeKind::Render(params) => {
                    params.blackbody_ramp_position = ramp_position(self.colour);
                }
                _ => {}
            }
        }
        out
    }

    /// The folder this variation writes, safe for a file name.
    pub fn folder_name(&self) -> String {
        let mut out = String::with_capacity(self.name.len());
        for ch in self.name.chars() {
            let ch = ch.to_ascii_lowercase();
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
            } else if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
        }
        let trimmed = out.trim_matches('-').to_string();
        if trimmed.is_empty() {
            format!("variation-{}", self.seed)
        } else {
            trimmed
        }
    }
}

/// The blackbody ramp position a colour in 0 to 1 means: 0.4 to 2.4.
pub fn ramp_position(colour: f32) -> f32 {
    let colour = if colour.is_finite() {
        colour.clamp(0.0, 1.0)
    } else {
        0.5
    };
    0.4 + colour * 2.0
}

/// Two decimals, so a row and a saved document show the same number.
fn round2(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

/// Every variation applied in list order: the folder name and its document.
pub fn apply_all(document: &Document, variations: &[Variation]) -> Vec<(String, Document)> {
    variations
        .iter()
        .map(|variation| (variation.folder_name(), variation.apply(document)))
        .collect()
}

/// One parameter the variation plan can vary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariationParam {
    /// Key in the plan, the scene and the manifest.
    pub key: &'static str,
    /// Label in the window and the docs.
    pub label: &'static str,
    /// Default low end.
    pub min: f32,
    /// Default high end.
    pub max: f32,
    /// Default step.
    pub step: f32,
    /// True when values are whole numbers.
    pub whole: bool,
    /// True when the default plan varies this parameter.
    pub enabled: bool,
}

/// Every parameter a variation plan knows, in window order.
pub const VARIATION_PARAMS: &[VariationParam] = &[
    VariationParam {
        key: "pressure_iterations",
        label: "Projection iterations",
        min: 8.0,
        max: 36.0,
        step: 4.0,
        whole: true,
        enabled: true,
    },
    VariationParam {
        key: "subgrid_strength",
        label: "Sub-grid turbulence",
        min: 0.0,
        max: 0.8,
        step: 0.1,
        whole: false,
        enabled: true,
    },
    VariationParam {
        key: "resolution",
        label: "Grid resolution",
        min: 48.0,
        max: 64.0,
        step: 16.0,
        whole: true,
        enabled: true,
    },
    VariationParam {
        key: "projection_relax",
        label: "Projection smooth weight",
        min: 0.8,
        max: 1.0,
        step: 0.05,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "mac_cormack",
        label: "MacCormack advection",
        min: 0.0,
        max: 1.0,
        step: 1.0,
        whole: true,
        enabled: false,
    },
    VariationParam {
        key: "subgrid_scale",
        label: "Sub-grid scale",
        min: 2.0,
        max: 6.0,
        step: 0.5,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "frames",
        label: "Frames per run",
        min: 6.0,
        max: 14.0,
        step: 2.0,
        whole: true,
        enabled: false,
    },
    VariationParam {
        key: "fuel",
        label: "Emitter fuel",
        min: 0.6,
        max: 1.6,
        step: 0.1,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "rate",
        label: "Particle rate",
        min: 0.6,
        max: 1.6,
        step: 0.1,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "buoyancy",
        label: "Buoyancy",
        min: 0.4,
        max: 1.4,
        step: 0.1,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "vorticity",
        label: "Vorticity",
        min: 0.1,
        max: 1.0,
        step: 0.1,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "turbulence",
        label: "Turbulence",
        min: 0.0,
        max: 1.2,
        step: 0.1,
        whole: false,
        enabled: false,
    },
    VariationParam {
        key: "colour",
        label: "Fire ramp position",
        min: 0.0,
        max: 1.0,
        step: 0.1,
        whole: false,
        enabled: false,
    },
];

/// Looks up one parameter descriptor.
pub fn variation_param(key: &str) -> Option<&'static VariationParam> {
    VARIATION_PARAMS.iter().find(|param| param.key == key)
}

/// How one axis picks its values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariationMode {
    /// A seeded value between the low and the high end.
    #[default]
    Range,
    /// Values stepping up from the low end by the step.
    Step,
}

impl VariationMode {
    /// Label in the window.
    pub fn label(self) -> &'static str {
        match self {
            Self::Range => "Min/max",
            Self::Step => "Step",
        }
    }

    /// Parses `range`/`minmax` or `step`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "range" | "min/max" | "minmax" => Some(Self::Range),
            "step" | "steps" => Some(Self::Step),
            _ => None,
        }
    }
}

/// One parameter row of the variation plan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VariationAxis {
    /// Parameter key, see [`VARIATION_PARAMS`].
    pub key: String,
    /// True when the plan varies this parameter.
    pub enabled: bool,
    /// Seeded range or stepped sweep.
    pub mode: VariationMode,
    /// Low end.
    pub min: f32,
    /// High end.
    pub max: f32,
    /// Step, also used to snap range values when above zero.
    pub step: f32,
}

impl Default for VariationAxis {
    fn default() -> Self {
        Self::for_param(&VARIATION_PARAMS[0])
    }
}

impl VariationAxis {
    /// Default row for one parameter.
    pub fn for_param(param: &VariationParam) -> Self {
        Self {
            key: param.key.to_string(),
            enabled: param.enabled,
            mode: VariationMode::Range,
            min: param.min,
            max: param.max,
            step: param.step,
        }
    }
}

/// The plan of the export variations window, saved with the document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VariationPlan {
    /// Seed of the whole plan.
    pub seed: u32,
    /// Number of variations to make.
    pub count: u32,
    /// One row per known parameter.
    pub axes: Vec<VariationAxis>,
}

impl Default for VariationPlan {
    fn default() -> Self {
        Self {
            seed: 7,
            count: 6,
            axes: VARIATION_PARAMS
                .iter()
                .map(VariationAxis::for_param)
                .collect(),
        }
    }
}

impl VariationPlan {
    /// Adds any missing known axes and clamps the count.
    pub fn normalized(&self) -> Self {
        let mut out = self.clone();
        out.count = out.count.clamp(1, 64);
        for param in VARIATION_PARAMS {
            if !out.axes.iter().any(|axis| axis.key == param.key) {
                out.axes.push(VariationAxis::for_param(param));
            }
        }
        out.axes.retain(|axis| variation_param(&axis.key).is_some());
        for axis in &mut out.axes {
            if !axis.min.is_finite() {
                axis.min = 0.0;
            }
            if !axis.max.is_finite() {
                axis.max = axis.min;
            }
            if axis.max < axis.min {
                std::mem::swap(&mut axis.min, &mut axis.max);
            }
            if !axis.step.is_finite() || axis.step < 0.0 {
                axis.step = 0.0;
            }
        }
        out
    }

    /// Makes every variation row. The same plan always gives byte-identical
    /// rows and the same seed gives the same values everywhere.
    pub fn rows(&self) -> Vec<VariationRow> {
        let plan = self.normalized();
        (0..plan.count)
            .map(|index| {
                let row_seed = plan.seed.wrapping_add(index);
                let mut rng = Rng::new(plan.seed ^ 0x9e37_79b9 ^ index.wrapping_mul(0x85eb_ca6b));
                let mut values = BTreeMap::new();
                for axis in &plan.axes {
                    let param = variation_param(&axis.key).expect("normalized axis");
                    let value = match axis.mode {
                        VariationMode::Range => {
                            let raw = axis.min + rng.unit() * (axis.max - axis.min);
                            let snapped = if axis.step > 0.0 {
                                axis.min + ((raw - axis.min) / axis.step).round() * axis.step
                            } else {
                                raw
                            };
                            round_value(snapped, param.whole)
                        }
                        VariationMode::Step => {
                            let stepped = axis.min + index as f32 * axis.step;
                            let capped = if axis.max > axis.min {
                                stepped.min(axis.max)
                            } else {
                                stepped
                            };
                            round_value(capped, param.whole)
                        }
                    };
                    if axis.enabled {
                        values.insert(axis.key.clone(), value);
                    }
                }
                let folder = format!("variation-{:02}", index + 1);
                VariationRow {
                    index,
                    name: format!("Variation {:02}", index + 1),
                    folder,
                    seed: row_seed,
                    values,
                }
            })
            .collect()
    }
}

/// One variation the plan made: a name, a seed and the values of the axes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariationRow {
    /// Zero based position in the list.
    pub index: u32,
    /// Label in the list.
    pub name: String,
    /// Subfolder and file stem of this variation.
    pub folder: String,
    /// Seed of this row.
    pub seed: u32,
    /// Parameter values by key.
    pub values: BTreeMap<String, f32>,
}

impl VariationRow {
    /// The document with this row applied. The artist's document stays whole.
    pub fn apply(&self, document: &Document) -> Document {
        let mut out = document.clone();
        for (key, value) in &self.values {
            let value = if value.is_finite() { *value } else { 0.0 };
            match key.as_str() {
                "resolution" => {
                    let cells = round_value(value, true).clamp(16.0, 512.0) as u32;
                    out.graph.set_resolution(cells.max(2));
                }
                "fuel" | "rate" | "colour" => {
                    let ids: Vec<crate::NodeId> =
                        out.graph.nodes().iter().map(|node| node.id).collect();
                    for id in ids {
                        let Some(node) = out.graph.node_mut(id) else {
                            continue;
                        };
                        match &mut node.kind {
                            NodeKind::Emitter(params) if key == "fuel" => {
                                params.fuel = (params.fuel * value).max(0.0);
                            }
                            NodeKind::ParticleEmitter(params) if key == "rate" => {
                                params.rate = (params.rate * value).max(0.0);
                            }
                            NodeKind::Render(params) if key == "colour" => {
                                params.blackbody_ramp_position = ramp_position(value);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    let ids: Vec<crate::NodeId> =
                        out.graph.nodes().iter().map(|node| node.id).collect();
                    for id in ids {
                        let Some(node) = out.graph.node_mut(id) else {
                            continue;
                        };
                        let NodeKind::Simulation(params) = &mut node.kind else {
                            continue;
                        };
                        match key.as_str() {
                            "pressure_iterations" => {
                                params.pressure_iterations =
                                    round_value(value, true).clamp(1.0, 128.0) as u32;
                            }
                            "projection_relax" => {
                                params.set_projection_relax(value);
                            }
                            "mac_cormack" => params.mac_cormack = value >= 0.5,
                            "subgrid_strength" => params.subgrid_strength = value.clamp(0.0, 2.0),
                            "subgrid_scale" => params.subgrid_scale = value.clamp(0.1, 16.0),
                            "buoyancy" => params.buoyancy = value,
                            "vorticity" => params.vorticity_confinement = value,
                            "turbulence" => params.turbulence = value,
                            _ => {}
                        }
                    }
                }
            }
        }
        out
    }

    /// Frames this row writes: the `frames` value when the plan varies it,
    /// otherwise `fallback`.
    pub fn frames(&self, fallback: u32) -> u32 {
        self.values
            .get("frames")
            .map(|value| round_value(*value, true).clamp(1.0, 240.0) as u32)
            .unwrap_or(fallback)
            .max(1)
    }
}

/// Rounds a value the way the window shows it.
fn round_value(value: f32, whole: bool) -> f32 {
    if whole {
        value.round()
    } else {
        (value * 10000.0).round() / 10000.0
    }
}

/// A small xorshift generator: the same seed gives the same rows everywhere.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        // A zero state would stay zero, so it is moved to an odd number.
        Self(seed ^ 0x9e37_79b9)
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// A number from 0 up to but not including `bound`.
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.next() % bound
    }

    /// A number from 0 up to but not including 1.
    fn unit(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    /// The four values of a variation, for comparing two rows.
    fn values(variation: &Variation) -> (u32, u32, f32, f32) {
        (
            variation.resolution,
            variation.frames,
            variation.rate,
            variation.colour,
        )
    }

    #[test]
    fn the_same_seed_gives_the_same_four_values() {
        let a = Variation::from_seed(7);
        let b = Variation::from_seed(7);
        assert_eq!(values(&a), values(&b));
        assert_eq!(a, b);
        // Rerolling the same seed lands on the same numbers again.
        let mut again = a.clone();
        again.reroll();
        assert_eq!(again, a);
        assert!(VARIATION_RESOLUTIONS.contains(&a.resolution));
        assert!((VARIATION_FRAMES_MIN..=VARIATION_FRAMES_MAX).contains(&a.frames));
        assert!((VARIATION_RATE_MIN..=VARIATION_RATE_MAX).contains(&a.rate));
        assert!((0.0..=1.0).contains(&a.colour));
    }

    #[test]
    fn another_seed_gives_other_values() {
        let rows: Vec<Variation> = (1..=12).map(Variation::from_seed).collect();
        let mut seen = Vec::new();
        for row in &rows {
            seen.push(values(row));
        }
        let mut unique = seen.clone();
        unique.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
        unique.dedup();
        assert!(
            unique.len() >= 8,
            "twelve seeds gave only {} different rows: {seen:?}",
            unique.len()
        );
        // Rerolling a changed seed moves the numbers, and the name stays.
        let mut row = Variation::from_seed(3);
        let before = values(&row);
        row.seed = 987;
        row.reroll();
        assert_eq!(row.name, "seed 3");
        assert_ne!(before, values(&row));
    }

    #[test]
    fn applying_a_variation_moves_the_resolution_the_rate_and_the_colour() {
        let document = presets::plume_document();
        let variation = Variation {
            name: "hot and small".to_string(),
            seed: 42,
            resolution: 64,
            frames: 10,
            rate: 2.0,
            colour: 1.0,
        };
        let applied = variation.apply(&document);
        assert_ne!(applied, document, "the variation changes the document");
        assert_eq!(
            applied.compile().expect("compile").resolution,
            64,
            "the compiled scene uses the variation resolution"
        );
        // The fuel of every emitter is scaled, and the artist's copy is whole.
        let fueled = |document: &Document| -> Vec<f32> {
            document
                .graph
                .nodes()
                .iter()
                .filter_map(|node| match &node.kind {
                    NodeKind::Emitter(params) => Some(params.fuel),
                    _ => None,
                })
                .collect()
        };
        let before = fueled(&document);
        let after = fueled(&applied);
        assert_eq!(before.len(), after.len());
        assert!(!before.is_empty(), "the plume has an emitter");
        for (was, now) in before.iter().zip(after.iter()) {
            assert!((now - was * 2.0).abs() < 1.0e-5, "{was} became {now}");
        }
        // The colour moves the fire ramp.
        let ramp = applied
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Render(params) => Some(params.blackbody_ramp_position),
                _ => None,
            })
            .expect("a render node");
        assert!((ramp - ramp_position(1.0)).abs() < 1.0e-5, "{ramp}");
        assert_eq!(fueled(&document), before, "the document is untouched");
    }

    #[test]
    fn apply_all_keeps_the_list_order() {
        let document = presets::plume_document();
        let rows = vec![
            Variation::from_seed(11),
            Variation::from_seed(12),
            Variation::from_seed(13),
        ];
        let applied = apply_all(&document, &rows);
        assert_eq!(applied.len(), 3);
        let names: Vec<&str> = applied.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            rows.iter()
                .map(|row| row.folder_name())
                .collect::<Vec<String>>()
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>()
        );
        assert!(apply_all(&document, &[]).is_empty());
    }

    #[test]
    fn a_folder_name_is_safe() {
        let mut row = Variation::from_seed(5);
        assert_eq!(row.folder_name(), "seed-5");
        row.name = "  Hot / Smoky #2  ".to_string();
        assert_eq!(row.folder_name(), "hot-smoky-2");
        row.name = "!!!".to_string();
        assert_eq!(row.folder_name(), "variation-5");
        row.name = "MixedCase".to_string();
        assert_eq!(row.folder_name(), "mixedcase");
    }

    #[test]
    fn the_same_plan_gives_byte_identical_rows_and_values() {
        let plan = VariationPlan::default();
        let a = plan.rows();
        let b = VariationPlan {
            seed: 7,
            ..VariationPlan::default()
        }
        .rows();
        assert_eq!(a.len(), 6);
        assert_eq!(a, b);
        assert_eq!(
            serde_json::to_string_pretty(&a).expect("rows json"),
            serde_json::to_string_pretty(&b).expect("rows json"),
            "the same seed must give byte-identical variation rows"
        );
        let other = VariationPlan {
            seed: 8,
            ..VariationPlan::default()
        }
        .rows();
        assert_ne!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&other).unwrap()
        );
        for row in &a {
            assert!(row.values.contains_key("pressure_iterations"));
            assert!(row.values.contains_key("subgrid_strength"));
            assert!(row.values.contains_key("resolution"));
            assert!(row.values["pressure_iterations"] >= 8.0);
            assert!(row.values["pressure_iterations"] <= 36.0);
        }
    }

    #[test]
    fn step_mode_and_a_disabled_axis_are_respected() {
        let mut plan = VariationPlan {
            count: 4,
            ..VariationPlan::default()
        };
        for axis in &mut plan.axes {
            axis.enabled = false;
        }
        plan.axes[0].enabled = true;
        plan.axes[0].mode = VariationMode::Step;
        plan.axes[0].min = 10.0;
        plan.axes[0].step = 5.0;
        plan.axes[0].max = 30.0;
        let rows = plan.rows();
        let values: Vec<f32> = rows
            .iter()
            .map(|row| row.values["pressure_iterations"])
            .collect();
        assert_eq!(values, vec![10.0, 15.0, 20.0, 25.0]);
        assert!(rows.iter().all(|row| row.values.len() == 1));
    }

    #[test]
    fn a_row_writes_solver_tuning_and_the_document_stays_whole() {
        let document = presets::plume_document();
        let mut row = VariationPlan::default().rows().remove(0);
        row.values.insert("mac_cormack".to_string(), 1.0);
        row.values.insert("pressure_iterations".to_string(), 12.0);
        row.values.insert("subgrid_strength".to_string(), 0.3);
        row.values.insert("resolution".to_string(), 48.0);
        row.values.insert("frames".to_string(), 9.0);
        let applied = row.apply(&document);
        let applied_sim = applied.graph.simulation().expect("simulation");
        let NodeKind::Simulation(params) = &applied_sim.kind else {
            panic!("simulation")
        };
        assert_eq!(params.pressure_iterations, 12);
        assert!(params.mac_cormack);
        assert!((params.subgrid_strength - 0.3).abs() < 1.0e-5);
        assert_eq!(applied.compile().expect("compile").resolution, 48);
        assert_eq!(row.frames(24), 9);
        let original_sim = document.graph.simulation().expect("simulation");
        let NodeKind::Simulation(original) = &original_sim.kind else {
            panic!("simulation")
        };
        assert_ne!(original.pressure_iterations, 12);
        assert!(!original.mac_cormack);
    }

    #[test]
    fn the_ramp_position_stays_in_range() {
        assert!((ramp_position(0.0) - 0.4).abs() < 1.0e-5);
        assert!((ramp_position(1.0) - 2.4).abs() < 1.0e-5);
        assert!((ramp_position(-3.0) - 0.4).abs() < 1.0e-5);
        assert!((ramp_position(f32::NAN) - 1.4).abs() < 1.0e-5);
    }
}
