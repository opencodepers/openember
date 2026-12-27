//! A multi-layer EXR keeps every layer and its values.

use std::path::PathBuf;

use openember_io::export::exr::{self, Layer};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-layers-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_layer_comes_back_with_its_values() {
    let folder = scratch("round-trip");
    let path = folder.join("frame_0000.exr");
    let (width, height) = (4u32, 3u32);
    let names = ["beauty", "density", "temperature", "velocity", "pressure"];
    let mut layers = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let mut layer = Layer::new(name, width, height);
        for (slot, value) in layer.rgba.iter_mut().enumerate() {
            // Beauty carries light above one; the others stay small.
            *value = if index == 0 {
                slot as f32 * 3.0
            } else {
                index as f32 + slot as f32 * 0.5
            };
        }
        layers.push(layer);
    }
    exr::write_exr_layers(&path, width, height, &layers).expect("write");
    let (read_width, read_height, read) = exr::read_exr_layers(&path).expect("read");
    assert_eq!((read_width, read_height), (width, height));
    assert_eq!(read.len(), names.len());
    // The file keeps its channels in alphabetical order, so a layer comes back
    // by name, not by the order it was written in.
    for written in &layers {
        let back = read
            .iter()
            .find(|layer| layer.name == written.name)
            .unwrap_or_else(|| panic!("layer {} is missing", written.name));
        assert_eq!(written.rgba, back.rgba, "layer {}", written.name);
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_layer_with_the_wrong_size_is_refused() {
    let folder = scratch("bad");
    let path = folder.join("bad.exr");
    let layers = [Layer {
        name: "beauty".to_string(),
        rgba: vec![0.0; 8],
    }];
    assert!(exr::write_exr_layers(&path, 4, 4, &layers).is_err());
    assert!(!path.exists());
}

#[test]
fn the_render_aov_set_writes_ten_named_non_empty_layers() {
    use openember_io::export::Aov;
    let core: [(Aov, &str); 10] = [
        (Aov::Beauty, "beauty"),
        (Aov::Emission, "emission"),
        (Aov::Density, "density"),
        (Aov::Temperature, "temperature"),
        (Aov::Velocity, "velocity"),
        (Aov::MotionVector, "motion_vector"),
        (Aov::Depth, "depth"),
        (Aov::Normal, "normal"),
        (Aov::Shadow, "shadow"),
        (Aov::Scattering, "scattering"),
    ];
    assert_eq!(&Aov::ALL[..10], &core.map(|(aov, _)| aov));
    let folder = scratch("aov-set");
    let path = folder.join("aovs.exr");
    let (width, height) = (4u32, 4u32);
    let mut layers = Vec::new();
    for (aov, name) in core {
        assert_eq!(aov.layer_name(), name);
        let mut layer = Layer::new(aov.layer_name(), width, height);
        for (slot, value) in layer.rgba.iter_mut().enumerate() {
            *value = 0.25 + (slot % 7) as f32 * 0.05;
        }
        assert!(layer.rgba.iter().any(|value| *value > 0.0));
        layers.push(layer);
    }
    exr::write_exr_layers(&path, width, height, &layers).expect("write AOV layers");
    let (_, _, read) = exr::read_exr_layers(&path).expect("read AOV layers");
    for (_, name) in core {
        let layer = read
            .iter()
            .find(|layer| layer.name == name)
            .unwrap_or_else(|| panic!("AOV layer {name} is missing"));
        assert!(
            layer.rgba.iter().any(|value| *value > 0.0),
            "AOV layer {name} has no data"
        );
    }
    // The channel names are <layer>.R, <layer>.G, <layer>.B and <layer>.A.
    let bytes = std::fs::read(&path).expect("read EXR bytes");
    for (_, name) in core {
        for suffix in ["R", "G", "B", "A"] {
            let channel = format!("{name}.{suffix}");
            assert!(
                bytes
                    .windows(channel.len())
                    .any(|window| window == channel.as_bytes()),
                "channel {channel} is missing"
            );
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}
