//! The v0.51.0 performance close-out suite behind `openember bench`.
//!
//! Every case either measures its own number or is recorded as skipped with a
//! reason. No default, estimate or placeholder is ever written as a value.

use std::path::{Path, PathBuf};
use std::time::Instant;

use openember_core::{BUILD_COMMIT, BenchCase, BenchReport, CpuSolver, SimParams, Solver, utc_now};
use openember_io::{VdbCompression, VdbField, VdbFieldData, read_vdb, write_vdb_with_fields};
use openember_render::{RenderSettings, VolumeRenderer};

use crate::CliError;
use crate::sim;

/// Options for one benchmark suite run.
#[derive(Clone, Debug, Default)]
pub struct BenchOptions {
    /// Folder for `bench-report.json` and `bench-report.md`.
    pub out_dir: PathBuf,
    /// Timed steps per run for the simulation cases.
    pub steps: u32,
    /// Timed runs per case.
    pub runs: u32,
    /// Case groups to run: `sim256`, `memory`, `viewport`, `sparse`, `vdb`.
    pub only: Option<Vec<String>>,
}

impl BenchOptions {
    /// Defaults: current folder, 2 steps, 3 runs, every case.
    pub fn new(out_dir: impl Into<PathBuf>) -> Self {
        Self {
            out_dir: out_dir.into(),
            steps: 2,
            runs: 3,
            only: None,
        }
    }
}

/// Runs the suite, writes both report files and returns the report.
pub fn run_bench(options: &BenchOptions) -> Result<BenchReport, CliError> {
    if options.runs == 0 || options.runs > 20 {
        return Err(CliError::usage("--runs must be from 1 to 20"));
    }
    if options.steps == 0 || options.steps > 100 {
        return Err(CliError::usage("--steps must be from 1 to 100"));
    }
    let steps = options.steps;
    let runs = options.runs;
    let only = match &options.only {
        None => None,
        Some(list) if list.iter().any(|item| item == "all") => None,
        Some(list) => {
            for item in list {
                if !matches!(
                    item.as_str(),
                    "sim256" | "memory" | "viewport" | "sparse" | "vdb"
                ) {
                    return Err(CliError::usage(format!(
                        "--only must list sim256, memory, viewport, sparse or vdb, got {item:?}"
                    )));
                }
            }
            Some(list.iter().map(String::as_str).collect::<Vec<_>>())
        }
    };
    let wants = |name: &str| only.as_ref().is_none_or(|list| list.contains(&name));

    let machine = machine_name();
    let (os, cpu) = system_facts();
    let threads = std::thread::available_parallelism()
        .map(|count| count.get() as u32)
        .unwrap_or(1);
    let (gpu, driver) = adapter_summary();
    let mut cases = Vec::new();

    if wants("sim256") {
        for thread_count in [1usize, 2, 4] {
            cases.push(sim_256_case(&machine, thread_count, steps, runs));
        }
    }
    if wants("memory") {
        cases.push(memory_512_case(&machine));
    }
    if wants("viewport") {
        cases.push(viewport_case(&machine, runs));
    }
    if wants("sparse") {
        cases.push(sparse_dense_case(&machine, steps, runs));
    }
    if wants("vdb") {
        cases.extend(vdb_sequence_cases(&machine, runs));
    }
    if cases.is_empty() {
        return Err(CliError::usage("--only selected no benchmark cases"));
    }

    let report = BenchReport::new(
        utc_now(),
        env!("CARGO_PKG_VERSION").to_owned(),
        BUILD_COMMIT.to_owned(),
        machine,
        os,
        std::env::consts::ARCH.to_owned(),
        cpu,
        threads,
        gpu,
        driver,
        cases,
    )
    .map_err(|error| CliError::new("bench", error))?;
    report
        .write_to_dir(&options.out_dir)
        .map_err(|error| CliError::new("io", error))?;
    Ok(report)
}

/// Runs the full suite in `out_dir` with the default options.
pub fn run_default(out_dir: &Path) -> Result<BenchReport, CliError> {
    run_bench(&BenchOptions::new(out_dir))
}

