# `nb-pixel` — Native-Grid Pixel Art Generator & Extractor

`nb-pixel` generates and extracts clean, ungarbled pixel-art sprites and full-bleed backgrounds from **Gemini Nano Banana 2.1** (`gemini-nano-banana-2.1`).

## Why Native-Grid Extraction?

Higher-resolution image models (`1024×1024` / `1376×768` minimum output) fail when you naively downscale them to a fixed target size like `24×24`: Nano Banana 2.1 actually renders crisp pixel blocks on its own internal sub-grid (typically `~2×` finer than a prompt hint). Resampling a `41×32` native sprite into `24×24` breaks continuous `1px` outlines into scattered holes.

Instead of forcing an arbitrary output size, `nb-pixel` recovers the **exact native grid** the model actually drew:

1. **Auto Mode Detection (`sprite` vs. `background`):** Clusters perimeter pixels to distinguish solid-backdrop sprites (`#FF00FF` chroma key → cropped `1-bit` alpha PNG) from full-bleed edge-to-edge scenes.
2. **Chromatic-Safe Backdrop Keying:** Flood-fills from the outer border, keys enclosed pure-chroma holes (such as coiled tails or wing loops) without touching interior violet/ruby/emerald sprite colors, and despills `1px` JPEG `4:2:0` boundary bleed.
3. **Rayleigh-Adaptive DFT Comb + Elastic DP Grid Lock:** Measures constant-color and dark-outline run-length quantums, sweeps a frequency-proportional 1D high-pass DFT comb to lock onto sub-pixel block periods (down to `2.0px`), and fits grid lines with dynamic programming.
4. **Core-Cell Sampling & JPEG De-Jitter:** Samples the interior `56%` core of each cell, collapses `L1 ≤ 9` JPEG sub-block drift along flat runs, and writes minimal lossless indexed PNGs (`PLTE` + `tRNS`).

## Requirements & Setup

- Python 3.10+ with `Pillow` (`pip install Pillow`)
- [`gemini-api`](https://github.com/google-gemini/gemini-api-cli) CLI on `PATH` with `GEMINI_API_KEY` set (only needed for `nb-pixel generate`; `nb-pixel extract` works offline on any image)

Install onto your local `PATH` via symlink:

```bash
chmod +x /Users/henry/Documents/github/naibihpma-arcade/tools/nb-pixel/nb_pixel.py
ln -sf /Users/henry/Documents/github/naibihpma-arcade/tools/nb-pixel/nb_pixel.py ~/.local/bin/nb-pixel
```

## Usage

### Generate a Sprite (`1-bit` transparent PNG)

```bash
nb-pixel generate \
  "cute fierce chromatic dragon facing right, ruby crest, sapphire wings, emerald tail, 1-pixel dark outline" \
  --grid-hint 24x24 \
  -o dragon.png
```

For grounded DOS/VGA sprites (`AGENTS.md` conventions: zero bottom padding + 6-bit DAC `channel & 0xFC` + 64-color cap):

```bash
nb-pixel generate \
  "grounded amphibian knight standing in profile, 1px dark outline" \
  --grid-hint 24x24 \
  --pad 0 \
  --colors 64 \
  --vga-6bit \
  -o knight.png
```

### Generate a Full-Bleed Widescreen Background

```bash
nb-pixel generate \
  "enchanted high-fantasy mountain valley at sunset with cliffside citadel and waterfall" \
  --mode background \
  -o valley_bg.png
```

### Extract Native Grid from an Existing Raw Image

```bash
nb-pixel extract raw_render.png -o clean_pixel.png --json
```

## Nano Banana 2.1 Grid-Hint Cheat Sheet (`1K` Tier)

| Prompt `--grid-hint` | Aspect | Typical Native Block | Typical Extracted Resolution |
| :--- | :--- | :--- | :--- |
| `8x8` | `1:1` | `~51.2 px` (`1024 / 20`) | `~16×16` sprite |
| `24x24` | `1:1` | `~20.5 px` (`1024 / 50`) | `~32×36` – `41×32` sprite |
| `48x48` | `1:1` | `~10.2 px` (`1024 / 100`) | `~92×52` sprite |
| `96x96` | `1:1` | `~5.12 px` (`1024 / 200`) | `~180×158` sprite |
| `200x200` | `1:1` | `~2.13 px` (`1024 / 480`) | `~475×339` detailed sprite |
| *(background)* | `16:9` | `~2.87 px` (`1376 / 480`) | `480×268` widescreen scene |
