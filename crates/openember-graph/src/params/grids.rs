//! The grids of the Simulation node: which fields get their own resolution.
//!
//! The main grid always runs at `grid_resolution` and carries every field. Each
//! role here may ask for a second grid at half or a quarter of that resolution,
//! so smoke, fire, embers and a custom field can cost different amounts. A
//! divisor of 1 (or 0 for a custom grid) means the field rides on the main grid
//! and no extra grid is built.

use openember_core::{GridRole, GridSpec, MAX_DIVISOR};
use serde::{Deserialize, Serialize};

/// One toggle of the grid list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridRow {
    /// The field the row names.
    pub role: GridRole,
    /// Cells per main cell: 1 is the main grid, 2 half, 4 a quarter.
    pub divisor: u32,
    /// True when the viewport draws this grid as a box.
    pub shown: bool,
}

impl GridRow {
    /// True when the row asks for an extra grid.
    pub fn extra(&self) -> bool {
        self.divisor > 1
    }

    /// The spec of the extra grid, when there is one.
    pub fn spec(&self) -> Option<GridSpec> {
        self.extra()
            .then_some(GridSpec::new(self.role, self.divisor))
    }

    /// The word after the name: `main`, `half`, `quarter`.
    pub fn scale_label(&self) -> &'static str {
        match self.divisor {
            0 | 1 => "main",
            2 => "half",
            4 => "quarter",
            _ => "custom",
        }
    }
}

/// The grids of one Simulation node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridSettings {
    /// Divisor of the density grid.
    pub density: u32,
    /// Divisor of the velocity grid.
    pub velocity: u32,
    /// Divisor of the temperature grid.
    pub temperature: u32,
    /// Divisor of the fuel grid.
    pub fuel: u32,
    /// Divisor of the first custom grid, 0 when it is off.
    pub custom_a: u32,
    /// Divisor of the second custom grid, 0 when it is off.
    pub custom_b: u32,
    /// Which rows the viewport draws as a box, in [`GridRole::ALL`] order.
    pub shown: [bool; 6],
}

impl Default for GridSettings {
    fn default() -> Self {
        // Every field starts on the main grid: one solver, as before 0.7.0.
        Self {
            density: 1,
            velocity: 1,
            temperature: 1,
            fuel: 1,
            custom_a: 0,
            custom_b: 0,
            shown: [true; 6],
        }
    }
}

impl GridSettings {
    /// The six rows, in the order the node details list shows them.
    pub fn rows(self) -> Vec<GridRow> {
        let divisor = |role: GridRole| match role {
            GridRole::Density => self.density,
            GridRole::Velocity => self.velocity,
            GridRole::Temperature => self.temperature,
            GridRole::Fuel => self.fuel,
            GridRole::CustomA => self.custom_a,
            GridRole::CustomB => self.custom_b,
        };
        GridRole::ALL
            .iter()
            .map(|role| GridRow {
                role: *role,
                divisor: divisor(*role).min(MAX_DIVISOR),
                shown: self.shown[role_index(*role)],
            })
            .collect()
    }

    /// The divisor of one role.
    pub fn divisor(self, role: GridRole) -> u32 {
        let value = match role {
            GridRole::Density => self.density,
            GridRole::Velocity => self.velocity,
            GridRole::Temperature => self.temperature,
            GridRole::Fuel => self.fuel,
            GridRole::CustomA => self.custom_a,
            GridRole::CustomB => self.custom_b,
        };
        value.min(MAX_DIVISOR)
    }

    /// Sets the divisor of one role. The two base roles always run, so they
    /// keep at least the main grid; a custom grid may be turned off with 0.
    pub fn set_divisor(&mut self, role: GridRole, divisor: u32) {
        let divisor = divisor.min(MAX_DIVISOR);
        let field = match role {
            GridRole::Density => &mut self.density,
            GridRole::Velocity => &mut self.velocity,
            GridRole::Temperature => &mut self.temperature,
            GridRole::Fuel => &mut self.fuel,
            GridRole::CustomA => &mut self.custom_a,
            GridRole::CustomB => &mut self.custom_b,
        };
        *field = divisor;
    }