fn machine_name() -> String {
    for key in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(value) = std::env::var(key)
            && !value.trim().is_empty()
        {
            return value.trim().to_owned();
        }
    }
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn system_facts() -> (String, String) {
    let os = {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string("/etc/os-release")
                .ok()
                .and_then(|text| {
                    text.lines()
                        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
                        .map(|value| value.trim_matches('"').to_owned())
                })
                .unwrap_or_else(|| "Linux".to_owned())
        }
        #[cfg(target_os = "macos")]
        {
            let version = std::process::Command::new("sw_vers")
                .arg("-productVersion")
                .output()
                .ok()
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty());
            match version {
                Some(version) => format!("macOS {version}"),
                None => "macOS".to_owned(),
            }
        }
        #[cfg(windows)]
        {
            format!(
                "Windows {}",
                std::env::var("OS").unwrap_or_else(|_| "unknown".to_owned())
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            std::env::consts::OS.to_owned()
        }
    };
    let cpu = {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string("/proc/cpuinfo")
                .ok()
                .and_then(|text| {
                    text.lines()
                        .find_map(|line| line.strip_prefix("model name"))
                        .and_then(|line| line.split_once(':'))
                        .map(|(_, value)| value.trim().to_owned())
                })
                .filter(|value| !value.is_empty())
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("sysctl")
                .args(["-n", "machdep.cpu.brand_string"])
                .output()
                .ok()
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
        }
        #[cfg(windows)]
        {
            std::env::var("PROCESSOR_IDENTIFIER")
                .ok()
                .filter(|value| !value.trim().is_empty())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            None
        }
    }
    .unwrap_or_else(|| std::env::consts::ARCH.to_owned());
    (os, cpu)
}

/// Finds an adapter for the report header and returns its model and driver.
fn adapter_summary() -> (Option<String>, Option<String>) {
    match openember_gpu::headless() {
        Ok(gpu) => {
            let info = gpu.adapter_info;
            let driver = format!(
                "{} {} | {:?} | {:?}",
                info.driver, info.driver_info, info.backend, info.device_type
            );
            (Some(info.name), Some(driver))
        }
        Err(_) => (None, None),
    }
}

fn sim_params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    }
}

/// Available memory in bytes from the operating system, when it can be read.
fn available_memory_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("MemAvailable:") {
                let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
                return Some(kib.saturating_mul(1024));
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()?;
        let text = String::from_utf8(output.stdout).ok()?;
        // A rough available share: the system keeps a large cache, so a
        // third of installed memory is the conservative check for one case.
        text.trim().parse::<u64>().ok().map(|total| total / 3)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

/// Estimated bytes the 256³ CPU case needs for the solver and host volume.
fn sim_256_bytes() -> u64 {
    256u64.pow(3) * 120
}

/// Checks whether a case that needs `required` bytes may run. Returns the skip
/// reason when the system reports less memory than the case needs.
pub(crate) fn low_memory_reason(available: Option<u64>, required: u64) -> Option<String> {
    let available = available?;
    if available < required.saturating_add(256 * 1024 * 1024) {
        Some(format!(
            "not enough memory: needs {:.2} GiB, {:.2} GiB available",
            required as f64 / 1_073_741_824.0,
            available as f64 / 1_073_741_824.0
        ))
    } else {
        None
    }
}

fn sim_256_case(machine: &str, threads: usize, steps: u32, runs: u32) -> BenchCase {
    let id = format!("sim_256_threads_{threads}");
    let name = format!(
        "256³ simulation step, {threads} thread{}",
        if threads == 1 { "" } else { "s" }
    );
    let metric = "ms/step";
    if let Some(reason) = low_memory_reason(available_memory_bytes(), sim_256_bytes()) {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            reason,
            "256³ CPU solver step needs about 2 GiB",
        );
    }
    let grid = sim::grid(256);
    let mut solver = match CpuSolver::with_threads(grid, threads) {
        Ok(solver) => solver,
        Err(error) => {
            return BenchCase::skipped(
                id,
                name,
                metric,
                "ms",
                machine,
                format!("the solver could not start: {error}"),
                "256³ CPU solver step",
            );
        }
    };
    let params = sim_params();
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    if let Err(error) = solver.step(&mut volume, &params) {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            format!("the warm-up step failed: {error}"),
            "256³ CPU solver step",
        );
    }
    let mut samples = Vec::with_capacity(runs as usize);
    for _ in 0..runs {
        let start = Instant::now();
        for _ in 0..steps {
            if let Err(error) = solver.step(&mut volume, &params) {
                return BenchCase::skipped(
                    id,
                    name,
                    metric,
                    "ms",
                    machine,
                    format!("the timed step failed: {error}"),
                    "256³ CPU solver step",
                );
            }
        }
        let ms = start.elapsed().as_secs_f64() * 1.0e3 / f64::from(steps);
        samples.push(ms);
    }
    BenchCase::measured(
        id,
        name,
        metric,
        "ms",
        machine,
        samples,
        format!(
            "256³ CPU solver, {threads} worker thread{}, {steps} steps per run, {runs} runs, fixed 1 substep, seeded fireball",
            if threads == 1 { "" } else { "s" }
        ),
    )
}

