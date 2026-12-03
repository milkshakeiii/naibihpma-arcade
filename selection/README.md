# Selection

An autopilot game (`autopilot/QUEUE.md`), built on Henry's evolving-terrarium idea: a side-view tank where a grazing line and a stalking line both really evolve. You never touch a creature. You move the lamp (where food grows, and where stalkers can see), set its beam (wide and dim, or narrow and bright), and raise or lower the water (where long legs can stand and stalkers can't follow). Five scenarios, each a pressure the line has to live through: first light, small-jawed stalkers, winter, a flood, big jaws. One self-contained JavaScript page; no soundtrack.

| File | What it is |
|---|---|
| `web-js/sim.js` | The simulation: integer-only and deterministic, with a switch for each mechanic (`sight`, `refuge`, `jaw`, `cold`, `inherit`) |
| `web-js/game.js` | The 400x300 indexed frame: the tank, creatures drawn from their traits, the trait bars, the guided first minute, cards, the feedback bar and the play log |
| `web-js/shell.js` | The page: integer scale on black (turned a quarter on an upright phone), latched input, the 15 FPS clock, sounds, saving through `autopilot/kit/store.js` |
| `bots/bots.js` | Headless bots (`idle`, `random`, six `fixed-*` plans, `good`/`adaptive`, `newcomer`) that write gate traces |
| `gates.json`, `explained.json` | The gate config, and what the fresh players explained back |

```
python3 -I web-js/build.py            # index.html
node bots/bots.js                      # traces/ (ignored by git) and a summary per scenario
python3 -I ../autopilot/gates/gates.py traces --config gates.json --explained explained.json
python3 -I tests/test_page.py          # guided minute by mouse, keys and the note bar, an upright phone by taps
python3 -I tests/snap.py <dir> [--phone]   # screenshots at 3x
```
