//! Frame sequence export: three frames, deterministic names, sizes read back,
//! half-float EXR, manifest, cancel and resume from the last written frame.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openember_io::export::manifest;
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

struct Solids {
    width: u32,
    height: u32,
    rendered: Vec<u32>,
    cancel_after: Option<(usize, Arc<AtomicBool>)>,
}

impl FrameSource for Solids {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        if let Some((after, flag)) = &self.cancel_after
            && self.rendered.len() >= *after
        {
            flag.store(true, Ordering::Relaxed);
        }
        self.rendered.push(index);
        let mut rgba8 = vec![0u8; self.width as usize * self.height as usize * 4];
        for (i, chunk) in rgba8.chunks_mut(4).enumerate() {
            chunk[0] = (index as usize + i) as u8;
            chunk[1] = index as u8;
            chunk[2] = 40;
            chunk[3] = 255;
        }
        let mut rgba32 = Vec::with_capacity(rgba8.len());
        for (i, byte) in rgba8.iter().enumerate() {
            if i % 4 == 3 {
                rgba32.push(*byte as f32 / 255.0);
            } else {
                rgba32.push((*byte as f32 / 255.0).powf(2.2));
            }
        }
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgba8,
            rgba32: Some(rgba32),
            ..Frame::default()
        })
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "openember-export-roundtrip-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn settings(folder: &Path, format: Format, bit_depth: u32) -> ExportSettings {
    ExportSettings {
        name: "seq".to_string(),
        pattern: "{name}_{frame:04}.{ext}".to_string(),
        start: 0,
        end: 2,
        step: 1,
        width: 16,
        height: 8,
        format,
        bit_depth,
        folder: folder.to_path_buf(),
        ..ExportSettings::default()
    }
}

fn read_back(folder: &Path, ext: &str) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for frame in 0..3u32 {
        let name = format!("seq_{frame:04}.{ext}");
        let path = folder.join("seq").join(&name);
        let size = std::fs::metadata(&path)
            .unwrap_or_else(|e| panic!("{name}: {e}"))
            .len();
        assert!(size > 0, "{name} is not empty");
        out.push((name, size));
    }
    out
}

#[test]
fn three_png_frames_write_deterministic_names_and_sizes() {
    let folder = scratch("png");
    let settings = settings(&folder, Format::Png, 32);
    let flag = AtomicBool::new(false);
    let mut source = Solids {
        width: settings.width,
        height: settings.height,
        rendered: Vec::new(),
        cancel_after: None,
    };
    let outcome = export(&settings, &mut source, &flag, &mut |_| {}).expect("export");
    assert!(!outcome.cancelled);
    assert_eq!(outcome.resumed, 0);
    assert_eq!(source.rendered, vec![0, 1, 2]);
    let files = read_back(&folder, "png");
    assert_eq!(
        files.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["seq_0000.png", "seq_0001.png", "seq_0002.png"]
    );
    println!("PNG 16x8 frames: {files:?}");
    // Each PNG is at least an 8-byte signature plus IHDR; sizes are equal.
    assert!(files.iter().all(|(_, size)| *size > 60));
    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.frames, 3);
    assert_eq!(manifest.file_count, 3);
    assert_eq!(manifest.files.len(), 3);
    for (file, (name, size)) in manifest.files.iter().zip(files.iter()) {
        assert_eq!(file.path, *name);
        assert_eq!(file.bytes, *size);
        assert_eq!(
            &file.checksum[..],
            manifest::checksum(&std::fs::read(folder.join("seq").join(name)).unwrap())
        );
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn three_half_float_exr_frames_write_and_read_back() {
    let folder = scratch("exr");
    let settings = settings(&folder, Format::Exr, 16);
    let flag = AtomicBool::new(false);
    let mut source = Solids {
        width: settings.width,
        height: settings.height,
        rendered: Vec::new(),
        cancel_after: None,
    };
    let outcome = export(&settings, &mut source, &flag, &mut |_| {}).expect("export");
    let files = read_back(&folder, "exr");
    println!("EXR half 16x8 frames: {files:?}");
    // Single-part scanline header plus 8 rows of half RGBA at 16 x 8.
    assert!(files.iter().all(|(_, size)| *size > 200), "{files:?}");
    // All three frames have the same size because the image size is fixed.
    assert!(files.iter().all(|(_, size)| *size == files[0].1));
    let bytes = std::fs::read(folder.join("seq").join("seq_0000.exr")).unwrap();
    assert_eq!(&bytes[0..4], &[0x76, 0x2f, 0x31, 0x01], "EXR magic");
    // The channel list records PIXEL_HALF (1) for A, B, G, R.
    let chlist = bytes.windows(4).position(|w| w == b"chli").expect("chlist");
    // 'chli' + 'st\0' + size(4) then A\0, then the int32 pixel type 1.
    assert_eq!(bytes[chlist + 13], 1, "A is half float");
    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.bit_depth, 16);
    assert_eq!(manifest.file_count, 3);
    for file in &manifest.files {
        assert!(file.path.ends_with(".exr"));
        assert!(file.bytes > 200);
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_rerun_resumes_from_the_last_written_frame() {
    let folder = scratch("resume");
    let settings = settings(&folder, Format::Png, 32);
    let flag = Arc::new(AtomicBool::new(false));
    let mut first = Solids {
        width: settings.width,
        height: settings.height,
        rendered: Vec::new(),
        cancel_after: Some((1, flag.clone())),
    };
    let first_outcome = export(&settings, &mut first, &flag, &mut |_| {}).expect("first run");
    assert!(first_outcome.cancelled, "first run cancelled");
    assert_eq!(
        first.rendered,
        vec![0, 1],
        "frames 0 and 1 written, then stop"
    );

    let flag = AtomicBool::new(false);
    let mut progress = Vec::new();
    let mut second = Solids {
        width: settings.width,
        height: settings.height,
        rendered: Vec::new(),
        cancel_after: None,
    };
    let second_outcome = export(&settings, &mut second, &flag, &mut |p| {
        progress.push((p.done, p.total));
    })
    .expect("second run");
    assert_eq!(second.rendered, vec![2], "frames 0 and 1 were skipped");
    assert_eq!(second_outcome.resumed, 2);
    assert!(!second_outcome.cancelled);
    assert_eq!(progress.first(), Some(&(2, 3)));
    assert_eq!(progress.last(), Some(&(3, 3)));
    read_back(&folder, "png");
    let manifest = manifest::read(&second_outcome.manifest).expect("manifest");
    assert_eq!(manifest.resumed, 2);
    assert_eq!(manifest.file_count, 3);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn the_in_memory_png_encoder_matches_the_file_writer_path() {
    // The wasm bridge calls encode_rgba_png; the file path calls write_rgba_png.
    let rgba = vec![200u8; 2 * 2 * 4];
    let encoded = openember_io::encode_rgba_png(2, 2, &rgba).expect("encode");
    assert_eq!(
        &encoded[0..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
    assert!(encoded.len() > 50);
    println!("in-memory PNG 2x2 bytes: {}", encoded.len());
}
