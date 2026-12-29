// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

use crate::{SimError, SimParams, Volume};

/// Advances a volume by one step.
///
/// Implemented by the CPU solver and later by the GPU solver. The trait stays
/// object-safe so the app can hold either one behind a `Box<dyn Solver>`.
pub trait Solver {
    /// Advances `vol` in place. The volume must match the grid that the solver
    /// was built for.
    fn step(&mut self, vol: &mut Volume, p: &SimParams) -> Result<(), SimError>;

    /// Substeps the solver chose from the CFL limit on the last step.
    fn last_substeps(&self) -> u32 {
        1
    }

    /// Peak cell velocity the solver measured on the last step, in m/s.
    fn last_peak_velocity(&self) -> f32 {
        0.0
    }

    /// CFL number reached on the last step: peak speed times the substep
    /// length divided by the cell size. Edit control reports the set number.
    fn last_cfl(&self) -> f32 {
        0.0
    }

    /// Worker threads this solver runs its passes on. A GPU solver reports
    /// one submission queue; the CPU solver reports its worker count.
    fn threads(&self) -> u32 {
        1
    }
}
