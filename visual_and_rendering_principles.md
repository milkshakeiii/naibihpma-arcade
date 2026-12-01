# Visual, Rendering, & Simulation Principles

This document codifies the core technical and aesthetic principles shared across projects in this repository so that all rendering, level design, UI, and animation work remains strictly faithful to early-1990s DOS/VGA pixel art (inspired by classics such as *Cosmo's Cosmic Adventure*) while displaying cleanly on modern high-resolution monitors.

---

## 1. Native `400×300` Logical Canvas (4:3 Square-Pixel Grid)

- **Logical Resolution:** `400×300` pixels (`FB_W = 400`, `FB_H = 300`) — a crisp 4:3 square-pixel logical grid (typically split between an active playfield viewport and a classic beveled Apogee-style status/HUD panel along the bottom edge).
- **Integer Tile & Sprite Grids:** Tiles and grounded sprites use exact `1:1` integer pixel dimensions (e.g., `20×20` or `24×24`), with grounded character/creature feet planted strictly on the bottom-most row (`row = h - 1`, zero empty transparent rows underneath) and snapped directly to `tile_row * tile_size - sprite_h`.

---

## 2. Zero Sub-Pixel Interpolation

- **100% Integer Coordinates:** Every entity position (`px`, `py`), camera offset (`cam_x`, `cam_y`), projectile, particle, hitbox boundary, and Bresenham tether line uses integer (`i32`) coordinates snapped directly to the `400×300` pixel grid.
- **No Bilinear Filtering or Runtime Fractional Transforms:** Sprites are never rotated, scaled by fractional amounts, or bilinearly filtered at runtime.
- **No Alpha Blending:** The framebuffer stores raw palette indices rather than RGBA values. Shadows, glass enclosures, and dim overlays use classic DOS `2×2` Bayer checkerboard dithering (`Framebuffer::rect_dither`).
- **Pixel-Crisp Typography:** All text uses an `8×8` (`5×7` glyph body with `6px` kerning) bitmap arcade font rendered exclusively at integer pixel scales (`1×`, `2×`).

---

## 3. Exact Integer-Multiple Fullscreen Presentation

To prevent uneven `3px`/`4px` pixel widths and scrolling shimmer on modern flat-panel displays, the window never stretches the framebuffer by a fractional ratio:

1. **DPI-Aware Physical Query:** On startup, the window layer calls `SetProcessDPIAware()` so Windows reports true physical monitor pixels rather than virtualized DPI-scaled coordinates.
2. **Largest Integer Multiple (`N×`):** Each frame, `Framebuffer::integer_scale_for_viewport(cw, ch)` selects the largest integer scale factor $N \ge 1$ that fits inside the monitor:
   $$N = \max\!\left(1,\; \min\!\left(\left\lfloor \frac{W_{\text{screen}}}{400} \right\rfloor,\; \left\lfloor \frac{H_{\text{screen}}}{300} \right\rfloor\right)\right)$$

   | Monitor Resolution | Integer Scale `N` | Active Viewport | Physical Block per Logical Pixel |
   | :--- | :---: | :---: | :---: |
   | `800×600` | `2×` | `800×600` | `2×2` |
   | `1280×720` / `1366×768` | `2×` | `800×600` | `2×2` |
   | `1920×1080` (1080p) | `3×` | `1200×900` | `3×3` |
   | `1920×1200` / `2560×1440` (1440p) | `4×` | `1600×1200` | `4×4` |
   | `2560×1600` | `5×` | `2000×1500` | `5×5` |
   | `3840×2160` (4K UHD) | `7×` | `2800×2100` | `7×7` |

3. **`1:1` Device Blit Centered in Black CRT Bezel Borders:** `Framebuffer::present_integer_scaled` expands the `400×300` indexed canvas directly into a `(400·N) × (300·N)` RGB buffer and blits it `1:1` (`src_w == dst_w`, `src_h == dst_h`) centered on the screen, clearing any surrounding pillarbox/letterbox margins to pure black (`BLACKNESS`).

---

## 4. Toggleable Physical-Scale CRT Scanlines (`[F2]`)

- **Live Toggle (`[F2]`):** Players can toggle CRT scanlines on or off at any time with **`F2`**.
  - **When Enabled (Default):** For any integer scale $N \ge 2$, the top $N - 1$ physical sub-rows of each logical pixel render at `100%` VGA brightness while the bottom physical sub-row (`sub_y = N - 1`) darkens by ~22% with slight cool-blue phosphor persistence (`R·198/256`, `G·198/256`, `B·204/256`). Because scanlines are generated directly at the target integer scale $N$ rather than stretched afterward, every scanline across the entire monitor has identical thickness and zero Moiré banding.
  - **When Disabled (`[F2]`):** Every logical pixel renders as a solid, undivided $N \times N$ square block.

---

## 5. Authentic 64-Color 6-Bit VGA Hardware Palette

- **64-Entry Indexed LUT:** Every pixel in the logical `Framebuffer` holds an index in `0..63` (`0` = sprite transparency, `1` = `1px` dark hull outline).
- **18-Bit (`6-Bit-Per-Channel`) VGA DAC Quantization:** All palette RGB channels are masked with `& 0xFC` (64 discrete steps per channel), matching IBM VGA hardware DAC precision.
- **Moody Readability & Zero Flashing UI:**
  - Foreground sprites enforce a `1px` dark hull outline (index `1`) against recessed, darker twilight playfield backdrops so characters, terrain edges, and hazards remain unmistakable.
  - UI text, borders, and prompts **never strobe or flash**; hardware palette cycling is reserved solely for slow, atmospheric background ambience.

---

## 6. Discrete 15 FPS Cadence with 250 Hz Input Latching

- **15 FPS Simulation & Render Tick (`66.667 ms`):** All physics, AI, animations, camera steps, and frame blits advance in discrete `15 Hz` ticks, preserving the crisp, deliberate frame cadence of early-1990s DOS shareware games.
- **250 Hz Input Edge Polling (`4 ms`):** Between `15 FPS` ticks, the main loop polls keyboard state every `4 ms` and latches rising-edge presses (`InputState`) until the next tick fires, ensuring quick taps are never missed.

---

## 7. The Mouse Pointer Is the One Exception to 15 FPS

A pointer drawn into the framebuffer moves in `66.667 ms` jumps, and at that rate the mouse feels broken (first found playtesting Chuteworks, 2026-11-07). The fix is never a faster tick: everything else keeps the DOS cadence, and the pointer is special-cased the way DOS mouse drivers drew the cursor independently of the game.

- **Pixel-Art Hardware Cursor:** The pointer is an OS hardware cursor built from the game's own pointer sprite (reference implementation: `make_cursor` in `misenspace/src/main.rs` on the `chuteworks-prototype` branch):
  1. A `32bpp` top-down `CreateDIBSection` of `(w·N) × (h·N)`, each logical sprite pixel filled as an exact `N×N` block of its palette color (`& 0xFC` quantized). Index `0` gets alpha `0`, every other pixel alpha `255`; alpha here is only a 1-bit transparency mask, never blending.
  2. An all-zero monochrome `CreateBitmap` mask of the same size, padded to 16-bit rows.
  3. `CreateIconIndirect` with `fIcon = 0` and the hotspot at the pointer's tip (pixel `0,0` of the arrow sprite); both bitmaps are deleted afterwards.
- **Shown by the OS:** `WM_SETCURSOR` with `LOWORD(lparam) == HTCLIENT` sets the stored cursor and returns `1`; outside the client area Windows keeps its own cursor. The pointer is never also drawn into the framebuffer.
- **Rebuilt on Scale Change:** When the integer scale `N` changes (window moved to another monitor, resolution change), build a new cursor, swap it in, `SetCursor` it if the window is in the foreground, then `DestroyIcon` the old one, so the pointer's pixels always match the `N×N` blocks around it.
- **Polled with the Keyboard at 250 Hz:** Position (`GetCursorPos` + `ScreenToClient`) and buttons are read in the same `4 ms` loop, with press and release edges latched until the tick. Physical coordinates map to logical ones as `(p − viewport_offset) / N`, using the offset and `N` from the last present. `WM_MOUSEWHEEL` deltas accumulate in an atomic and drain on the tick. A drag that paints tiles walks every tile between successive samples so fast strokes leave no gaps.
- **Responses Stay Discrete:** Hover highlights, tooltips and clicks resolve on the next `15 FPS` frame; only the pointer itself tracks the hand.
- **Buttons as Well as Keys:** Anything the mouse can drive also gets an on-screen button (e.g., run/pause, restart and speed for playback), each with a keyboard shortcut.

---

## 8. Phone Shape: the Frame Takes the Screen's Shape

A fixed `400×300` (or `640×360`) frame scaled by whole numbers leaves a phone mostly black: an upright phone is about `9:19.5`, the Claude app's bars take part of it, and the next whole number up rarely fits, so the picture lands at `2×` or `3×` with wide margins and pixels too small for a finger. The phone shape keeps every rule that makes the look (whole-pixel blocks, indexed `& 0xFC` palette, `1px` outlines, `15 FPS`) and gives up only the fixed frame size. First built for Worldspan's phone page (`worldspan/web-js/`, 2026-12-01).

1. **Scale First, Then the Frame.** In true physical pixels, a game pixel is about `1/235` of the screen's short side, rounded to a whole number, and the frame is however many such pixels fit:
   $$N = \max\!\left(1,\; \operatorname{round}\!\left(\frac{\text{short side}}{235}\right)\right),\qquad f_w = \min\!\left(640,\; \left\lfloor \frac{\text{long side}}{N} \right\rfloor\right),\qquad f_h = \min\!\left(360,\; \left\lfloor \frac{\text{short side}}{N} \right\rfloor,\; f_w\right)$$
   `N` comes down by one while `f_w` is narrower than the game's widest UI (`360` for Worldspan's note bar). The frame then fills the screen to within `N − 1` physical pixels on each side. Physical pixels are CSS pixels × `devicePixelRatio`.

   | Screen | Physical pixels | `N` | Frame | Black left (long / short side, px) |
   | :--- | :---: | :---: | :---: | :---: |
   | iPhone 15, Claude app, upright | `1170×2130` | `5×` | `426×234`, turned | 0 / 0 |
   | iPhone 15, Claude app, sideways | `2532×1020` | `4×` | `633×255` | 0 / 0 |
   | iPhone 15, full screen, upright | `1179×2556` | `5×` | `511×235`, turned | 1 / 4 |
   | iPhone SE, upright | `750×1120` | `3×` | `373×250`, turned | 1 / 0 |
   | Pixel 8, upright | `1082×2402` | `5×` | `480×216`, turned | 2 / 2 |
   | iPad Air, upright | `1640×2360` | `6×` | `393×273`, turned | 2 / 2 |
   | Desktop 1920×1080 | `1920×1080` | `5×` | `384×216` | 0 / 0 |