    /// True when the viewport draws that grid as a box.
    pub fn shown(self, role: GridRole) -> bool {
        self.shown[role_index(role)]
    }

    /// Turns the box of one grid on or off.
    pub fn set_shown(&mut self, role: GridRole, shown: bool) {
        self.shown[role_index(role)] = shown;
    }

    /// The specs of the extra grids, finest first, which is the order the step
    /// runs them in.
    pub fn specs(self) -> Vec<GridSpec> {
        let mut specs: Vec<GridSpec> = self
            .rows()
            .into_iter()
            .filter_map(|row| row.spec())
            .collect();
        specs.sort_by_key(|spec| spec.divisor);
        specs
    }

    /// How many extra grids the node asks for.
    pub fn extra_count(self) -> usize {
        self.specs().len()
    }

    /// One line for the node summary.
    pub fn summary(self) -> String {
        let extras = self.extra_count();
        if extras == 0 {
            "one grid".to_string()
        } else {
            format!("{extras} extra grid(s)")
        }
    }
}

/// The index of a role in [`GridRole::ALL`].
pub fn role_index(role: GridRole) -> usize {
    GridRole::ALL
        .iter()
        .position(|entry| *entry == role)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_one_grid_for_every_field() {
        let settings = GridSettings::default();
        assert!(settings.specs().is_empty(), "no extra grid by default");
        assert_eq!(settings.extra_count(), 0);
        for row in settings.rows() {
            assert_eq!(row.scale_label(), "main", "{}", row.role.label());
            assert!(!row.extra());
        }
        assert_eq!(settings.summary(), "one grid");
    }

    #[test]
    fn a_half_grid_is_built_from_its_row() {
        let mut settings = GridSettings::default();
        settings.set_divisor(GridRole::Density, 2);
        settings.set_divisor(GridRole::Fuel, 4);
        let specs = settings.specs();
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].divisor, 2, "the finest extra grid comes first");
        assert_eq!(specs[1].divisor, 4);
        let rows = settings.rows();
        let density = rows
            .iter()
            .find(|row| row.role == GridRole::Density)
            .expect("density row");
        assert_eq!(density.scale_label(), "half");
        assert!(density.extra());
        assert_eq!(settings.summary(), "2 extra grid(s)");
    }

    #[test]
    fn a_custom_grid_can_be_turned_off() {
        let mut settings = GridSettings::default();
        settings.set_divisor(GridRole::CustomA, 2);
        assert_eq!(settings.divisor(GridRole::CustomA), 2);
        settings.set_divisor(GridRole::CustomA, 0);
        assert_eq!(settings.divisor(GridRole::CustomA), 0);
        assert!(settings.specs().is_empty(), "0 means no extra grid");
        // The base roles keep the main grid as their floor.
        settings.set_divisor(GridRole::Density, 0);
        assert_eq!(settings.divisor(GridRole::Density), 0);
        assert!(settings.specs().is_empty());
    }

    #[test]
    fn a_divisor_over_the_limit_is_held_to_it() {
        let mut settings = GridSettings::default();
        settings.set_divisor(GridRole::Velocity, 9);
        assert_eq!(settings.divisor(GridRole::Velocity), MAX_DIVISOR);
    }

    #[test]
    fn a_box_toggle_is_kept_per_role() {
        let mut settings = GridSettings::default();
        settings.set_shown(GridRole::Fuel, false);
        assert!(!settings.shown(GridRole::Fuel));
        assert!(settings.shown(GridRole::Density));
        let fuel = settings
            .rows()
            .into_iter()
            .find(|row| row.role == GridRole::Fuel)
            .expect("fuel row");
        assert!(!fuel.shown);
    }
}
