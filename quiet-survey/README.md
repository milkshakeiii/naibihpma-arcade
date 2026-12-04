# Quiet Survey

An autopilot game (`autopilot/QUEUE.md`), built on the signature model in Henry's astronomy game proposal: a survey ship takes rescue and delivery jobs in a star system where every burn and ping can be heard. One self-contained JavaScript page, published as a Claude artifact (slug in `ARTIFACT`). No soundtrack.

| File | What it is |
|---|---|
| `web-js/sim.js` | The simulation: integer-only and deterministic, with switches for each mechanic (`shadow`, `afterglow`, `search`, `deadline`) |
| `web-js/game.js` | The 400x300 indexed frame, sprites as text grids, the HUD, the guided first minute, shift cards, the feedback bar and the play log |
| `web-js/shell.js` | The page: integer scale on black (turned a quarter on an upright phone), latched input, the 15 FPS clock, sounds, saving through `autopilot/kit/store.js` |
| `bots/bots.js` | Headless bots (`idle`, `random`, `fixed`, `good`/`adaptive`, `newcomer`) that write gate traces |
| `gates.json`, `explained.json` | The gate config, and what two fresh players explained back |

```
python3 -I web-js/build.py           # index.html
node bots/bots.js                     # traces/ (ignored by git) and a summary per shift
python3 -I ../autopilot/gates/gates.py traces --config gates.json --explained explained.json
python3 -I tests/test_page.py         # guided minute by mouse, the note bar by keys, an upright phone by taps
python3 -I tests/snap.py <dir>        # screenshots at 3x
```
