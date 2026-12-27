//! The particle stream of Burst and Particle Emitter nodes, shared by the
//! Export: Particles node and the command-line `export particles` command.

use crate::params::{ExportParticlesParams, ParticleStreamType};
use crate::{Graph, NodeKind};

/// One exported particle row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleRow {
    /// Frame index of the row.
    pub frame: u32,
    /// Index of the particle in its emitter stream for this frame.
    pub index: u32,
    /// Frame the particle was born on, or zero unless spawn per frame is on.
    pub spawn_frame: u32,
    /// Position in metres from the box centre.
    pub at: [f32; 3],
    /// Velocity in metres per second.
    pub velocity: [f32; 3],
    /// Radius in metres.
    pub size: f32,
    /// Life in seconds.
    pub life: f32,
}

/// Every particle row of `graph` on one frame.
///
/// Particle Emitter puffs use the same flight as the viewport and the beauty
/// pass, so the freeze and unfreeze speed thresholds act on the stream too.
pub fn rows_for_frame(
    graph: &Graph,
    params: &ExportParticlesParams,
    frame: u32,
) -> Vec<ParticleRow> {
    let time = frame as f32 / 60.0;
    let mut out = Vec::new();
    let spawn_low = params.spawn_range[0].min(params.spawn_range[1]);
    let spawn_high = params.spawn_range[0].max(params.spawn_range[1]);
    for node in graph.nodes() {
        match &node.kind {
            NodeKind::Burst(burst) => {
                let spawn_frame = (burst.burst_time * 60.0).round().max(0.0) as u32;
                if spawn_frame < spawn_low || spawn_frame > spawn_high {
                    continue;
                }
                for (index, particle) in crate::burst_particles(burst, time).into_iter().enumerate()
                {
                    out.push(ParticleRow {
                        frame,
                        index: index as u32,
                        spawn_frame: if params.spawn_per_frame {
                            spawn_frame
                        } else {
                            0
                        },
                        at: particle.at,
                        velocity: particle.velocity,
                        size: particle.radius,
                        life: particle.life,
                    });
                }
            }
            NodeKind::ParticleEmitter(puffs) => {
                // The live stream: one row per puff alive on this frame, with
                // its age and its current radius from the over-life curve.
                for (index, puff) in crate::sample::sprite_puffs(puffs, time)
                    .into_iter()
                    .enumerate()
                {
                    out.push(ParticleRow {
                        frame,
                        index: index as u32,
                        spawn_frame: if params.spawn_per_frame { frame } else { 0 },
                        at: puff.at,
                        velocity: puffs.velocity.map(|v| v * puffs.velocity_rate),
                        size: puff.radius,
                        life: puff.life * puffs.life,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// JSON text for a list of rows.
pub fn json_for(rows: &[ParticleRow], stream: ParticleStreamType) -> String {
    let mut out = String::from("[");
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"frame\":{},\"index\":{},\"spawn_frame\":{},\"position\":[{:.6},{:.6},{:.6}],\"size\":{:.6},\"life\":{:.6}",
            row.frame, row.index, row.spawn_frame, row.at[0], row.at[1], row.at[2], row.size, row.life
        ));
        if stream == ParticleStreamType::Full {
            out.push_str(&format!(
                ",\"velocity\":[{:.6},{:.6},{:.6}]",
                row.velocity[0], row.velocity[1], row.velocity[2]
            ));
        }
        out.push('}');
    }
    out.push(']');
    out
}

/// CSV text for a list of rows.
pub fn csv_for(rows: &[ParticleRow], stream: ParticleStreamType) -> String {
    let mut out = String::from("frame,index,spawn_frame,x,y,z,size,life");
    if stream == ParticleStreamType::Full {
        out.push_str(",vx,vy,vz");
    }
    out.push('\n');
    for row in rows {
        out.push_str(&format!(
            "{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6}",
            row.frame,
            row.index,
            row.spawn_frame,
            row.at[0],
            row.at[1],
            row.at[2],
            row.size,
            row.life
        ));
        if stream == ParticleStreamType::Full {
            out.push_str(&format!(
                ",{:.6},{:.6},{:.6}",
                row.velocity[0], row.velocity[1], row.velocity[2]
            ));
        }
        out.push('\n');
    }
    out
}
