//! Real hostile OpenVDB fixtures for the source-memory budget.
//!
//! A normal small VDB is written with the shared encoder, then its saved
//! bounding-box metadata is changed to 512^3 while the tree stays small. That
//! is a valid, small OpenVDB file whose header claims 512^3 cells per grid.
//! Before the budget check this made the reader allocate the dense arrays
//! first. The test decodes both fixtures and measures the Rust heap peak while
//! doing so with a counting global allocator.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use openember_core::{Grid, Volume};
use openember_io::{
    SOURCE_MEMORY_BUDGET_BYTES, SOURCE_MEMORY_BUDGET_MIB, VdbCompression, VdbField, VdbFieldData,
    VdbTransform, decode_vdb, encode_vdb_compact, encode_vdb_with_fields_transform,
};

struct CountingAlloc;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn note_alloc(size: usize) {
    let now = CURRENT.fetch_add(size, Ordering::Relaxed) + size;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

fn note_dealloc(size: usize) {
    CURRENT.fetch_sub(size, Ordering::Relaxed);
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            note_alloc(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note_dealloc(layout.size());
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            note_alloc(layout.size());
        }
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            note_dealloc(layout.size());
            note_alloc(new_size);
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

fn reset_peak() -> usize {
    let base = CURRENT.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    base
}

fn peak_delta(base: usize) -> usize {
    PEAK.load(Ordering::Relaxed).saturating_sub(base)
}

fn read_u32(bytes: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(pos..pos + 4)?.try_into().ok()?,
    ))
}

/// Changes every `file_bbox_max` vec3i metadata value to `max`.
fn patch_bbox_max(bytes: &mut [u8], max: [i32; 3]) -> usize {
    let needle = b"file_bbox_max";
    let mut patched = 0;
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let mut p = i + needle.len();
            let type_len = read_u32(bytes, p).unwrap_or(0) as usize;
            p += 4;
            if type_len == 5
                && bytes.get(p..p + 5) == Some(b"vec3i".as_slice())
                && let Some(12) = read_u32(bytes, p + 5)
            {
                let data = p + 9;
                for (axis, value) in max.iter().enumerate() {
                    let at = data + axis * 4;
                    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
                }
                patched += 1;
                i = data + 12;
                continue;
            }
        }
        i += 1;
    }
    patched
}

fn small_volume(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                if x < nx / 2 && y < ny / 2 && z < nz / 2 {
                    let i = (x + nx * (y + ny * z)) as usize;
                    volume.density[i] = 0.25 + x as f32 * 0.05;
                    volume.temperature[i] = 1.0 + y as f32 * 0.1;
                    volume.velocity[i] = [0.1, -0.2, 0.3];
                }
            }
        }
    }
    volume
}

fn assert_refused(name: &str, bytes: &[u8], expected_bytes: u64, expected_grids: &[&str]) {
    let base = reset_peak();
    let current_before = CURRENT.load(Ordering::Relaxed);
    let error = decode_vdb(bytes).expect_err("hostile 512^3 fixture must be refused");
    let peak = peak_delta(base);
    let current_after = CURRENT.load(Ordering::Relaxed);
    let text = error.to_string();
    eprintln!(
        "{name}: file_bytes={} peak_rust_heap_delta={} current_delta={} error=\"{text}\"",
        bytes.len(),
        peak,
        current_after.saturating_sub(current_before)
    );
    assert!(
        text.starts_with("VDB source budget exceeded:"),
        "unexpected error: {text}"
    );
    for grid in expected_grids {
        assert!(
            text.contains(grid),
            "grid {grid} missing from message: {text}"
        );
    }
    assert!(
        text.contains("512x512x512"),
        "header dimensions missing from message: {text}"
    );
    assert!(
        text.contains("134217728"),
        "voxel count missing from message: {text}"
    );
    assert!(
        text.contains(&expected_bytes.to_string()),
        "source byte figure {expected_bytes} missing from message: {text}"
    );
    assert!(
        text.contains(&SOURCE_MEMORY_BUDGET_BYTES.to_string())
            && text.contains(&format!("{} MiB", SOURCE_MEMORY_BUDGET_MIB)),
        "limit missing from message: {text}"
    );
    assert!(
        peak < 1024 * 1024,
        "{name}: refusal allocated {peak} bytes, expected under 1 MiB"
    );
}

#[test]
fn hostile_512_fixtures_are_refused_before_dense_allocation_with_peak_memory() {
    // Baseline: the unpatched compact file decodes normally.
    let grid = Grid {
        size: [8, 8, 8],
        cell_size: 0.1,
    };
    let volume = small_volume(grid);
    let base_bytes = encode_vdb_compact(&grid, &volume.density, &volume.temperature, 0.0)
        .expect("compact encode");
    let decoded = decode_vdb(&base_bytes).expect("8^3 compact file");
    assert_eq!(decoded.grid.size, [8, 8, 8]);

    // Fixture 1: compact two-grid file (no grid offsets) with 512^3 metadata.
    let mut compact_hostile = base_bytes.clone();
    let patched = patch_bbox_max(&mut compact_hostile, [511, 511, 511]);
    assert_eq!(
        patched, 2,
        "compact file has density and temperature metadata"
    );
    // 512^3 * (density 4 + temperature 4) = 1,073,741,824 bytes of dense source.
    assert_refused(
        "compact-2grid-512",
        &compact_hostile,
        536_870_912,
        &["density", "header declares 2 grid(s)"],
    );

    // Fixture 2: seekable four-grid Blosc file with 512^3 metadata. This is a
    // real OpenVDB-rs archive with grid offsets, fuel and velocity grids.
    let fields = [
        VdbField::Density,
        VdbField::Temperature,
        VdbField::Fuel,
        VdbField::Velocity,
    ];
    let data = VdbFieldData {
        fields: &fields,
        density: &volume.density,
        temperature: &volume.temperature,
        fuel: &volume.temperature,
        age: &[],
        velocity: &volume.velocity,
    };
    let mut archive = encode_vdb_with_fields_transform(
        &grid,
        &data,
        0.0,
        VdbCompression::Blosc,
        VdbTransform::default(),
    )
    .expect("four-grid blosc encode");
    let patched = patch_bbox_max(&mut archive, [511, 511, 511]);
    assert_eq!(patched, 4, "four grids carry file_bbox_max metadata");
    // 512^3 * (density 4 + temperature 4 + fuel 4 + velocity 12)
    // = 3,221,225,472 bytes of dense source.
    assert_refused(
        "archive-4grid-blosc-512",
        &archive,
        3_221_225_472,
        &[
            "header declares 4 grid(s)",
            "density",
            "temperature",
            "fuel",
            "velocity",
            "blosc",
        ],
    );
}
