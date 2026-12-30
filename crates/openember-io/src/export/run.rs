//! The run loop: one frame in, one file out, then the manifest.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::flipbook;
use super::frames::{ExportFailure, FrameSource, Outcome, Progress};
use super::manifest::{self, Manifest, ManifestAov, ManifestFile};
use super::naming;
use super::settings::{ExportSettings, Format};
use super::writer;
use super::{gif, mp4};

/// Runs one export. `cancel` is checked before every frame.
pub fn export(
    settings: &ExportSettings,
    source: &mut dyn FrameSource,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Result<Outcome, ExportFailure> {
    settings.validate()?;
    let folder = settings.run_folder();
    std::fs::create_dir_all(&folder).map_err(|source| ExportFailure::Write {
        path: folder.clone(),
        source,
    })?;
    let numbers = settings.frame_numbers();
    let total = numbers.len() as u32;
    let extension = writer::extension(settings.format);
    let started = Instant::now();
    let mut files: Vec<PathBuf> = Vec::new();
    // Resume from a matching earlier run: every frame whose file still exists
    // with the manifest's size and checksum is skipped, from the first frame on.
    // Runs with AOVs or joined frames always render fresh so no sidecar is lost.
    let mut skipped: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut resumed: u32 = 0;
    // Only plain PNG and single-part EXR sequences resume; joined movie
    // formats, layered EXR, VDB (extra-grid sidecars) and AOV runs render fresh.
    let resumable = matches!(settings.format, Format::Png | Format::Exr)
        && settings.resolved_aovs().is_empty()
        && settings.extra_grids.is_empty();
    let identity = source.source_identity();
    if resumable {
        let previous = manifest::read(&folder.join("manifest.json")).ok();
        if let Some(old) = previous
            && old.source_identity == identity
            && old.name == settings.name
            && old.start == settings.start
            && old.end == settings.end
            && old.step == settings.step
            && old.width == settings.width
            && old.height == settings.height
            && old.format == settings.format.name()
            && old.pattern == settings.pattern
            && old.bit_depth == manifest_bit_depth(settings)
            && old.pass == settings.pass
            && old.quality == settings.quality
            && old.fit_subject == settings.fit_subject
            && old.fps == settings.fps
        {
            for file in old.files {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let Some(frame) = file.frame else { continue };
                if !numbers.contains(&frame) {
                    continue;
                }
                let expected =
                    naming::file_name(&settings.pattern, &settings.name, frame, extension);
                if file.path != expected {
                    continue;
                }
                let path = folder.join(&file.path);
                if let Ok(bytes) = std::fs::read(&path)
                    && bytes.len() as u64 == file.bytes
                    && manifest::checksum(&bytes) == file.checksum
                {
                    skipped.insert(frame);
                    files.push(path);
                    resumed += 1;
                }
            }
        }
    }
    if resumed > 0 {
        progress(Progress {
            total,
            done: resumed,
            current: numbers.first().copied().unwrap_or(settings.start),
            elapsed: started.elapsed(),
            remaining: remaining(started.elapsed(), resumed, total),
        });
    }
    let mut tiles: Vec<Vec<u8>> = Vec::new();
    let mut aov_paths: Vec<(String, Vec<String>)> = settings
        .resolved_aovs()
        .into_iter()
        .map(|aov| (aov.name().to_string(), Vec::new()))
        .collect();
    let mut cancelled = false;
    let mut mp4_skipped = false;
    let animation = settings.format == Format::Animation;

    let mut done = resumed;
    for frame_number in &numbers {
        if skipped.contains(frame_number) {
            continue;
        }
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let frame = source.frame(*frame_number)?;
        if settings.format.joins_frames() || animation {
            tiles.push(frame.rgba8.clone());
        }
        if !settings.format.joins_frames() {
            let name =
                naming::file_name(&settings.pattern, &settings.name, *frame_number, extension);
            let path = folder.join(name);
            files.extend(writer::write_frame(settings, &frame, &path)?);
        }
        // AOVs are their own PNG sequences beside the beauty pass, for every
        // format so a joined run still gets per-frame AOV images.
        if !aov_paths.is_empty() {
            for (aov, path) in writer::write_aovs(settings, &frame, &folder, *frame_number)? {
                let relative = path
                    .strip_prefix(&folder)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned();
                if let Some((_, paths)) = aov_paths.iter_mut().find(|(name, _)| name == aov.name())
                {
                    paths.push(relative);
                }
                files.push(path);
            }
        }
        done += 1;
        let elapsed = started.elapsed();
        progress(Progress {
            total,
            done,
            current: *frame_number,
            elapsed,
            remaining: remaining(elapsed, done, total),
        });
    }

    if settings.format.joins_frames() && !cancelled {
        match settings.format {
            Format::Flipbook => {
                let (atlas, sidecar) = flipbook::write(settings, &numbers, &tiles, &folder)?;
                files.push(atlas);
                files.push(sidecar);
            }
            Format::Gif => {
                let (path, sidecar) = gif::write(settings, &numbers, &tiles, &folder)?;
                files.push(path);
                files.push(sidecar);
            }
            Format::Mp4 => {
                let path = mp4::write(settings, &tiles, &folder)?;
                files.push(path);
            }
            _ => {}
        }
    }
    if animation && !cancelled && mp4::available() {
        let mut movie = settings.clone();
        movie.format = Format::Mp4;
        movie.pattern = "{name}.{ext}".to_string();
        let path = mp4::write(&movie, &tiles, &folder)?;
        files.push(path);
    }
    if animation && !mp4::available() {
        mp4_skipped = true;
    }

    let mut written: Vec<ManifestFile> = Vec::new();
    for path in &files {
        written.push(manifest::describe(path, &numbers, settings)?);
    }
    let manifest_path = folder.join("manifest.json");
    let mut manifest = Manifest::new(settings, &written, cancelled, mp4_skipped);
    manifest.resumed = resumed;
    manifest.source_identity = identity;
    manifest.aovs = aov_paths
        .into_iter()
        .map(|(name, paths)| ManifestAov {
            name,
            frames: paths.len() as u32,
            paths,
        })
        .collect();
    manifest::write(&manifest_path, &manifest)?;

    let elapsed = started.elapsed();
    let mut bytes = 0u64;
    for path in std::iter::once(&manifest_path).chain(files.iter()) {
        if let Ok(meta) = std::fs::metadata(path) {
            bytes += meta.len();
        }
    }
    Ok(Outcome {
        folder,
        files,
        manifest: manifest_path,
        cancelled,
        elapsed,
        bytes,
        mp4_skipped,
        resumed,
    })
}

/// EXR bits a channel recorded in the manifest, or 0 for other formats.
/// Layered EXR always writes 32-bit float channels, so it records 32.
fn manifest_bit_depth(settings: &ExportSettings) -> u32 {
    match settings.format {
        Format::Exr => settings.bit_depth,
        Format::ExrLayers => 32,
        _ => 0,
    }
}

/// Time left, from the mean cost of the frames written so far.
fn remaining(elapsed: Duration, done: u32, total: u32) -> Option<Duration> {
    if done >= total {
        return Some(Duration::ZERO);
    }
    if done == 0 || elapsed.is_zero() {
        return None;
    }
    Some(elapsed.mul_f32((total - done) as f32 / done as f32))
}