fn memory_512_case(machine: &str) -> BenchCase {
    let grid = sim::grid(512);
    let cells = grid.cell_count() as u64;
    // density (4 B) + temperature (4 B) + velocity (12 B) per cell.
    let required = cells * 20;
    if let Some(reason) = low_memory_reason(available_memory_bytes(), required) {
        return BenchCase::skipped(
            "memory_512",
            "512³ volume memory footprint",
            "MiB allocated",
            "MiB",
            machine,
            reason,
            "512³ host volume fields: density, temperature and velocity",
        );
    }
    let mut volume = sim::empty(grid);
    if let Some(first) = volume.density.first_mut() {
        *first = 0.0;
    }
    if let Some(last) = volume.density.last_mut() {
        *last = 0.0;
    }
    if let Some(first) = volume.velocity.first_mut() {
        *first = [0.0; 3];
    }
    if let Some(last) = volume.velocity.last_mut() {
        *last = [0.0; 3];
    }
    let bytes = (volume.density.capacity() * std::mem::size_of::<f32>()
        + volume.temperature.capacity() * std::mem::size_of::<f32>()
        + volume.velocity.capacity() * std::mem::size_of::<[f32; 3]>()) as f64;
    let mib = bytes / 1_048_576.0;
    BenchCase::measured_single(
        "memory_512",
        "512³ volume memory footprint",
        "MiB allocated",
        "MiB",
        machine,
        mib,
        format!(
            "512³ host volume fields allocated and touched: density 4 B, temperature 4 B, velocity 12 B per cell; {} cells; {} bytes; {:.2} B/cell",
            cells,
            bytes as u64,
            bytes / cells as f64
        ),
    )
}

fn viewport_case(machine: &str, runs: u32) -> BenchCase {
    let id = "viewport_frame";
    let name = "Viewport frame time, GPU timestamps";
    let metric = "ms/frame";
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            return BenchCase::skipped(
                id,
                name,
                metric,
                "ms",
                machine,
                format!("no GPU adapter: {error}"),
                "GPU timestamp timing needs a hardware adapter",
            );
        }
    };
    let info = &gpu.adapter_info;
    if info.device_type == wgpu::DeviceType::Cpu {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            format!(
                "no real GPU adapter: {} | {:?} | {:?}",
                info.name, info.backend, info.device_type
            ),
            "a software adapter is not a hardware GPU, so no viewport frame time is reported",
        );
    }
    let timestamp_features =
        wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    if !gpu.device.features().contains(timestamp_features) {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            format!(
                "adapter {} has no timestamp query inside encoders support",
                info.name
            ),
            "GPU timestamps inside command encoders are required for this case",
        );
    }
    match measure_viewport(&gpu, runs) {
        Ok(samples) => BenchCase::measured(
            id,
            name,
            metric,
            "ms",
            machine,
            samples,
            format!(
                "1440x900 viewport frame, 64³ seeded volume, same renderer path as the app, {} runs; GPU timestamp pair around the frame",
                runs
            ),
        ),
        Err(reason) => BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            reason,
            "the GPU timestamp render did not complete",
        ),
    }
}

