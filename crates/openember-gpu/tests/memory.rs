//! What one cell costs, measured from the buffers the solver holds.
//!
//! The size list in the app shows this figure, so the test prints it for the
//! sizes the list offers. A change that adds a field or drops one moves the
//! number.

use openember_core::Grid;
use openember_gpu::{GpuSolver, headless};

fn measured(size: u32) -> Option<f64> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    let gpu = headless().ok()?;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let solver = GpuSolver::new(gpu.device, gpu.queue, grid).expect("solver");
    Some(solver.bytes_per_cell())
}

#[test]
fn a_cell_costs_what_the_fields_add_up_to() {
    let Some(bytes) = measured(128) else {
        println!("SKIP: no GPU");
        return;
    };
    println!("128³: {bytes:.1} bytes a cell");
    // The four sizes the details list offers, in the same words it uses.
    for (name, size) in [
        ("Final", 128u64),
        ("Double", 256),
        ("Huge", 512),
        ("Colossal", 768),
    ] {
        let cells = size * size * size;
        let total = cells as f64 * bytes;
        println!(
            "{name} {size}³: {total:.0} bytes ({:.2} GB)",
            total / 1024.0 / 1024.0 / 1024.0
        );
    }
    // The host Volume the app hands the solver adds 20 bytes a cell
    // (density 4, temperature 4, velocity 12). Report the two together so a
    // 16 GB machine can judge a 512³ run.
    let huge_cells = 512u64 * 512 * 512;
    let huge = huge_cells as f64 * bytes;
    let host = huge_cells as f64 * 20.0;
    println!(
        "512³ solver + host volume: {:.0} bytes ({:.2} GB + {:.2} GB = {:.2} GB)",
        huge + host,
        huge / 1024.0 / 1024.0 / 1024.0,
        host / 1024.0 / 1024.0 / 1024.0,
        (huge + host) / 1024.0 / 1024.0 / 1024.0
    );
    assert!(bytes > 0.0, "the solver holds no memory at all");
    assert!(
        bytes < 100.0,
        "the solver costs {bytes:.1} bytes a cell; the v0.48 target is below 100"
    );
}
