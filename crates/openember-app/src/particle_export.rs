//! Writes the particle stream of Burst and Particle Emitter nodes to JSON or
//! CSV files.

use std::path::{Path, PathBuf};

use openember_graph::{
    BurstParams, ExportParticlesParams, Graph, NodeKind, ParticleFileFormat, ParticleStreamType,
};

fn json_for(rows: &[openember_graph::ParticleRow], stream: ParticleStreamType) -> String {
    openember_graph::json_for(rows, stream)
}

fn csv_for(rows: &[openember_graph::ParticleRow], stream: ParticleStreamType) -> String {
    openember_graph::csv_for(rows, stream)
}

/// Writes the particle files of one Export: Particles node. A relative
/// filename lands under `assets/exports`.
pub fn export_node(graph: &Graph, params: &ExportParticlesParams) -> Result<Vec<PathBuf>, String> {
    if !params.active {
        return Err("the Export: Particles node is not active".to_string());
    }
    let base = PathBuf::from(&params.filename);
    let base = if base.is_absolute() {
        base
    } else {
        Path::new("assets/exports").join(base)
    };
    if let Some(parent) = base.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let ext = params.format.name();
    let frames = params.frames();
    let mut written = Vec::new();
    if params.one_file_per_frame {
        for frame in frames {
            let rows = openember_graph::rows_for_frame(graph, params, frame);
            let text = match params.format {
                ParticleFileFormat::Json => json_for(&rows, params.stream_type),
                ParticleFileFormat::Csv => csv_for(&rows, params.stream_type),
            };
            let path = PathBuf::from(format!("{}.{}.{}", base.display(), frame, ext));
            std::fs::write(&path, text).map_err(|error| error.to_string())?;
            written.push(path);
        }
    } else {
        let mut all = Vec::new();
        for frame in frames {
            all.extend(openember_graph::rows_for_frame(graph, params, frame));
        }
        let text = match params.format {
            ParticleFileFormat::Json => json_for(&all, params.stream_type),
            ParticleFileFormat::Csv => csv_for(&all, params.stream_type),
        };
        let path = PathBuf::from(format!("{}.{}", base.display(), ext));
        std::fs::write(&path, text).map_err(|error| error.to_string())?;
        written.push(path);
    }
    Ok(written)
}

/// Export a small run of a burst for tests.
#[allow(dead_code)]
pub fn export_burst(
    graph: &Graph,
    folder: &Path,
    burst: BurstParams,
) -> Result<Vec<PathBuf>, String> {
    let mut graph = graph.clone();
    let _ = graph.add_node(NodeKind::Burst(burst));
    let params = ExportParticlesParams {
        filename: folder.join("burst").to_string_lossy().to_string(),
        format: ParticleFileFormat::Json,
        frame_range: [0, 2],
        frame_step: 1,
        one_file_per_frame: false,
        spawn_per_frame: true,
        ..ExportParticlesParams::default()
    };
    export_node(&graph, &params)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{BurstParams, Graph, NodeKind};

    #[test]
    fn a_small_burst_export_writes_json_that_reads_back() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 12,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let folder = std::env::temp_dir().join(format!("openember-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let files = export_burst(
            &graph,
            &folder,
            BurstParams {
                count: 12,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            },
        );
        let files = files.expect("export runs");
        assert_eq!(files.len(), 1);
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid json");
        let rows = parsed.as_array().expect("array");
        assert!(!rows.is_empty(), "the export writes real particle rows");
        let first = &rows[0];
        assert!(first["position"].is_array());
        assert!(first["velocity"].is_array());
        assert!(first["size"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(first["frame"].is_u64());
        assert!(text.len() > 100);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_particle_emitter_stream_exports_and_follows_its_rate() {
        let mut graph = Graph::default();
        let emitter = graph
            .add_node(NodeKind::ParticleEmitter(
                openember_graph::params::ParticleParams {
                    rate: 40.0,
                    life: 1.0,
                    size: 0.12,
                    count: 40,
                    ..openember_graph::params::ParticleParams::default()
                },
            ))
            .expect("particle emitter");
        let folder =
            std::env::temp_dir().join(format!("openember-export-particles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let params = ExportParticlesParams {
            filename: folder.join("puffs").to_string_lossy().to_string(),
            format: ParticleFileFormat::Json,
            frame_range: [0, 1],
            frame_step: 1,
            one_file_per_frame: false,
            spawn_per_frame: true,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &params).expect("export");
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("json");
        let rows = parsed.as_array().expect("array");
        assert!(!rows.is_empty(), "the particle emitter writes rows");
        assert!(
            rows.iter()
                .any(|row| row["size"].as_f64().unwrap_or(0.0) > 0.0),
            "rows carry the puff size"
        );
        let first_count = rows.len();
        if let Some(node) = graph.node_mut(emitter)
            && let NodeKind::ParticleEmitter(params) = &mut node.kind
        {
            params.rate = 120.0;
        }
        let files = export_node(&graph, &params).expect("export again");
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("json");
        assert!(
            parsed.as_array().expect("array").len() > first_count,
            "the stream follows the emitter rate"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_csv_export_has_a_header_and_rows() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 4,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let folder =
            std::env::temp_dir().join(format!("openember-export-csv-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let params = ExportParticlesParams {
            filename: folder.join("burst.csv").to_string_lossy().to_string(),
            format: ParticleFileFormat::Csv,
            frame_range: [0, 0],
            one_file_per_frame: false,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &params).expect("export");
        let text = std::fs::read_to_string(&files[0]).expect("read");
        assert!(text.starts_with("frame,index,spawn_frame,x,y,z,size,life"));
        assert!(text.lines().count() > 1);
        let _ = std::fs::remove_dir_all(&folder);
    }
    #[test]
    fn the_export_particles_stream_honours_freeze_thresholds() {
        use openember_graph::params::{
            ParticleParams, ParticleSpawnShape, ParticleSpeedType, ShapeParams,
        };
        let folder = std::env::temp_dir().join(format!(
            "openember-export-thresholds-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let params = ExportParticlesParams {
            filename: folder.join("frozen").to_string_lossy().to_string(),
            format: ParticleFileFormat::Json,
            frame_range: [30, 30],
            one_file_per_frame: false,
            spawn_per_frame: false,
            stream_type: ParticleStreamType::Full,
            ..ExportParticlesParams::default()
        };
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::ParticleEmitter(ParticleParams {
                rate: 1.0,
                count: 1,
                life: 1.0,
                speed_type: ParticleSpeedType::Range,
                velocity: [0.0, 1.0, 0.0],
                velocity_rate: 1.0,
                drag: 0.0,
                gravity: 0.0,
                spread: 0.0,
                spawn_shape: ParticleSpawnShape::Point,
                shape: ShapeParams::sphere(0.01, [0.0, 0.0, 0.0]),
                freeze_threshold: 2.0,
                ..ParticleParams::default()
            }))
            .expect("emitter");
        let files = export_node(&graph, &params).expect("export");
        let rows: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&files[0]).expect("read")).expect("json");
        let y = rows.as_array().expect("rows")[0]["position"][1]
            .as_f64()
            .expect("y");
        assert!(y.abs() < 1.0e-5, "the frozen stream holds at spawn: {rows}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