fn measure_viewport(gpu: &openember_gpu::HeadlessGpu, runs: u32) -> Result<Vec<f64>, String> {
    let device = &gpu.device;
    let queue = &gpu.queue;
    let width = 1440u32;
    let height = 900u32;
    let mut renderer = VolumeRenderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb)
        .map_err(|error| format!("viewport renderer failed: {error}"))?;
    let grid = sim::grid(64);
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    renderer
        .set_volume(device, queue, grid, &volume)
        .map_err(|error| format!("viewport volume upload failed: {error}"))?;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench viewport target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let settings = RenderSettings::default();
    let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("bench viewport timestamps"),
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });
    let resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bench timestamp resolve"),
        size: 16,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bench timestamp readback"),
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // One warm-up frame builds pipelines and history before any timestamp.
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("bench viewport warm-up"),
    });
    let _ = renderer.render(
        device,
        queue,
        &mut encoder,
        &view,
        None,
        [width, height],
        width as f32 / height as f32,
        0,
        &settings,
        true,
        false,
    );
    queue.submit(Some(encoder.finish()));
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    let period = f64::from(queue.get_timestamp_period());
    let mut samples = Vec::with_capacity(runs as usize);
    for sample in 0..runs {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("bench viewport sample"),
        });
        encoder.write_timestamp(&query_set, 0);
        let _ = renderer.render(
            device,
            queue,
            &mut encoder,
            &view,
            None,
            [width, height],
            width as f32 / height as f32,
            sample,
            &settings,
            false,
            false,
        );
        encoder.write_timestamp(&query_set, 1);
        encoder.resolve_query_set(&query_set, 0..2, &resolve, 0);
        encoder.copy_buffer_to_buffer(&resolve, 0, &readback, 0, 16);
        let index = queue.submit(Some(encoder.finish()));
        let slice = readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| format!("GPU poll failed: {error}"))?;
        receiver
            .recv()
            .map_err(|error| format!("readback channel failed: {error}"))?
            .map_err(|error| format!("timestamp map failed: {error:?}"))?;
        let ticks = {
            let mapped = slice
                .get_mapped_range()
                .map_err(|error| format!("timestamp read failed: {error}"))?;
            if mapped.len() < 16 {
                return Err("timestamp buffer is too short".to_owned());
            }
            let t0 = u64::from_ne_bytes(mapped[0..8].try_into().expect("8 bytes"));
            let t1 = u64::from_ne_bytes(mapped[8..16].try_into().expect("8 bytes"));
            t1.saturating_sub(t0)
        };
        readback.unmap();
        let ms = ticks as f64 * period / 1.0e6;
        if !ms.is_finite() || ms < 0.0 {
            return Err("GPU timestamp pair gave no usable duration".to_owned());
        }
        samples.push(ms);
    }
    Ok(samples)
}

fn sparse_dense_case(machine: &str, steps: u32, runs: u32) -> BenchCase {
    let id = "sparse_vs_dense";
    let name = "Sparse vs dense step cost, 128³, 4 threads";
    let metric = "ms/step";
    if let Some(reason) = low_memory_reason(available_memory_bytes(), 128u64.pow(3) * 2 * 120) {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            reason,
            "two 128³ CPU solvers are needed for the comparison",
        );
    }
    let grid = sim::grid(128);
    let params = sim_params();
    let mut sparse_solver = match CpuSolver::with_threads(grid, 4) {
        Ok(solver) => solver,
        Err(error) => {
            return BenchCase::skipped(
                id,
                name,
                metric,
                "ms",
                machine,
                format!("the sparse solver could not start: {error}"),
                "128³ sparse and dense comparison",
            );
        }
    };
    let mut dense_solver = match CpuSolver::with_threads(grid, 4) {
        Ok(solver) => solver,
        Err(error) => {
            return BenchCase::skipped(
                id,
                name,
                metric,
                "ms",
                machine,
                format!("the dense solver could not start: {error}"),
                "128³ sparse and dense comparison",
            );
        }
    };
    let mut sparse = sim::empty(grid);
    sim::seed_explosion(&mut sparse, grid);
    let cells = grid.cell_count();
    let mut dense = sim::empty(grid);
    dense.density.fill(1.0);
    dense.temperature.fill(2.0);
    dense.velocity.fill([0.2, 0.1, 0.0]);
    if let Err(error) = sparse_solver
        .step(&mut sparse, &params)
        .and_then(|()| dense_solver.step(&mut dense, &params))
    {
        return BenchCase::skipped(
            id,
            name,
            metric,
            "ms",
            machine,
            format!("the warm-up step failed: {error}"),
            "128³ sparse and dense comparison",
        );
    }
    let mut sparse_runs = Vec::with_capacity(runs as usize);
    let mut dense_runs = Vec::with_capacity(runs as usize);
    for run in 0..runs {
        // Alternate which volume goes first so a slow start or a frequency
        // step does not always land on the same side.
        let sparse_first = run % 2 == 0;
        for side in 0..2 {
            let run_sparse = (side == 0) == sparse_first;
            let start = Instant::now();
            for _ in 0..steps {
                let result = if run_sparse {
                    sparse_solver.step(&mut sparse, &params)
                } else {
                    dense_solver.step(&mut dense, &params)
                };
                if let Err(error) = result {
                    return BenchCase::skipped(
                        id,
                        name,
                        metric,
                        "ms",
                        machine,
                        format!(
                            "the {} step failed: {error}",
                            if run_sparse { "sparse" } else { "dense" }
                        ),
                        "128³ sparse and dense comparison",
                    );
                }
            }
            let elapsed = start.elapsed().as_secs_f64() * 1.0e3 / f64::from(steps);
            if run_sparse {
                sparse_runs.push(elapsed);
            } else {
                dense_runs.push(elapsed);
            }
        }
    }
    let dense_median = median(&dense_runs);
    let dense_min = dense_runs.iter().copied().fold(f64::INFINITY, f64::min);
    let dense_max = dense_runs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut case = BenchCase::measured(
        id,
        name,
        metric,
        "ms",
        machine,
        sparse_runs,
        format!(
            "128³ CPU solver, 4 threads, {steps} steps per run, {runs} runs; sparse = seeded fireball ({cells} cells); dense = every cell filled; dense median {dense_median:.3} ms/step (min {dense_min:.3}, max {dense_max:.3})"
        ),
    );
    case = case
        .with_extra("dense_median_ms", dense_median)
        .with_extra("dense_min_ms", dense_min)
        .with_extra("dense_max_ms", dense_max);
    case
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    if sorted.is_empty() {
        0.0
    } else if sorted.len() % 2 == 1 {
        sorted[sorted.len() / 2]
    } else {
        0.5 * (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2])
    }
}

