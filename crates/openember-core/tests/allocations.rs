//! A steady-state CPU solver step makes no heap allocations.
//!
//! The solver preallocates every grid buffer and the worker pool reuses one
//! stack task per pass, so after the noise field and the pool are built a
//! frame only reads and writes buffers it already owns.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

struct CountingAllocator;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static TEST_LOCK: Mutex<()> = Mutex::new(());

#[allow(unsafe_code)]
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn seeded_volume(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let [nx, ny, nz] = grid.size;
    let side = |n: u32| n as usize;
    for z in 0..side(nz) {
        for y in 0..side(ny) {
            for x in 0..side(nx) {
                if (20..28).contains(&x) && (8..18).contains(&y) && (20..28).contains(&z) {
                    let i = x + side(nx) * (y + side(ny) * z);
                    volume.density[i] = 1.0;
                    volume.temperature[i] = 2.0;
                    volume.velocity[i] = [0.1, 0.2, -0.1];
                }
            }
        }
    }
    volume
}

#[test]
fn a_steady_state_cpu_frame_makes_no_allocations() {
    let _guard = TEST_LOCK.lock().expect("one allocation test at a time");
    let grid = Grid {
        size: [64; 3],
        cell_size: 2.16 / 64.0,
    };
    let mut solver = CpuSolver::with_threads(grid, 4).expect("solver builds");
    let mut volume = seeded_volume(grid);
    // Turbulence builds its noise field once, on the first step.
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    for _ in 0..3 {
        solver.step(&mut volume, &params).expect("warm-up step");
    }
    let before = ALLOCATIONS.load(Ordering::SeqCst);
    for _ in 0..10 {
        solver.step(&mut volume, &params).expect("steady step");
    }
    let during = ALLOCATIONS.load(Ordering::SeqCst) - before;
    assert_eq!(
        during, 0,
        "a steady-state CPU frame allocated {during} times; it must allocate none"
    );
}

#[test]
fn a_steady_state_warm_start_frame_makes_no_allocations() {
    let _guard = TEST_LOCK.lock().expect("one allocation test at a time");
    let grid = Grid {
        size: [64; 3],
        cell_size: 2.16 / 64.0,
    };
    let mut solver = CpuSolver::with_threads(grid, 4).expect("solver builds");
    solver.set_pressure_warm_start(true);
    solver.set_pressure_convergence(1.0e-3, 8);
    let mut volume = seeded_volume(grid);
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    for _ in 0..3 {
        solver.step(&mut volume, &params).expect("warm-up step");
    }
    let before = ALLOCATIONS.load(Ordering::SeqCst);
    for _ in 0..5 {
        solver.step(&mut volume, &params).expect("steady step");
    }
    let during = ALLOCATIONS.load(Ordering::SeqCst) - before;
    assert_eq!(during, 0, "warm-start frame allocated {during} times");
    assert!(solver.pressure_cycles() >= 1);
}
