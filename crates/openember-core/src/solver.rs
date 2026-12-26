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

    /// Worker threads this solver runs its passes on. A GPU solver reports
    /// one submission queue; the CPU solver reports its worker count.
    fn threads(&self) -> u32 {
        1
    }
}
