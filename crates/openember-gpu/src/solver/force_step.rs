//! The step that applies forces: one dispatch per force per substep.
//!
//! Additive: [`GpuSolver::step_device`] is untouched, and an empty force list
//! gives the same numbers as it does.

use openember_core::{SimError, SimParams};

use super::force::ForceSpec;
use super::force_layout::{ForceUniforms, MAX_FORCES};
use super::{GpuSolver, WORKGROUP};

impl GpuSolver {
    /// Steps the solver, applying `forces` at every substep.
    ///
    /// An empty slice gives the same numbers as [`GpuSolver::step_device`].
    pub fn step_with_forces(
        &mut self,
        p: &SimParams,
        forces: &[ForceSpec],
    ) -> Result<(), SimError> {
        self.validate_params(p)?;
        self.reset_profile_times();
        let last_substeps = if p.adaptive_substeps {
            self.device_substeps(p)?
        } else {
            p.substeps.max(1)
        };
        self.last_substeps = last_substeps;
        self.last_cfl = p.reached_cfl(self.last_peak_velocity, last_substeps, self.grid.cell_size);
        self.prepare(p, last_substeps);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("device step with forces"),
            });
        if !self.sanitized {
            self.encode_sanitize(&mut encoder);
        }
        for _ in 0..last_substeps {
            self.encode_forces(&mut encoder, p, forces);
            self.encode_substep(&mut encoder, p);
        }
        self.encode_sanitize(&mut encoder);
        self.encode_fields(&mut encoder);
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))?;
        self.sanitized = true;
        Ok(())
    }

    /// Encodes one dispatch per force on the current parity.
    fn encode_forces(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        p: &SimParams,
        forces: &[ForceSpec],
    ) {
        let count = forces.len().min(MAX_FORCES);
        if count == 0 {
            return;
        }
        let substeps = self.last_substeps.max(1);
        let dt = p.dt / substeps as f32;
        for (slot, spec) in forces.iter().take(count).enumerate() {
            let uniforms = ForceUniforms::new(self.grid.size, spec, dt, self.grid.cell_size);
            self.queue.write_buffer(
                &self.force.parts.uniforms[slot],
                0,
                bytemuck::bytes_of(&uniforms),
            );
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("force pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.force.parts.pipeline);
        pass.set_bind_group(1, &self.force.parts.groups[0], &[]);
        for slot in 0..count {
            pass.set_bind_group(0, &self.force.parts.uniform_groups[slot], &[]);
            pass.dispatch_workgroups(
                self.grid.size[0].div_ceil(WORKGROUP.0),
                self.grid.size[1].div_ceil(WORKGROUP.1),
                self.grid.size[2].div_ceil(WORKGROUP.2),
            );
        }
    }
}
