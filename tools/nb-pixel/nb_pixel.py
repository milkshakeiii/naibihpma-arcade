#!/usr/bin/env python3
"""
nb-pixel: Generate and extract true native-grid pixel art from Nano Banana 2.1.

Automatically detects whether an image is a solid-backdrop sprite (chroma-keying
and cropping to a clean 1-bit-alpha asset) or a full-bleed background/scene,
recovers the model's exact native pixel-block grid via constant-color run-length
quantums + 1D DFT comb + elastic dynamic-programming grid alignment, and outputs
ungarbled, lossless indexed PNGs.
"""

from __future__ import annotations

import argparse
import collections
import io
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path
from PIL import Image


def flat_pixels(img: Image.Image):
    if hasattr(img, "get_flattened_data"):
        return img.get_flattened_data()
    return img.getdata()


def detect_mode_and_bg(rgba: Image.Image) -> tuple[str, tuple[int, int, int]]:
    """
    Inspect perimeter pixels to determine if the image has a uniform solid
    chroma/backdrop ('sprite') or is a full-bleed edge-to-edge scene ('background').
    """
    w, h = rgba.size
    px = rgba.load()
    border = []
    step = max(1, min(w, h) // 128)
    for x in range(0, w, step):
        border.append(px[x, 0][:3])
        border.append(px[x, h - 1][:3])
    for y in range(0, h, step):
        border.append(px[0, y][:3])
        border.append(px[w - 1, y][:3])

    # Cluster quantized border colors (4-bit bins)
    bins: dict[tuple[int, int, int], list[tuple[int, int, int]]] = collections.defaultdict(list)
    for rgb in border:
        bins[(rgb[0] >> 4, rgb[1] >> 4, rgb[2] >> 4)].append(rgb)

    dominant_bin = max(bins.values(), key=len)
    bg = (
        int(round(sum(c[0] for c in dominant_bin) / len(dominant_bin))),
        int(round(sum(c[1] for c in dominant_bin) / len(dominant_bin))),
        int(round(sum(c[2] for c in dominant_bin) / len(dominant_bin))),
    )

    near_count = sum(
        1
        for c in border
        if (c[0] - bg[0]) ** 2 + (c[1] - bg[1]) ** 2 + (c[2] - bg[2]) ** 2 < 45 * 45
    )
    corners = [px[0, 0][:3], px[w - 1, 0][:3], px[0, h - 1][:3], px[w - 1, h - 1][:3]]
    corners_match = sum(
        1
        for c in corners
        if (c[0] - bg[0]) ** 2 + (c[1] - bg[1]) ** 2 + (c[2] - bg[2]) ** 2 < 55 * 55
    )

    if near_count >= len(border) * 0.68 and corners_match >= 3:
        return "sprite", bg
    return "background", bg


def remove_sprite_backdrop(
    rgba: Image.Image,
    bg: tuple[int, int, int],
    key_interior_holes: bool = True,
) -> Image.Image:
    """
    Border-connected flood-fill backdrop removal + optional pure-#FF00FF enclosed
    hole removal + 1px chroma halo despill. Safe for chromatic sprites because
    interior pixels are preserved unless they are exact pure chroma backdrop!
    """
    w, h = rgba.size
    px = rgba.load()
    bg_is_magenta = (bg[0] + bg[2] - 2 * bg[1]) > 210 and bg[0] > 180 and bg[2] > 180
    bg_is_green = (2 * bg[1] - bg[0] - bg[2]) > 210 and bg[1] > 180

    def is_bg(rgb: tuple[int, int, int], tol: int = 72) -> bool:
        dr, dg, db = rgb[0] - bg[0], rgb[1] - bg[1], rgb[2] - bg[2]
        if dr * dr + dg * dg + db * db < tol * tol:
            return True
        if bg_is_magenta:
            return (rgb[0] + rgb[2] - 2 * rgb[1]) > 185 and rgb[0] > 130 and rgb[2] > 130 and abs(rgb[0] - rgb[2]) < 75
        if bg_is_green:
            return (2 * rgb[1] - rgb[0] - rgb[2]) > 185 and rgb[1] > 130 and abs(rgb[0] - rgb[2]) < 75
        return False

    visited = bytearray(w * h)
    bg_mask = bytearray(w * h)
    q = collections.deque()

    def seed(x: int, y: int) -> None:
        idx = y * w + x
        if not visited[idx] and is_bg(px[x, y][:3], tol=78):
            visited[idx] = 1
            bg_mask[idx] = 1
            q.append((x, y))

    for x in range(w):
        seed(x, 0)
        seed(x, h - 1)
    for y in range(h):
        seed(0, y)
        seed(w - 1, y)

    while q:
        x, y = q.popleft()
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                nidx = ny * w + nx
                if not visited[nidx]:
                    visited[nidx] = 1
                    if is_bg(px[nx, ny][:3], tol=72):
                        bg_mask[nidx] = 1
                        q.append((nx, ny))

    # Only clear interior enclosed holes if they match the exact pure chroma key tightly
    # (so purple/violet dragon scales or green emerald scales are NEVER accidentally erased!)
    if key_interior_holes and (bg_is_magenta or bg_is_green):
        for y in range(h):
            row = y * w
            for x in range(w):
                idx = row + x
                if not bg_mask[idx]:
                    r, g, b, _ = px[x, y]
                    if (r - bg[0]) ** 2 + (g - bg[1]) ** 2 + (b - bg[2]) ** 2 < 32 * 32:
                        bg_mask[idx] = 1

    # Strip 1px outer chroma-tainted anti-alias fringe touching background
    if bg_is_magenta:
        fringe = []
        for y in range(1, h - 1):
            row = y * w
            for x in range(1, w - 1):
                idx = row + x
                if not bg_mask[idx] and (
                    bg_mask[idx - 1] or bg_mask[idx + 1] or bg_mask[idx - w] or bg_mask[idx + w]
                ):
                    r, g, b, _ = px[x, y]
                    if (r + b - 2 * g) > 135 and b > g + 45 and r > g + 35:
                        fringe.append(idx)
        for idx in fringe:
            bg_mask[idx] = 1

    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    opx = out.load()
    for y in range(h):
        row = y * w
        for x in range(w):
            idx = row + x
            if not bg_mask[idx]:
                r, g, b, a = px[x, y]
                if a < 128:
                    continue
                # Despill JPEG chroma bleed ONLY on dark border pixels touching bg_mask
                if bg_is_magenta and 0 < x < w - 1 and 0 < y < h - 1:
                    if bg_mask[idx - 1] or bg_mask[idx + 1] or bg_mask[idx - w] or bg_mask[idx + w]:
                        if (r + b - 2 * g) > 35 and g < 80:
                            neutral = max(12, g)
                            r = min(r, neutral + 6)
                            b = min(b, neutral + 12)
                            g = max(14, neutral + 2)
                opx[x, y] = (r, g, b, 255)
    return out


def compute_edge_profiles(rgba: Image.Image, bbox: tuple[int, int, int, int]) -> tuple[list[float], list[float]]:
    w, h = rgba.size
    px = rgba.load()
    x0, y0, x1, y1 = bbox
    gx = [0.0] * w
    gy = [0.0] * h

    for y in range(max(1, y0), min(h, y1)):
        for x in range(max(1, x0), min(w, x1)):
            r, g, b, a = px[x, y]
            r0, g0, b0, a0 = px[x - 1, y]
            if a > 0 or a0 > 0:
                dx = abs(r - r0) + abs(g - g0) + abs(b - b0) + abs(a - a0)
                if dx > 30:
                    gx[x] += dx
            r1, g1, b1, a1 = px[x, y - 1]
            if a > 0 or a1 > 0:
                dy = abs(r - r1) + abs(g - g1) + abs(b - b1) + abs(a - a1)
                if dy > 30:
                    gy[y] += dy
    return gx, gy


def measure_run_length_quantum(rgba: Image.Image, bbox: tuple[int, int, int, int]) -> float | None:
    """
    Measure the fundamental 1-cell pixel width across ANY pixel art (lined sprites
    OR lineless full-bleed landscapes) by histogramming constant-color run lengths
    along rows and columns, plus dark-outline runs when present.
    """
    px = rgba.load()
    x0, y0, x1, y1 = bbox
    dark_runs = collections.Counter()
    color_runs = collections.Counter()

    # Row scan
    for y in range(y0, y1, 3):
        d_run = 0
        c_run = 0
        sr = sg = sb = -999
        for x in range(x0, x1):
            r, g, b, a = px[x, y]
            if a < 128:
                if 2 <= d_run <= 120:
                    dark_runs[d_run] += 1
                if 2 <= c_run <= 120:
                    color_runs[c_run] += 1
                d_run = c_run = 0
                sr = -999
                continue

            if r < 55 and g < 55 and b < 68:
                d_run += 1
            elif d_run > 0:
                if 2 <= d_run <= 120:
                    dark_runs[d_run] += 1
                d_run = 0

            if sr < 0:
                sr, sg, sb = r, g, b
                c_run = 1
            elif abs(r - sr) + abs(g - sg) + abs(b - sb) <= 26:
                c_run += 1
            else:
                if 2 <= c_run <= 120:
                    color_runs[c_run] += 1
                sr, sg, sb = r, g, b
                c_run = 1
        if 2 <= c_run <= 120:
            color_runs[c_run] += 1

    # Col scan
    for x in range(x0, x1, 3):
        d_run = 0
        c_run = 0
        sr = sg = sb = -999
        for y in range(y0, y1):
            r, g, b, a = px[x, y]
            if a < 128:
                if 2 <= d_run <= 120:
                    dark_runs[d_run] += 1
                if 2 <= c_run <= 120:
                    color_runs[c_run] += 1
                d_run = c_run = 0
                sr = -999
                continue

            if r < 55 and g < 55 and b < 68:
                d_run += 1
            elif d_run > 0:
                if 2 <= d_run <= 120:
                    dark_runs[d_run] += 1
                d_run = 0

            if sr < 0:
                sr, sg, sb = r, g, b
                c_run = 1
            elif abs(r - sr) + abs(g - sg) + abs(b - sb) <= 26:
                c_run += 1
            else:
                if 2 <= c_run <= 120:
                    color_runs[c_run] += 1
                sr, sg, sb = r, g, b
                c_run = 1
        if 2 <= c_run <= 120:
            color_runs[c_run] += 1

    def first_prominent_quantum(hist: collections.Counter, min_total: int = 50) -> float | None:
        total = sum(hist.values())
        if total < min_total:
            return None
        masses = {}
        for w_int in range(2, 75):
            lo_w = max(2, w_int - max(1, w_int // 8))
            hi_w = w_int + max(1, w_int // 8)
            masses[w_int] = sum(hist[k] for k in range(lo_w, hi_w + 1))

        peak_mass = max(masses.values())
        best_w = max(masses, key=lambda k: masses[k])

        # Prefer the smallest local peak that carries substantial weight (the 1-cell quantum!)
        for w_int in range(2, best_w):
            m = masses[w_int]
            is_local_max = m >= masses.get(w_int - 1, 0) and m >= masses.get(w_int + 1, 0)
            if is_local_max and m >= peak_mass * 0.58 and m >= total * 0.14:
                best_w = w_int
                break

        lo_w = max(2, best_w - max(1, best_w // 8))
        hi_w = best_w + max(1, best_w // 8)
        denom = sum(hist[k] for k in range(lo_w, hi_w + 1))
        return sum(k * hist[k] for k in range(lo_w, hi_w + 1)) / max(1, denom)

    q_dark = first_prominent_quantum(dark_runs, min_total=45)
    q_color = first_prominent_quantum(color_runs, min_total=80)

    if q_dark is not None and q_color is not None:
        # If both agree closely or dark outlines define crisp 1px borders, prefer the finer quantum
        if abs(q_dark - q_color) <= max(1.5, 0.25 * q_dark):
            return 0.5 * (q_dark + q_color)
        return min(q_dark, q_color) if q_color >= 2.3 else q_dark
    return q_dark if q_dark is not None else q_color


def cell_interior_spread(rgba: Image.Image, bbox: tuple[int, int, int, int], per: float) -> float:
    px = rgba.load()
    x0, y0, x1, y1 = bbox
    step = max(int(round(per)), int((x1 - x0) // 14), 4)
    half = max(1, int(per * 0.28))
    spreads = []
    for cy in range(y0 + int(per), y1 - int(per), step):
        for cx in range(x0 + int(per), x1 - int(per), step):
            if px[cx, cy][3] < 128:
                continue
            rs, gs, bs = [], [], []
            ok = True
            s_step = max(1, half // 3)
            for dy in range(-half, half + 1, s_step):
                for dx in range(-half, half + 1, s_step):
                    r, g, b, a = px[cx + dx, cy + dy]
                    if a < 128:
                        ok = False
                        break
                    rs.append(r); gs.append(g); bs.append(b)
                if not ok:
                    break
            if ok and len(rs) >= 4:
                spreads.append((max(rs) - min(rs)) + (max(gs) - min(gs)) + (max(bs) - min(bs)))
    if not spreads:
        return 999.0
    spreads.sort()
    return float(spreads[min(len(spreads) - 1, int(len(spreads) * 0.65))])


def detect_native_period(
    rgba: Image.Image,
    gx: list[float],
    gy: list[float],
    bbox: tuple[int, int, int, int],
) -> tuple[float, float, float]:
    """Return (period_x, period_y, dft_confidence_score)."""
    x0, y0, x1, y1 = bbox
    max_span = max(64, x1 - x0, y1 - y0)

    def hp_filter(sig: list[float], lo: int, hi: int, win: int) -> list[float]:
        sub = sig[lo:hi]
        n = len(sub)
        out = [0.0] * n
        for i in range(n):
            a = max(0, i - win)
            b = min(n, i + win + 1)
            out[i] = sub[i] - (sum(sub[a:b]) / (b - a))
        return out

    zx_ufine = hp_filter(gx, x0, x1, win=2)
    zy_ufine = hp_filter(gy, y0, y1, win=2)
    zx_fine = hp_filter(gx, x0, x1, win=6)
    zy_fine = hp_filter(gy, y0, y1, win=6)
    zx_coarse = hp_filter(gx, x0, x1, win=80)
    zy_coarse = hp_filter(gy, y0, y1, win=80)

    def dft_score(z: list[float], per: float) -> float:
        omega = 2.0 * math.pi / per
        re_s = im_s = 0.0
        norm = math.hypot(*z) + 1e-9
        for idx, val in enumerate(z):
            re_s += val * math.cos(omega * idx)
            im_s += val * math.sin(omega * idx)
        return math.hypot(re_s, im_s) / (norm * math.sqrt(len(z) / 2.0 + 1e-9))

    def score_xy(per: float) -> tuple[float, float]:
        if per < 4.5:
            return dft_score(zx_ufine, per), dft_score(zy_ufine, per)
        if per < 16.0:
            return dft_score(zx_fine, per), dft_score(zy_fine, per)
        return dft_score(zx_coarse, per), dft_score(zy_coarse, per)

    def score_p(per: float) -> float:
        sx, sy = score_xy(per)
        return 0.5 * (sx + sy)

    quantum = measure_run_length_quantum(rgba, bbox)

    # Check macro flat-block sprites (e.g. 8x8 / 16x16 lineless blocks)
    for n_grid in range(8, 33):
        per_macro = rgba.width / n_grid
        if per_macro >= 32.0:
            sp = cell_interior_spread(rgba, bbox, per_macro)
            sc = score_p(per_macro)
            if sp <= 24.0 and sc >= 0.14:
                return round(per_macro, 4), round(per_macro, 4), round(sc, 3)

    if quantum is not None:
        lo_p = max(1.95, quantum * 0.78)
        hi_p = min(64.0, quantum * 2.25)
        best_sc = -1.0
        best_p = quantum
        p = lo_p
        while p <= hi_p:
            sc = score_p(p)
            prior = 1.0 if p <= quantum * 1.35 else 0.78
            if sc * prior > best_sc:
                best_sc = sc * prior
                best_p = p
            # Step proportionally to Rayleigh mainlobe width (p^2 / max_span) so narrow
            # high-frequency resonance peaks on wide canvases are never stepped over!
            p += max(0.001, min(0.05, 0.18 * (p * p) / max_span))
    else:
        best_sc = -1.0
        best_p = 4.0
        p = 1.95
        while p <= 32.0:
            sc = score_p(p)
            if sc > best_sc:
                best_sc = sc
                best_p = p
            p += max(0.001, min(0.05, 0.18 * (p * p) / max_span))

    # Fine independent polish on X and Y within +-1.2% around best_p
    fine_step = max(0.0004, 0.04 * (best_p * best_p) / max_span)
    half_win = max(fine_step * 8, best_p * 0.012)
    px_best, sx_best = best_p, -1.0
    py_best, sy_best = best_p, -1.0
    p = max(1.95, best_p - half_win)
    while p <= best_p + half_win:
        sx, sy = score_xy(p)
        if sx > sx_best:
            sx_best, px_best = sx, p
        if sy > sy_best:
            sy_best, py_best = sy, p
        p += fine_step

    conf = 0.5 * (sx_best + sy_best)
    return round(px_best, 5), round(py_best, 5), round(conf, 3)


def fit_elastic_grid_lines(
    sig: list[float],
    lo: int,
    hi: int,
    period: float,
    full_bleed: bool = False,
) -> list[int]:
    """
    Phase-lock + elastic dynamic-programming grid placement along x or y.
    For full-bleed backgrounds, cover [0 .. len(sig)] edge-to-edge cleanly.
    """
    n = len(sig)
    steps = 40
    best_phase = 0.0
    best_energy = -1.0
    for s in range(steps):
        ph = (s / steps) * period
        pos = lo + ph
        e = 0.0
        while pos < hi:
            idx = int(round(pos))
            if 0 <= idx < n:
                e += sig[idx]
                if idx > 0:
                    e += 0.3 * sig[idx - 1]
                if idx + 1 < n:
                    e += 0.3 * sig[idx + 1]
            pos += period
        if e > best_energy:
            best_energy = e
            best_phase = ph

    if full_bleed:
        phase = best_phase % period
        nominal = [0.0]
        pos = phase + period if phase < period * 0.45 else phase
        while pos < n - period * 0.45:
            nominal.append(pos)
            pos += period
        nominal.append(float(n))
    else:
        start = lo + best_phase
        while start > lo:
            start -= period
        nominal = []
        pos = start
        while pos <= hi + period * 0.5:
            nominal.append(pos)
            pos += period

    if period >= 28.0 or len(nominal) < 4:
        lines = [max(0, min(n, int(round(p)))) for p in nominal]
        return lines

    max_d = max(1, min(3, int(round(period * 0.22))))
    deltas = list(range(-max_d, max_d + 1))
    m_lines = len(nominal)
    max_sig = max(sig[lo:hi] or [1.0]) + 1e-6
    spring_k = 0.48 * max_sig

    dp = [[0.0] * len(deltas) for _ in range(m_lines)]
    back = [[0] * len(deltas) for _ in range(m_lines)]

    for di, d in enumerate(deltas):
        if full_bleed and d != 0:
            dp[0][di] = -1e18
            continue
        x = max(0, min(n - 1, int(round(nominal[0])) + d))
        dp[0][di] = sig[x] - 0.1 * spring_k * (d * d)

    for k in range(1, m_lines):
        nom_k = int(round(nominal[k]))
        nom_prev = int(round(nominal[k - 1]))
        is_last_bleed = full_bleed and (k == m_lines - 1)
        for di, d in enumerate(deltas):
            if is_last_bleed and d != 0:
                dp[k][di] = -1e18
                continue
            x = n if is_last_bleed else max(0, min(n - 1, nom_k + d))
            edge_val = 0.0 if x >= n else sig[x]
            best_v = -1e18
            best_pi = 0
            for pi, pd in enumerate(deltas):
                if dp[k - 1][pi] <= -1e17:
                    continue
                x_prev = max(0, min(n - 1, nom_prev + pd))
                step = x - x_prev
                if step < max(2, int(period * 0.58)):
                    continue
                err = step - period
                drift = d * 0.25
                score = dp[k - 1][pi] + edge_val - spring_k * (err * err + drift * drift)
                if score > best_v:
                    best_v = score
                    best_pi = pi
            dp[k][di] = best_v
            back[k][di] = best_pi

    cur_di = max(range(len(deltas)), key=lambda i: dp[m_lines - 1][i])
    lines = [0] * m_lines
    for k in range(m_lines - 1, -1, -1):
        if full_bleed and k == m_lines - 1:
            lines[k] = n
        elif full_bleed and k == 0:
            lines[k] = 0
        else:
            lines[k] = max(0, min(n, int(round(nominal[k])) + deltas[cur_di]))
        cur_di = back[k][cur_di]

    return lines


def sample_native_cells(
    rgba: Image.Image,
    x_lines: list[int],
    y_lines: list[int],
    full_bleed: bool,
    max_colors: int,
    pad: int,
) -> Image.Image:
    w_src, h_src = rgba.size
    px = rgba.load()
    gw = len(x_lines) - 1
    gh = len(y_lines) - 1
    grid_img = Image.new("RGBA", (gw, gh), (0, 0, 0, 0))
    gpx = grid_img.load()

    for gy in range(gh):
        y0, y1 = y_lines[gy], min(h_src, y_lines[gy + 1])
        if y1 <= y0:
            continue
        trim_y = min((y1 - y0 - 1) // 2, max(0, int((y1 - y0) * 0.22)))
        cy0, cy1 = y0 + trim_y, max(y0 + trim_y + 1, y1 - trim_y)

        for gx in range(gw):
            x0, x1 = x_lines[gx], min(w_src, x_lines[gx + 1])
            if x1 <= x0:
                continue
            trim_x = min((x1 - x0 - 1) // 2, max(0, int((x1 - x0) * 0.22)))
            cx0, cx1 = x0 + trim_x, max(x0 + trim_x + 1, x1 - trim_x)

            total = 0
            opaque = 0
            buckets: dict[tuple[int, int, int], list[int]] = {}
            for sy in range(cy0, cy1):
                for sx in range(cx0, cx1):
                    total += 1
                    r, g, b, a = px[sx, sy]
                    if full_bleed or a > 128:
                        opaque += 1
                        key = (r >> 2, g >> 2, b >> 2)
                        bkt = buckets.get(key)
                        if bkt is None:
                            buckets[key] = [1, r, g, b]
                        else:
                            bkt[0] += 1
                            bkt[1] += r
                            bkt[2] += g
                            bkt[3] += b

            if buckets and (full_bleed or opaque * 2 >= total):
                best = max(buckets.values(), key=lambda v: v[0])
                cnt = best[0]
                gpx[gx, gy] = (best[1] // cnt, best[2] // cnt, best[3] // cnt, 255)

    if not full_bleed:
        bbox = grid_img.getbbox()
        if not bbox:
            raise RuntimeError("Extracted sprite is empty after background removal.")
        grid_img = grid_img.crop(bbox)

    # Collapse tiny JPEG 4:2:0 sub-block drift (L1 <= 9) across adjacent flat cells
    # while preserving every deliberate pixel-art shading step (typically L1 >= 18).
    tw, th = grid_img.size
    tpx = grid_img.load()
    for y in range(th):
        for x in range(tw):
            r, g, b, a = tpx[x, y]
            if a < 128:
                continue
            if x > 0:
                pr, pg, pb, pa = tpx[x - 1, y]
                if pa > 128 and abs(r - pr) + abs(g - pg) + abs(b - pb) <= 9:
                    tpx[x, y] = (pr, pg, pb, 255)
                    r, g, b = pr, pg, pb
            if y > 0:
                ur, ug, ub, ua = tpx[x, y - 1]
                if ua > 128 and abs(r - ur) + abs(g - ug) + abs(b - ub) <= 9:
                    tpx[x, y] = (ur, ug, ub, 255)

    coords, rgbs = [], []
    for y in range(th):
        for x in range(tw):
            r, g, b, a = tpx[x, y]
            if a > 128:
                coords.append((x, y))
                rgbs.append((r, g, b))

    if max_colors > 0 and rgbs:
        strip = Image.new("RGB", (len(rgbs), 1))
        strip.putdata(rgbs)
        q_method = Image.Quantize.MEDIANCUT if max_colors <= 256 else Image.Quantize.FASTOCTREE
        q_strip = strip.quantize(
            colors=min(256 if full_bleed else 255, max_colors),
            method=q_method,
            dither=Image.Dither.NONE,
        ).convert("RGB")
        quant_rgbs = list(flat_pixels(q_strip))
    else:
        quant_rgbs = rgbs

    actual_pad = 0 if (full_bleed or max(tw, th) <= 10) else pad
    out = Image.new("RGBA", (tw + 2 * actual_pad, th + 2 * actual_pad), (0, 0, 0, 0))
    opx = out.load()
    for (x, y), rgb in zip(coords, quant_rgbs):
        opx[x + actual_pad, y + actual_pad] = (rgb[0], rgb[1], rgb[2], 255)
    return out


def save_compact_png(img: Image.Image, out_path: Path) -> int:
    """Write minimal lossless 8-bit indexed PNG when <=255 colors, else optimized RGBA PNG."""
    w, h = img.size
    px = img.load()
    has_transparency = False
    unique_rgbs = {}
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a < 128:
                has_transparency = True
            else:
                if (r, g, b) not in unique_rgbs:
                    unique_rgbs[(r, g, b)] = len(unique_rgbs)

    max_pal = 255 if has_transparency else 256
    out_path.parent.mkdir(parents=True, exist_ok=True)
    if len(unique_rgbs) <= max_pal:
        offset = 1 if has_transparency else 0
        pal_entries = [(0, 0, 0)] if has_transparency else []
        cmap = {}
        for rgb, idx in unique_rgbs.items():
            cmap[rgb] = idx + offset
            pal_entries.append(rgb)

        rows = []
        for y in range(h):
            row = bytearray([0])
            for x in range(w):
                r, g, b, a = px[x, y]
                row.append(0 if a < 128 else cmap[(r, g, b)])
            rows.append(bytes(row))

        def chunk(tag: bytes, data: bytes) -> bytes:
            return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

        ihdr = struct.pack(">IIBBBBB", w, h, 8, 3, 0, 0, 0)
        plte = b"".join(bytes(c) for c in pal_entries)
        png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"PLTE", plte)
        if has_transparency:
            png += chunk(b"tRNS", b"\x00")
        png += chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b"")
        out_path.write_bytes(png)
    else:
        (img if has_transparency else img.convert("RGB")).save(out_path, format="PNG", optimize=True)
    return len(unique_rgbs)


def extract_file(
    in_path: Path,
    out_path: Path,
    mode: str = "auto",
    max_colors: int | None = None,
    pad: int = 1,
    vga_6bit: bool = False,
) -> dict:
    raw = Image.open(in_path).convert("RGBA")
    detected_mode, bg_rgb = detect_mode_and_bg(raw)
    effective_mode = detected_mode if mode == "auto" else mode
    full_bleed = effective_mode == "background"

    if full_bleed:
        work = raw
        bbox = (0, 0, raw.width, raw.height)
        default_colors = 0
    else:
        work = remove_sprite_backdrop(raw, bg_rgb)
        bbox = work.getbbox()
        if not bbox:
            raise RuntimeError(f"No foreground sprite pixels found in {in_path}")
        default_colors = 32

    gx, gy = compute_edge_profiles(work, bbox)
    period_x, period_y, confidence = detect_native_period(work, gx, gy, bbox)

    if full_bleed:
        xlines = fit_elastic_grid_lines(gx, 0, raw.width, period_x, full_bleed=True)
        ylines = fit_elastic_grid_lines(gy, 0, raw.height, period_y, full_bleed=True)
    else:
        xlines = fit_elastic_grid_lines(
            gx, max(0, bbox[0] - int(period_x)), min(raw.width - 1, bbox[2] + int(period_x)), period_x, full_bleed=False
        )
        ylines = fit_elastic_grid_lines(
            gy, max(0, bbox[1] - int(period_y)), min(raw.height - 1, bbox[3] + int(period_y)), period_y, full_bleed=False
        )

    colors_cap = default_colors if max_colors is None else max_colors
    result_img = sample_native_cells(work, xlines, ylines, full_bleed=full_bleed, max_colors=colors_cap, pad=pad)
    if vga_6bit:
        rpx = result_img.load()
        for y in range(result_img.height):
            for x in range(result_img.width):
                r, g, b, a = rpx[x, y]
                if a > 128:
                    rpx[x, y] = (r & 0xFC, g & 0xFC, b & 0xFC, 255)
    unique_count = save_compact_png(result_img, out_path)

    return {
        "input": str(in_path),
        "output": str(out_path),
        "mode": effective_mode,
        "raw_size": f"{raw.width}x{raw.height}",
        "detected_block_px": round(0.5 * (period_x + period_y), 3),
        "period_x": period_x,
        "period_y": period_y,
        "dft_confidence": confidence,
        "native_size": f"{result_img.width}x{result_img.height}",
        "width": result_img.width,
        "height": result_img.height,
        "unique_colors": unique_count,
    }


def cmd_generate(args: argparse.Namespace) -> int:
    cli = shutil.which("gemini-api")
    if not cli:
        fallback = Path.home() / ".local" / "bin" / "gemini-api"
        if fallback.is_file() and os.access(fallback, os.X_OK):
            cli = str(fallback)
    if not cli:
        print("Error: 'gemini-api' CLI not found on PATH.", file=sys.stderr)
        return 1

    mode = args.mode
    if mode == "auto":
        low = args.prompt.lower()
        mode = "background" if any(w in low for w in ("background", "landscape", "scene", "wallpaper", "horizon", "valley")) else "sprite"

    if args.raw_prompt:
        full_prompt = args.prompt
    elif mode == "background":
        aspect = args.aspect_ratio or "16:9"
        args.aspect_ratio = aspect
        grid_note = f"{args.grid_hint} " if args.grid_hint else ""
        full_prompt = (
            f"Crisp 16-bit pixel art game background ({grid_note}full-bleed edge-to-edge scene): {args.prompt}. "
            "Strict uniform square pixel grid throughout, deliberate pixel clusters and dithering, "
            "limited retro palette, zero smooth gradients, zero painterly blur, zero anti-aliasing."
        )
    else:
        aspect = args.aspect_ratio or "1:1"
        args.aspect_ratio = aspect
        # Note: Nano Banana 2.1 typically draws at ~2x the hinted grid density on 1024x1024
        grid_note = f"{args.grid_hint} " if args.grid_hint else ""
        full_prompt = (
            f"Crisp {grid_note}16-bit pixel art game sprite: {args.prompt}, "
            "centered on a pure flat solid #FF00FF magenta background. "
            "Strict uniform square pixel grid, clean cel-shaded retro palette, "
            "zero anti-aliasing, zero smooth gradients, zero drop shadow, zero glow bleed."
        )

    out_path = Path(args.out).expanduser().resolve()
    if args.keep_raw:
        raw_path = Path(args.keep_raw).expanduser().resolve()
        raw_path.parent.mkdir(parents=True, exist_ok=True)
        cleanup_tmp = None
    else:
        tmp_fd, tmp_name = tempfile.mkstemp(suffix=".jpg", prefix="nb_raw_")
        os.close(tmp_fd)
        raw_path = Path(tmp_name)
        cleanup_tmp = raw_path

    try:
        cmd = [
            cli,
            "image",
            full_prompt,
            "-m",
            args.model,
            "--aspect-ratio",
            args.aspect_ratio or ("16:9" if mode == "background" else "1:1"),
            "--out",
            str(raw_path),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if res.returncode != 0:
            print(res.stderr or res.stdout, file=sys.stderr)
            return res.returncode

        info = extract_file(
            raw_path,
            out_path,
            mode=mode,
            max_colors=args.colors,
            pad=args.pad,
            vga_6bit=args.vga_6bit,
        )
        if args.json:
            print(json.dumps(info, indent=2))
        else:
            print(
                f"Saved {info['native_size']} {info['mode']} ({info['unique_colors']} colors, "
                f"{info['detected_block_px']}px blocks) -> {info['output']}"
            )
        return 0
    finally:
        if cleanup_tmp and cleanup_tmp.exists():
            cleanup_tmp.unlink()


def cmd_extract(args: argparse.Namespace) -> int:
    in_path = Path(args.input).expanduser().resolve()
    out_path = Path(args.out).expanduser().resolve() if args.out else in_path.with_name(f"{in_path.stem}_pixel.png")
    info = extract_file(
        in_path,
        out_path,
        mode=args.mode,
        max_colors=args.colors,
        pad=args.pad,
        vga_6bit=args.vga_6bit,
    )
    if args.json:
        print(json.dumps(info, indent=2))
    else:
        print(
            f"Extracted {info['native_size']} {info['mode']} ({info['unique_colors']} colors, "
            f"{info['detected_block_px']}px blocks) -> {info['output']}"
        )
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog="nb-pixel",
        description="Generate and extract ungarbled native-grid pixel art from Gemini Nano Banana 2.1.",
    )
    sub = p.add_subparsers(dest="subcommand", required=True)

    g = sub.add_parser("generate", help="Generate via gemini-api and extract true native pixel grid")
    g.add_argument("prompt", help="Description of the sprite or background scene")
    g.add_argument("-o", "--out", required=True, help="Output PNG path")
    g.add_argument("--mode", choices=["auto", "sprite", "background"], default="auto")
    g.add_argument("--grid-hint", default="", help="Optional grid hint (e.g. '24x24' -> yields ~45px native)")
    g.add_argument("--aspect-ratio", default="", help="Aspect ratio (default 1:1 for sprite, 16:9 for background)")
    g.add_argument("--colors", type=int, default=None, help="Max palette colors (default 32 sprite / 0=lossless background)")
    g.add_argument("--pad", type=int, default=1, help="Transparent border padding on sprites (default 1, use 0 for grounded sprites)")
    g.add_argument("--vga-6bit", action="store_true", help="Quantize RGB channels to 6-bit VGA DAC precision (channel & 0xFC)")
    g.add_argument("--model", default="gemini-nano-banana-2.1", help="Gemini image model")
    g.add_argument("--keep-raw", default="", help="Optional path to also save the raw high-res image")
    g.add_argument("--raw-prompt", action="store_true", help="Send prompt verbatim without pixel-art wrapper")
    g.add_argument("--json", action="store_true", help="Print JSON metadata")
    g.set_defaults(func=cmd_generate)

    e = sub.add_parser("extract", help="Extract native pixel grid from an existing high-res AI image")
    e.add_argument("input", help="Input raw PNG/JPEG path")
    e.add_argument("-o", "--out", default="", help="Output PNG path")
    e.add_argument("--mode", choices=["auto", "sprite", "background"], default="auto")
    e.add_argument("--colors", type=int, default=None, help="Max palette colors (default 32 sprite / 0=lossless background)")
    e.add_argument("--pad", type=int, default=1, help="Transparent border padding on sprites (default 1, use 0 for grounded sprites)")
    e.add_argument("--vga-6bit", action="store_true", help="Quantize RGB channels to 6-bit VGA DAC precision (channel & 0xFC)")
    e.add_argument("--json", action="store_true", help="Print JSON metadata")
    e.set_defaults(func=cmd_extract)

    return p


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
