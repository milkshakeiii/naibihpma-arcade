# Worldspan

A real-time tower game in early-1990s DOS style, built up from nothing, one tower at a time.

**Where it stands:** a field of plain dirt and one tower, a stone mortar that lobs a slow disc straight ahead every 3 seconds. The disc arcs up, its shadow crosses the ground beneath it, and it comes down 120 px away in a burst of dust that leaves a dent for 10 seconds. There is no economy, no opponent and no win yet.

The earlier turn-based design (seven album factions, viaducts, Light Wells; `design/01-core-and-factions.md`) is v1, kept in history at commit `8176874`. The rework starts again from this mortar.

## Play it

```
cd web
./build.sh ~/Downloads/"Henry Solberg - Many Worlds - 2026 Car-Friendly Remasters.zip"
cd ../..
python3 -I .claude/skills/game-design/scripts/demo_server.py --dir worldspan/web/www --port 8768 --feedback worldspan/feedback.jsonl
```

Then open http://localhost:8768. The `worldspan` entry in `.claude/launch.json` starts the same server.
- `build.sh` needs the `wasm32-unknown-unknown` Rust target, and `ffmpeg` for the soundtrack. Without the zip the game runs silently.
- The soundtrack is all of *Many Worlds*, album after album, starting on a different album each visit. It starts with your first click or key.
- In-game feedback (F9: keep, change, drop, or a note) is appended to `worldspan/feedback.jsonl`.

## On a phone

[`web-js/`](web-js/) is this game in JavaScript, as one page that plays on a phone: the frame takes the screen's shape at an exact integer scale, taps move and turn the mortar, and the mortar and its cannonball are nb-pixel art (four facings on one shared base, the barrel tilted for the lob). With its page options off it matches this Rust build frame for frame. See [`web-js/README.md`](web-js/README.md).

## Controls

| Do | Mouse | Keys |
|---|---|---|
| Move the tower | left-click the ground | |
| Turn it an eighth clockwise | click the tower, or wheel down | Q |
| Turn it back | wheel up | Shift+Q |
| See where its disc will land | rest the pointer on it | |
| Pause | the button top right | Space |
| Feedback | the note button top right | F9 |
| Scanlines on or off | | F2 |

The game pauses when its tab is hidden.

## The mortar's numbers

All in `src/sim.rs`.

| | |
|---|---|
| Fires | every 45 ticks (3 s); the first disc 12 ticks after the start |
| Lands | 120 px beyond the muzzle, in one of eight facings |
| Flight | 75 ticks (5 s), rising 32 px above the line from muzzle to landing |
| Dent | lasts 150 ticks (10 s), thinning to a dither in its last third |

## How it's built

- **Rules** (`src/sim.rs`): integer-only and deterministic, stepped at 15 ticks a second. Orders (turn, move) wait for the start of the next tick, so the same orders on two machines give the same field. That is the groundwork for real-time play between two people. A disc's position is worked out from its time in the air alone, so no rounding error builds up.
- **Game** (`src/game.rs`): input, the clock, pause, sound cues, the feedback bar.
- **Drawing** (`src/draw.rs`): the dirt is painted once from a seed. Shadows darken the dirt by palette remapping, and the mortar's tube is drawn by code in its facing.
- **Art** (`art/`): the palette and sprite grids; see `art/ART.md`.
- **Screen**: a 640x360 indexed framebuffer, shown at the largest exact integer scale with scanlines (F2), a hardware pointer, and a 15 FPS clock (`src/fb.rs`, `web/www/main.js`).

`cargo test --release` runs the rules tests. `cargo run --release --bin snap -- out.ppm [ticks] [facing] [hover]` writes a 2x screenshot without a browser.
