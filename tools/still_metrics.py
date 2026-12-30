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
            if shade > 6.0 and not hot and not (b > r + 25 and b > g + 10 and b > 50):
                smoke_px += 1
                smoke_shade += shade
    out = {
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
