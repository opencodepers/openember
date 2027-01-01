#!/usr/bin/env python3
"""Measures a PNG still: colour percentiles, clipping and edge gradient.

Uses ffmpeg to decode PNG to raw RGB, so it needs no Python image library.
Reads WxH from the first ffmpeg line. Output is JSON on stdout.
"""
import json
import subprocess
import sys


def load(path):
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
         "stream=width,height", "-of", "csv=p=0", path],
        capture_output=True, text=True, check=True).stdout.strip().split(",")
    w, h = int(probe[0]), int(probe[1])
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        capture_output=True, check=True).stdout
    assert len(raw) == w * h * 3, (len(raw), w, h)
    return w, h, raw


def lum_at(raw, i):
    return 0.2126 * raw[i] + 0.7152 * raw[i + 1] + 0.0722 * raw[i + 2]


def measure(path):
    w, h, raw = load(path)
    lum = [0.0] * (w * h)
    reds, greens, blues = [], [], []
    clips = bright = blue = 0
    fire_r, fire_g, fire_b = [], [], []
    fire_mask = [False] * (w * h)
    for p in range(w * h):
        i = p * 3
        r, g, b = raw[i], raw[i + 1], raw[i + 2]
        lum[p] = 0.2126 * r + 0.7152 * g + 0.0722 * b
        reds.append(r)
        greens.append(g)
        blues.append(b)
        if r >= 254 or g >= 254 or b >= 254:
            clips += 1
        if max(r, g, b) > 200:
            bright += 1
        if b > r + 25 and b > g + 10 and b > 50:
            blue += 1
        if r > 110 and r >= b:
            fire_r.append(r)
            fire_g.append(g)
            fire_b.append(b)
            fire_mask[p] = True
    # Gradients: central difference in x and y, magnitude, on 8-bit luminance.
    grads = []
    for y in range(1, h - 1):
        row = y * w
        for x in range(1, w - 1):
            p = row + x
            gx = (lum[p + 1] - lum[p - 1]) * 0.5
            gy = (lum[p + w] - lum[p - w]) * 0.5
            grads.append((gx * gx + gy * gy) ** 0.5)
    grads.sort(reverse=True)
    top = max(1, len(grads) // 100)
    # levels per 1% of image width: per-pixel gradient times pixels in 1% width
    scale = w / 100.0
    top_mean_raw = sum(grads[:top]) / top
    top_max_raw = grads[0]
    # 0.58.0 smoke column measure: in the upper 65% of the frame, compare
    # every pixel with the sky on the same row at the left and right edges
    # (clear of the plume). A smoke pixel is at least 6 levels darker than
    # that sky and is not a hot flame pixel. Reports pixels, fraction of the
    # upper band and the mean darkening in levels.
    top_limit = int(h * 0.65)
    smoke_px = 0
    smoke_shade = 0.0
    smoke_sum = [0.0, 0.0, 0.0]
    sil_px = 0
    sil_sum = [0.0, 0.0, 0.0]
    band_px = 0
    for y in range(top_limit):
        row = y * w
        sky = (lum[row + 2] + lum[row + 3] + lum[row + w - 3] + lum[row + w - 4]) * 0.25
        for x in range(w):
            p = row + x
            i = p * 3
            r, g, b = raw[i], raw[i + 1], raw[i + 2]
            band_px += 1
            shade = sky - lum[p]
            hot = r > 110 and r >= b
            # 0.61.0 smoke/fire separation: non-fire plume silhouette in the
            # upper band, light or dark, where any channel differs from the
            # row-edge sky by more than 12 levels.
            if not hot:
                edge_i = row * 3 + 2 * 3
                edge_r, edge_g, edge_b = raw[edge_i], raw[edge_i + 1], raw[edge_i + 2]
                if max(abs(r - edge_r), abs(g - edge_g), abs(b - edge_b)) > 12:
                    sil_px += 1
                    sil_sum[0] += r
                    sil_sum[1] += g
                    sil_sum[2] += b
            if shade > 6.0 and not hot and not (b > r + 25 and b > g + 10 and b > 50):
                smoke_px += 1
                smoke_shade += shade
                smoke_sum[0] += r
                smoke_sum[1] += g
                smoke_sum[2] += b
    # 0.61.0 sheet-thickness measure: contiguous horizontal and vertical runs
    # of fire pixels (r > 110 and r >= b), median and p90 run length in pixels.
    def runs(length_axis):
        lengths = []
        if length_axis == "h":
            for y in range(h):
                run = 0
                for x in range(w):
                    if fire_mask[y * w + x]:
                        run += 1
                    elif run:
                        lengths.append(run)
                        run = 0
                if run:
                    lengths.append(run)
        else:
            for x in range(w):
                run = 0
                for y in range(h):
                    if fire_mask[y * w + x]:
                        run += 1
                    elif run:
                        lengths.append(run)
                        run = 0
                if run:
                    lengths.append(run)
        lengths.sort()
        if not lengths:
            return 0, 0
        return lengths[len(lengths) // 2], lengths[min(len(lengths) - 1, int(len(lengths) * 0.9))]
    fire_h_median, fire_h_p90 = runs("h")
    fire_v_median, fire_v_p90 = runs("v")
    # 0.68.0 silhouette shape measures of the fire mask: plume height (top to
    # bottom fire row), tilt (mean x of the top quarter minus mean x of the
    # bottom quarter, pixels) and edge roughness (horizontal fire runs per
    # fire pixel and mask perimeter per fire pixel).
    fire_points = [(p % w, p // w) for p in range(w * h) if fire_mask[p]]
    if fire_points:
        ys = [y for _, y in fire_points]
        top_y, bottom_y = min(ys), max(ys)
        plume_height = bottom_y - top_y + 1

        def band_mean_x(y0, y1):
            xs = [x for x, y in fire_points if y0 <= y <= y1]
            return sum(xs) / len(xs) if xs else 0.0

        quarter = max(1, plume_height // 4)
        tilt = band_mean_x(top_y, top_y + quarter - 1) - band_mean_x(
            bottom_y - quarter + 1, bottom_y
        )
        row_runs = 0
        rows = {}
        for x, y in fire_points:
            rows.setdefault(y, []).append(x)
        for xs in rows.values():
            xs.sort()
            row_runs += 1
            for a, b in zip(xs, xs[1:]):
                if b > a + 1:
                    row_runs += 1
        mask = set(fire_points)
        perimeter = sum(
            1
            for x, y in fire_points
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
            if (x + dx, y + dy) not in mask
        )
        roughness = row_runs / len(fire_points)
        per_area = perimeter / len(fire_points)
    else:
        plume_height = 0
        tilt = 0.0
        roughness = 0.0
        per_area = 0.0
    out = {
        "fire_plume_height_px": plume_height,
        "fire_tilt_px": round(tilt, 2),
        "fire_edge_roughness_runs_per_px": round(roughness, 4),
        "fire_perimeter_per_area": round(per_area, 4),
        "path": path,
        "smoke_band_rows": top_limit,
        "smoke_px_top": smoke_px,
        "smoke_frac_top": smoke_px / max(1, band_px),
        "smoke_shade_mean": smoke_shade / max(1, smoke_px),
        "width": w,
        "height": h,
        "p99_all": [sorted(c)[int(len(c) * 0.99)] for c in (reds, greens, blues)],
        "p99_core": [
            sorted(c)[int(len(c) * 0.99)] if c else 0
            for c in (fire_r, fire_g, fire_b)
        ],
        "clip_px": clips,
        "bright_px": bright,
        "fire_thickness_h_median_px": fire_h_median,
        "fire_thickness_h_p90_px": fire_h_p90,
        "fire_thickness_v_median_px": fire_v_median,
        "fire_thickness_v_p90_px": fire_v_p90,
        "mean_fire_rgb": [
            sum(fire_r) / len(fire_r) if fire_r else 0.0,
            sum(fire_g) / len(fire_g) if fire_g else 0.0,
            sum(fire_b) / len(fire_b) if fire_b else 0.0,
        ],
        "mean_smoke_rgb_upper65": [v / smoke_px if smoke_px else 0.0 for v in smoke_sum],
        "silhouette_px_top": sil_px,
        "silhouette_frac_top": sil_px / max(1, band_px),
        "mean_silhouette_rgb_upper65": [v / sil_px if sil_px else 0.0 for v in sil_sum],
        "fire_vs_silhouette_lum_gap": (
            (0.2126 * sum(fire_r) + 0.7152 * sum(fire_g) + 0.0722 * sum(fire_b)) / len(fire_r)
            - 0.2126 * sil_sum[0] / sil_px
            - 0.7152 * sil_sum[1] / sil_px
            - 0.0722 * sil_sum[2] / sil_px
            if fire_r and sil_px
            else 0.0
        ),
        "fire_vs_smoke_lum_gap": (
            (0.2126 * sum(fire_r) + 0.7152 * sum(fire_g) + 0.0722 * sum(fire_b)) / len(fire_r)
            - 0.2126 * smoke_sum[0] / smoke_px
            - 0.7152 * smoke_sum[1] / smoke_px
            - 0.0722 * smoke_sum[2] / smoke_px
            if fire_r and smoke_px
            else 0.0
        ),
        "blue_px": blue,
        "fire_px": len(fire_r),
        "mean_lum": sum(lum) / len(lum),
        # levels per 1% width (central-diff magnitude, mean/max of top 1%)
        "edge_mean": top_mean_raw * scale,
        "edge_max": top_max_raw * scale,
        # raw per-pixel gradient numbers for reference
        "grad_mean_raw": top_mean_raw,
        "grad_max_raw": top_max_raw,
        # mean levels per 1% width as a plain 1% block gradient (user-facing)
        "block_mean": top_mean_raw * (w / 100.0) / 10.0,
    }
    return out


if __name__ == "__main__":
    for arg in sys.argv[1:]:
        print(json.dumps(measure(arg), sort_keys=True))
