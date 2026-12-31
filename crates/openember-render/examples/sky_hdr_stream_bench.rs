//! Times streaming Radiance HDR loads on a generated large file.
//!
//! Run: cargo run -p openember-render --release --example sky_hdr_stream_bench

use std::time::Instant;

fn main() {
    let (width, height) = (2048u32, 1024u32);
    let mut path = std::env::temp_dir();
    path.push(format!("openember-stream-bench-{}.hdr", std::process::id()));
    let mut data = Vec::new();
    data.extend_from_slice(b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n");
    data.extend_from_slice(format!("-Y {height} +X {width}\n").as_bytes());
    let mut seed = 0x1234_5678u32;
    for y in 0..height {
        for _x in 0..width {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let r = (seed >> 24) as u8;
            let g = (seed >> 16) as u8;
            let b = (seed >> 8) as u8;
            let e = if y < height / 3 {
                129
            } else if y >= height - height / 3 {
                127
            } else {
                128
            };
            data.extend_from_slice(&[r, g, b, e]);
        }
    }
    std::fs::write(&path, &data).expect("write HDR");
    let bytes = data.len();
    drop(data);
    let mut times = Vec::new();
    for _ in 0..13 {
        let start = Instant::now();
        let sky = openember_render::load_sky_hdr(&path).expect("load");
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        assert_eq!((sky.width, sky.height), (width, height));
    }
    std::fs::remove_file(&path).ok();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let peak_rss_kb = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                line.strip_prefix("VmHWM:")
                    .and_then(|rest| rest.split_whitespace().next())
                    .and_then(|value| value.parse::<u64>().ok())
            })
        })
        .unwrap_or(0);
    println!(
        "file_bytes={bytes} median_ms={:.3} min_ms={:.3} max_ms={:.3} peak_rss_kb={peak_rss_kb}",
        times[6], times[0], times[12]
    );
}