fn vdb_sequence_cases(machine: &str, runs: u32) -> Vec<BenchCase> {
    let frames = 3u32;
    let grid = sim::grid(64);
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    let fuel = vec![0.5f32; grid.cell_count()];
    let dir = std::env::temp_dir().join(format!(
        "openember-bench-vdb-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    if let Err(error) = std::fs::create_dir_all(&dir) {
        let reason = format!("cannot create the sequence folder: {error}");
        return vec![
            BenchCase::skipped(
                "vdb_sequence_write",
                "VDB sequence write",
                "ms/frame",
                "ms",
                machine,
                reason.clone(),
                "3 frames, 64³, four grids",
            ),
            BenchCase::skipped(
                "vdb_sequence_read",
                "VDB sequence read",
                "ms/frame",
                "ms",
                machine,
                reason,
                "3 frames, 64³, four grids",
            ),
        ];
    }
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
        fuel: &fuel,
        age: &[],
        velocity: &volume.velocity,
    };
    let mut paths = Vec::new();
    for frame in 0..frames {
        paths.push(dir.join(format!("bench_{frame:04}.vdb")));
    }
    let write_detail = format!(
        "3 frames, 64³, density/temperature/fuel/velocity, no compression, seeded fireball; {runs} runs of the full sequence"
    );
    let read_detail = format!(
        "3 frames, 64³, density/temperature/fuel/velocity read back and checked for 64³ shape; {runs} runs of the full sequence"
    );
    let mut write_samples = Vec::with_capacity(runs as usize);
    for _ in 0..runs {
        let start = Instant::now();
        for path in &paths {
            if let Err(error) = write_vdb_with_fields(path, &grid, &data, 0.0, VdbCompression::None)
            {
                let reason = format!("VDB write failed: {error}");
                let _ = std::fs::remove_dir_all(&dir);
                return vec![
                    write_skipped(machine, &write_detail, reason.clone()),
                    vdb_read_skipped(
                        machine,
                        &read_detail,
                        format!("VDB read skipped because the sequence write failed: {error}"),
                    ),
                ];
            }
        }
        write_samples.push(start.elapsed().as_secs_f64() * 1.0e3 / f64::from(frames));
    }
    let mut read_samples = Vec::with_capacity(runs as usize);
    for _ in 0..runs {
        let start = Instant::now();
        for path in &paths {
            match read_vdb(path) {
                Ok(read) => {
                    if read.grid.size != [64, 64, 64]
                        || read.volume.density.len() != grid.cell_count()
                    {
                        let reason = format!(
                            "read back {} gave grid {:?}, expected 64³",
                            path.display(),
                            read.grid.size
                        );
                        let _ = std::fs::remove_dir_all(&dir);
                        return vec![
                            BenchCase::measured(
                                "vdb_sequence_write",
                                "VDB sequence write",
                                "ms/frame",
                                "ms",
                                machine,
                                write_samples,
                                write_detail,
                            ),
                            vdb_read_skipped(machine, &read_detail, reason),
                        ];
                    }
                }
                Err(error) => {
                    let reason = format!("VDB read failed: {error}");
                    let _ = std::fs::remove_dir_all(&dir);
                    return vec![
                        BenchCase::measured(
                            "vdb_sequence_write",
                            "VDB sequence write",
                            "ms/frame",
                            "ms",
                            machine,
                            write_samples,
                            write_detail,
                        ),
                        vdb_read_skipped(machine, &read_detail, reason),
                    ];
                }
            }
        }
        read_samples.push(start.elapsed().as_secs_f64() * 1.0e3 / f64::from(frames));
    }
    let bytes = paths
        .first()
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|meta| meta.len())
        .unwrap_or(0);
    let _ = std::fs::remove_dir_all(&dir);
    let mut write_case = BenchCase::measured(
        "vdb_sequence_write",
        "VDB sequence write",
        "ms/frame",
        "ms",
        machine,
        write_samples,
        write_detail,
    );
    if bytes > 0 {
        write_case = write_case.with_extra("first_frame_bytes", bytes as f64);
    }
    vec![
        write_case,
        BenchCase::measured(
            "vdb_sequence_read",
            "VDB sequence read",
            "ms/frame",
            "ms",
            machine,
            read_samples,
            read_detail,
        ),
    ]
}