2. **Always Landscape, Turned on an Upright Phone.** Games here are laid out wide, so the frame is never taller than wide. On a touch screen held upright, the expanded `(f_w·N) × (f_h·N)` image is turned a quarter clockwise as it is copied out, whole pixels only, so the frame's long side runs down the phone's long side; turning the phone left shows it upright. Whether or not the host app rotates with the phone, the player sees the same picture at the same `N`. Touches map back through the same turn: a physical point `(p_x, p_y)` in the turned image is logical `(⌊p_y / N⌋, ⌊(f_h·N − 1 − p_x) / N⌋)`. Scanlines are made before the turn, so they run along the frame's rows.
3. **The Field Follows the Frame.** The playfield is the frame. When the screen changes shape (a rotation, the app's bars, a browser window), the frame is re-fitted and the field resized in place: positions are world pixels, so nothing moves; pieces step inside the new edges; procedural ground is painted from a fixed `1024×1024` span (its pebbles and cracks placed in that span, its noise by world position), so a resize shows more or less of the same ground. Rotating mid-game keeps the game. While the phone keyboard is up, the page resizes under it; the frame is held still until typing ends.
4. **Touch Input.**
   - **No hover:** a tap first moves the pointer to where it lands, then presses, and that resting point stands in for hover (Worldspan's aim ring shows over the mortar last touched). After a button that acts on a piece (the turn arrows), the pointer rests on that piece; after any other button (pause, note), it rests nowhere, so no button looks hovered.
   - **Buttons for everything:** with no keyboard, every key action gets an on-screen button (Worldspan's turn arrows stand in for `Q`, `Shift+Q` and the wheel). Small buttons are `24px` with `10–11px` icons drawn in `2px` strokes, primary actions `36px`, and each takes taps `4px` beyond its edge. At `5×` on a `3×` phone one game pixel is about `1.7` points, so these are about `40` and `60` points across.
   - **Words for fingers:** on-screen help says "tap"; tooltips that only name keys aren't shown.
   - **Text:** a hidden native text box (`16px` so the phone doesn't zoom), focused from inside the tap that asks for text, brings up the phone's keyboard; the game keeps the text box's contents and draws them in its own font, in a bar near the top. Return (the form's submit) saves; a tap outside the bar goes back, since phones have no `Esc`.
   - **Detection:** touch mode starts when the device reports `pointer: coarse` or on the first touch; a mouse click on a non-touch device turns it back off.
5. **The Pointer and Scanlines.** Section 7's hardware cursor is built only for mice and is skipped when the frame is turned. Scanlines stay on by default; `F2` toggles them from a keyboard, and a phone build that wants the toggle needs an on-screen button (Worldspan's has none yet).
