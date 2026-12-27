//! The grid sizes the details list offers, and the memory each one needs.

use openember_ui::{GRID_BYTES_PER_CELL, Resolution, memory_text};

#[test]
fn the_big_sizes_are_in_the_list_and_keep_their_names() {
    assert!(Resolution::ALL.contains(&Resolution::Quad));
    assert!(Resolution::ALL.contains(&Resolution::Heavy));
    assert_eq!(Resolution::Quad.size(), 512);
    assert_eq!(Resolution::Heavy.size(), 768);
    assert_eq!(Resolution::Quad.label(), "Huge");
    assert_eq!(Resolution::Heavy.label(), "Colossal");
    // A size picked from a literal in a file finds the same preset.
    assert_eq!(Resolution::of_size(512), Some(Resolution::Quad));
    assert_eq!(Resolution::of_size(768), Some(Resolution::Heavy));
}

#[test]
fn every_size_is_listed_once_and_in_order() {
    let sizes: Vec<u32> = Resolution::ALL.iter().map(|item| item.size()).collect();
    let mut sorted = sizes.clone();
    sorted.sort_unstable();
    assert_eq!(sizes, sorted, "the list runs cheapest first");
    for window in sizes.windows(2) {
        assert!(window[0] < window[1], "two presets share a size");
    }
}

#[test]
fn the_memory_of_a_grid_follows_its_cells() {
    assert_eq!(
        Resolution::Final.memory_bytes(),
        (2_097_152f64 * GRID_BYTES_PER_CELL) as u64
    );
    assert_eq!(Resolution::Final.memory_text(), "176.0 MB");
    // 512³ is 134,217,728 cells, so eleven gigabytes at this cost.
    assert_eq!(
        Resolution::Quad.memory_bytes(),
        (134_217_728f64 * GRID_BYTES_PER_CELL) as u64
    );
    assert_eq!(Resolution::Quad.memory_text(), "11.0 GB");
    // 768³ is 452,984,832 cells, so about 37 GB.
    assert_eq!(
        Resolution::Heavy.memory_bytes(),
        (452_984_832f64 * GRID_BYTES_PER_CELL) as u64
    );
    assert_eq!(Resolution::Heavy.memory_text(), "37.1 GB");
}

#[test]
fn the_memory_follows_the_figure_the_solver_measured() {
    // A solver that measured 56 bytes a cell puts 512³ under 8 GB.
    let measured = 56.0;
    let bytes = Resolution::Quad.memory_bytes_at(measured);
    assert_eq!(bytes, (134_217_728f64 * measured) as u64);
    assert!(bytes < 8 * 1024 * 1024 * 1024, "512³ needs {bytes} bytes");
    // Zero means nothing was measured, so the list keeps the built-in figure.
    assert_eq!(
        Resolution::Quad.memory_bytes_at(0.0),
        Resolution::Quad.memory_bytes()
    );
}

#[test]
fn the_words_form_reads_a_size_either_way() {
    assert_eq!(memory_text(0), "0 B");
    assert_eq!(memory_text(4096), "4 KB");
    assert_eq!(memory_text(512 * 1024 * 1024), "512.0 MB");
    assert_eq!(memory_text(2 * 1024 * 1024 * 1024), "2.0 GB");
}

#[test]
fn a_grid_too_big_for_the_device_is_over_the_budget() {
    // A card that allows one 1 GB buffer cannot hold a 512³ grid.
    let budget = 1024 * 1024 * 1024;
    assert!(Resolution::Quad.memory_bytes() > budget);
    // 256³ is 67 MB a field and about 2.7 GB in all, so it sits over a 1 GB
    // card too once every field is counted.
    assert!(Resolution::Double.memory_bytes() > budget);
}