fn write_skipped(machine: &str, detail: &str, reason: String) -> BenchCase {
    BenchCase::skipped(
        "vdb_sequence_write",
        "VDB sequence write",
        "ms/frame",
        "ms",
        machine,
        reason,
        detail,
    )
}

fn vdb_read_skipped(machine: &str, detail: &str, reason: String) -> BenchCase {
    BenchCase::skipped(
        "vdb_sequence_read",
        "VDB sequence read",
        "ms/frame",
        "ms",
        machine,
        reason,
        detail,
    )
}

/// The report summary line for the CLI text output.
pub fn report_text(report: &BenchReport, json_path: &Path, md_path: &Path) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "bench | {} | {} | {} | {} | {} measured, {} skipped\n",
        report.machine,
        report.os,
        report.cpu,
        report.gpu.as_deref().unwrap_or("no GPU"),
        report.measured_count(),
        report.skipped_count()
    ));
    for case in &report.cases {
        match case.status {
            openember_core::CaseStatus::Measured => {
                if let Some(value) = case.value {
                    out.push_str(&format!(
                        "{:<28} {:>10.3} {}  [{}]\n",
                        case.name, value, case.unit, case.machine
                    ));
                }
            }
            openember_core::CaseStatus::Skipped => {
                out.push_str(&format!(
                    "{:<28} skipped  {}\n",
                    case.name,
                    case.reason.as_deref().unwrap_or("not run")
                ));
            }
        }
        for (key, value) in &case.extra {
            let label = format!("  {key}");
            out.push_str(&format!("{label:<28} {:>10.3}\n", value));
        }
    }
    out.push_str(&format!(
        "wrote {} and {}\n",
        json_path.display(),
        md_path.display()
    ));
    out
}

/// All case ids in default order, for documentation and tests.
pub fn case_ids() -> Vec<&'static str> {
    vec![
        "sim_256_threads_1",
        "sim_256_threads_2",
        "sim_256_threads_4",
        "memory_512",
        "viewport_frame",
        "sparse_vs_dense",
        "vdb_sequence_write",
        "vdb_sequence_read",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_memory_makes_a_skip_reason_and_enough_memory_runs() {
        let reason =
            low_memory_reason(Some(512 * 1024 * 1024), 1024 * 1024 * 1024).expect("a skip reason");
        assert!(reason.contains("not enough memory"));
        assert!(reason.contains("GiB"));
        assert!(low_memory_reason(Some(8 * 1024 * 1024 * 1024), 1024 * 1024 * 1024).is_none());
        assert!(low_memory_reason(None, 1024).is_none());
    }

    #[test]
    fn the_256_byte_estimate_is_above_the_host_volume() {
        assert!(sim_256_bytes() > 256u64.pow(3) * 20);
    }

    #[test]
    fn the_median_handles_odd_and_even_runs() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
        assert_eq!(median(&[]), 0.0);
    }

    #[test]
    fn the_case_list_matches_the_required_suite() {
        let ids = case_ids();
        assert_eq!(ids.len(), 8);
        assert!(ids.contains(&"sim_256_threads_1"));
        assert!(ids.contains(&"sim_256_threads_2"));
        assert!(ids.contains(&"sim_256_threads_4"));
        assert!(ids.contains(&"memory_512"));
        assert!(ids.contains(&"viewport_frame"));
        assert!(ids.contains(&"sparse_vs_dense"));
        assert!(ids.contains(&"vdb_sequence_write"));
        assert!(ids.contains(&"vdb_sequence_read"));
    }
}
