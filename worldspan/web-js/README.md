# Worldspan in JavaScript (for phones)

The restart (one mortar on plain dirt) as one self-contained page that plays on a phone. It was made in a workspace where the WebAssembly target couldn't be installed, so the game was ported to JavaScript rather than compiled. `index.html` is the page: open it in any browser, or publish it as a Claude artifact.

## What's in it

- **The port** (`worldspan.src.js`): `../src` (sim, game, draw, fb, art) line for line, integer-only. With no page options it *is* the Rust build: `parity/run.sh` replays long event scripts on both and compares every checkpoint (frame, 1x/2x/3x presentation, cursor, sounds, feedback, state).
- **Page options**, set by `Worldspan.useArt` from `nb/nb_art.js` and all off for the Rust build:
  - **The frame takes the screen's shape** at an exact integer scale: a game pixel is about 1/235 of the screen's short side (5x on an upright iPhone, 4x sideways in the Claude app), 360 to 640 wide, so the frame fills the screen to within a pixel. The field follows the frame, and rotating mid-game keeps the game. On an upright phone the frame is drawn turned a quarter, pixel for pixel; turn the phone left to play.
  - **Touch play**: tap the ground to move the mortar, tap it or the arrow buttons (bottom right) to turn it. A finger doesn't hover, so the aim ring shows from where the finger last rested. The note bar sits at the top, clear of the phone keyboard, which types the note.
  - **Bigger buttons** (24 and 36 px) with 2-pixel-stroke icons.
  - **The nb-pixel mortar** in four facings (quarter turns) on one shared base: every base pixel is the same in every facing, and only the barrel changes (west mirrors east; the base is never mirrored). Each barrel is tilted for the lob, cannonballs leave its drawn mouth, and a shot's recoil moves only the barrel.
  - **An iron cannonball** in place of the disc.
  - **Feedback notes** (the note button) are saved to the artifact's own store when the page is published as one with a `db` capability; elsewhere they say NOT SAVED and are kept in the browser.
- **No soundtrack**: the album isn't in the repo. The game's sound effects play.

## Build and check

```
python3 -I build.py              # worldspan.js (the port with ../art embedded) and index.html
node tests/check_art.js          # quarter turns, one base for every facing, each facing's muzzle
parity/run.sh                    # the port against the Rust build (cargo and node)
python3 -I tests/test_page.py    # phones of several shapes and a desktop in headless Chromium (Python Playwright)
```

## The art (`nb/`)

Made with [`tools/nb-pixel`](../../tools/nb-pixel/) and Nano Banana 2.1.

| File | What it is |
|---|---|
| `generate.py` | The prompts and settings the source art came from (`mortar`, `ball`). Generation isn't repeatable: look at a new run before keeping it. Needs `GEMINI_API_KEY`; `gemini-api` here stands in for the CLI nb-pixel calls. |
| `mortar_sheet.png` | The five-facing mortar sheet (barrel up, up-right, right, down-right, down), the one kept of several. |
| `build_mortar.py` | Splits the sheet and makes `mortar_base.png` (the up view's body, its barrel removed and its opening closed with back rim and dark well) and the three barrels `cannon_n/e/s.png`. Seen from above, the sheet's up-right barrel is east tilted for the lob, its up barrel is north and its muzzle-facing-us barrel is south; the south muzzle's ring is relit so it reads as a mouth. Everything else is nb-pixel's own pixels. |
| `cannonball.png` | The first ball of a sheet of eight (10x10): standalone sprites come out too big, so small things are generated many to a sheet. |
| `pack.py` | Packs the sprites and page options into `nb_art.js`: the blue band onto the team-colour ramp, other colours onto palette indices from 64. |

Generating standalone barrels gave barrels as big as the tower, which is why the barrels come from the whole-mortar sheet.
