//! Writes the particle stream of Burst and Particle Emitter nodes to JSON or
//! CSV files.

use std::path::{Path, PathBuf};

use openember_graph::{
    BurstParams, ExportParticlesParams, Graph, NodeKind, ParticleFileFormat, ParticleStreamType,
};
use openember_io::export::particle::{
    ParticleManifest, ParticleManifestFile, ParticleSettings, manifest_path, particle_file_name,
    to_json,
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
    let folder = base.parent().unwrap_or_else(|| Path::new("."));
    let name = base
        .file_name()
        .map(|part| part.to_string_lossy().into_owned())
        .unwrap_or_else(|| "particles".to_string());
    let source_identity = serde_json::to_vec(graph)
        .map(|bytes| openember_io::export::manifest::checksum(&bytes))
        .unwrap_or_default();
    let settings = ParticleSettings {
        name,
        format: ext.to_string(),
        stream: match params.stream_type {
            ParticleStreamType::Points => "points".to_string(),
            ParticleStreamType::Full => "full".to_string(),
        },
        start: params.frame_range[0],
        end: params.frame_range[1],
        step: params.frame_step.max(1),
        one_file_per_frame: params.one_file_per_frame,
        spawn_per_frame: params.spawn_per_frame,
        source_identity,
    };
    let mpath = manifest_path(&base);
    let previous = std::fs::read_to_string(&mpath)
        .ok()
        .and_then(|text| openember_io::export::particle::from_json(&text).ok());
    let reusable = previous
        .as_ref()
        .map(|manifest| manifest.reusable_files(&settings, folder))
        .unwrap_or_default();
    let mut written = Vec::new();
    let mut entries = Vec::new();
    let mut resumed = 0u32;
    if params.one_file_per_frame {
        for frame in frames {
            let file_name =
                particle_file_name(&settings.name, frame, ext, params.one_file_per_frame);
            let path = PathBuf::from(format!("{}.{}.{}", base.display(), frame, ext));
            if let Some(old) = reusable.get(&file_name) {
                written.push(path);
                entries.push(old.clone());
                resumed += 1;
                continue;
            }
            let rows = openember_graph::rows_for_frame(graph, params, frame);
            let text = match params.format {
                ParticleFileFormat::Json => json_for(&rows, params.stream_type),
                ParticleFileFormat::Csv => csv_for(&rows, params.stream_type),
            };
            std::fs::write(&path, &text).map_err(|error| error.to_string())?;
            entries.push(ParticleManifestFile {
                path: file_name,
                frame: Some(frame),
                bytes: text.len() as u64,
                checksum: openember_io::export::manifest::checksum(text.as_bytes()),
            });
            written.push(path);
        }
    } else {
        let file_name = particle_file_name(&settings.name, 0, ext, false);
        let path = PathBuf::from(format!("{}.{}", base.display(), ext));
        if let Some(old) = reusable.get(&file_name) {
            written.push(path);
            entries.push(old.clone());
            resumed = 1;
        } else {
            let mut all = Vec::new();
            for frame in frames {
                all.extend(openember_graph::rows_for_frame(graph, params, frame));
            }
            let text = match params.format {
                ParticleFileFormat::Json => json_for(&all, params.stream_type),
                ParticleFileFormat::Csv => csv_for(&all, params.stream_type),
            };
            std::fs::write(&path, &text).map_err(|error| error.to_string())?;
            entries.push(ParticleManifestFile {
                path: file_name,
                frame: None,
                bytes: text.len() as u64,
                checksum: openember_io::export::manifest::checksum(text.as_bytes()),
            });
            written.push(path);
        }
    }
    let manifest = ParticleManifest::new(&settings, entries, false, resumed);
    let json = to_json(&manifest).map_err(|error| error.to_string())?;
    std::fs::write(&mpath, json).map_err(|error| error.to_string())?;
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
    fn particle_manifest_and_resume_format_are_pinned() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 3,
                duration: 0.0,
                lifespan: 1.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let folder = std::env::temp_dir().join(format!(
            "openember-particle-manifest-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let base = folder.join("spark");
        let mut params = ExportParticlesParams {
            filename: base.to_string_lossy().to_string(),
            format: ParticleFileFormat::Json,
            frame_range: [2, 6],
            frame_step: 2,
            one_file_per_frame: true,
            spawn_per_frame: true,
            stream_type: ParticleStreamType::Full,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &params).expect("export range");
        let names: Vec<String> = files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["spark.2.json", "spark.4.json", "spark.6.json"]);
        let manifest_path = folder.join("spark.manifest.json");
        let manifest_text = std::fs::read_to_string(&manifest_path).expect("manifest");
        let value: serde_json::Value = serde_json::from_str(&manifest_text).expect("json");
        let keys: Vec<&str> = value
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        let mut sorted = vec![
            "format_version",
            "kind",
            "name",
            "format",
            "stream",
            "start",
            "end",
            "step",
            "one_file_per_frame",
            "spawn_per_frame",
            "source_identity",
            "frames",
            "file_count",
            "cancelled",
            "resumed",
            "files",
        ];
        sorted.sort_unstable();
        assert_eq!(keys, sorted, "every pinned manifest key is present");
        // The text keeps the struct field order both writers emit.
        let order = [
            "format_version",
            "kind",
            "name",
            "format",
            "stream",
            "start",
            "end",
            "step",
            "one_file_per_frame",
            "spawn_per_frame",
            "source_identity",
            "frames",
            "file_count",
            "cancelled",
            "resumed",
            "files",
        ];
        let mut previous = 0usize;
        for key in order {
            let needle = format!("\"{key}\"");
            let at = manifest_text[previous..]
                .find(&needle)
                .map(|offset| previous + offset)
                .unwrap_or_else(|| panic!("missing manifest key {key}"));
            assert!(at >= previous, "manifest key {key} is out of order");
            previous = at + needle.len();
        }
        assert_eq!(value["format_version"], 1);
        assert_eq!(value["kind"], "particles");
        assert_eq!(value["name"], "spark");
        assert_eq!(value["format"], "json");
        assert_eq!(value["stream"], "full");
        assert_eq!(value["start"], 2);
        assert_eq!(value["end"], 6);
        assert_eq!(value["step"], 2);
        assert_eq!(value["one_file_per_frame"], true);
        assert_eq!(value["spawn_per_frame"], true);
        assert_eq!(value["frames"], serde_json::json!([2, 4, 6]));
        assert_eq!(value["file_count"], 3);
        assert_eq!(value["cancelled"], false);
        assert_eq!(value["resumed"], 0);
        let identity = value["source_identity"].as_str().expect("identity");
        assert_eq!(identity.len(), 16);
        assert!(identity.chars().all(|c| c.is_ascii_hexdigit()));
        let entries = value["files"].as_array().expect("files");
        assert_eq!(entries.len(), 3);
        for (entry, frame) in entries.iter().zip([2u32, 4, 6]) {
            let file_name = format!("spark.{frame}.json");
            let bytes = std::fs::read(folder.join(&file_name)).expect("frame file");
            assert_eq!(entry["path"], file_name);
            assert_eq!(entry["frame"], frame);
            assert_eq!(entry["bytes"], bytes.len() as u64);
            assert_eq!(
                entry["checksum"],
                openember_io::export::manifest::checksum(&bytes)
            );
            let mut file_keys: Vec<&str> = entry
                .as_object()
                .expect("file object")
                .keys()
                .map(String::as_str)
                .collect();
            file_keys.sort_unstable();
            assert_eq!(file_keys, vec!["bytes", "checksum", "frame", "path"]);
        }
        // Resume: one good file is kept, one corrupt file and one missing file
        // are written again; the manifest records one resumed file.
        let good_bytes = std::fs::read(folder.join("spark.2.json")).expect("good");
        let missing = folder.join("spark.4.json");
        std::fs::remove_file(&missing).expect("remove frame 4");
        std::fs::write(folder.join("spark.6.json"), b"not json").expect("corrupt frame 6");
        let files = export_node(&graph, &params).expect("resume export");
        assert_eq!(files.len(), 3);
        assert_eq!(
            std::fs::read(folder.join("spark.2.json")).unwrap(),
            good_bytes
        );
        assert!(missing.exists(), "missing frame is written again");
        let resumed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
        assert_eq!(resumed["resumed"], 1);
        assert_eq!(resumed["file_count"], 3);
        for entry in resumed["files"].as_array().unwrap() {
            let path = folder.join(entry["path"].as_str().unwrap());
            let bytes = std::fs::read(path).expect("file");
            assert_eq!(entry["bytes"], bytes.len() as u64);
            assert_eq!(
                entry["checksum"],
                openember_io::export::manifest::checksum(&bytes)
            );
        }
        // Changed settings make the old manifest stale: nothing is resumed.
        params.frame_step = 1;
        let _ = export_node(&graph, &params).expect("changed range");
        let stale: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
        assert_eq!(stale["frames"], serde_json::json!([2, 3, 4, 5, 6]));
        assert_eq!(stale["resumed"], 0);
        // Combined single-file mode writes one file with frame null and resumes it.
        let combined = folder.join("combined");
        let single = ExportParticlesParams {
            filename: combined.to_string_lossy().to_string(),
            format: ParticleFileFormat::Csv,
            frame_range: [0, 2],
            frame_step: 1,
            one_file_per_frame: false,
            spawn_per_frame: false,
            stream_type: ParticleStreamType::Points,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &single).expect("single file");
        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].file_name().unwrap().to_string_lossy(),
            "combined.csv"
        );
        let single_manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(folder.join("combined.manifest.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(single_manifest["file_count"], 1);
        assert_eq!(single_manifest["files"][0]["path"], "combined.csv");
        assert_eq!(
            single_manifest["files"][0]["frame"],
            serde_json::Value::Null
        );
        assert_eq!(single_manifest["frames"], serde_json::json!([0, 1, 2]));
        let _ = export_node(&graph, &single).expect("single resume");
        let single_again: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(folder.join("combined.manifest.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(single_again["resumed"], 1);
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
