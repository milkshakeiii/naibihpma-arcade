# Selection

An autopilot game (`autopilot/QUEUE.md`), built on Henry's evolving-terrarium idea: a side-view tank where a grazing line and a stalking line both really evolve. You never touch a creature. Before each season you lay out the tank's floor, eight slots of plots (food under a lamp anyone can graze, which frosts over and grows nothing in a winter), pods (canes with hard pods only a big mouth cracks, which keep growing through the frost) and pools (water only long legs can stand in; the slots beside a pool stay green through a drought and rot in a flood, and every pool on the floor keeps a flood lower), changing at most three slots a season after a free first layout. Then the season runs with no input, and you watch who eats, who is caught, who starves cowering from a stalker, who drowns or freezes, and how the herd's size and legs shift. Each scenario is a forecast of four seasons (spring, winter, flood, drought, and stalker lines coming in from one side), and the goal is a number alive at the end. Every try of a level starts from the same herd and the same dice, so a layout can be compared with the last one. One self-contained JavaScript page; no soundtrack.

This is the "layout, then watch" rework Henry chose on 2026-12-04, after the lamp version (in git history) left him "just shine the light and that's it". Notes: `autopilot/concepts/2026-12-04-selection-layout.md`.

| File | What it is |
|---|---|
| `web-js/sim.js` | The simulation: integer-only and deterministic, with a switch for each mechanic (`wade`, `jaw`, `cold`, `inherit`, `reach` for pods, `water` for pools in a drought, `drink` for pools keeping a flood low; `hide` belongs to rocks and `reeds` to reeds in a pool, both in the simulation but off in this build). Pods are the `tall` kind (`T`) inside the simulation and the bots |
| `web-js/game.js` | The 400x300 indexed frame: the tank and its slots, the forecast, creatures drawn from their traits, the trait bars with each season's danger marked, the guided first scenario, the season and result cards, the feedback bar and the play log |
| `web-js/shell.js` | The page: integer scale on black (turned a quarter on an upright phone), latched input, the 15 FPS clock, sounds, saving through `autopilot/kit/store.js` |
| `bots/bots.js` | Headless bots (`idle`, `random`, a `fixed-once-<layout>` bot for each simple layout, `adaptive`, which looks two seasons ahead on a copy of the tank, `newcomer`) that write gate traces |
| `gates.json`, `explained.json` | The gate config, and what the fresh players explained back |

```
python3 -I web-js/build.py                      # index.html
node bots/bots.js --part=0/2 & node bots/bots.js --part=1/2 --keep   # traces/ (ignored by git), ~13 min; HORIZON=3 makes the adapting bot look further ahead
node bots/bots.js --scenarios=4 --keep          # replay one scenario's games after changing only it
python3 -I ../autopilot/gates/gates.py traces --config gates.json --explained explained.json
python3 -I tests/test_page.py                   # guided scenario by mouse, keys and the note bar, an upright phone by taps
python3 -I tests/snap.py <dir> [--phone]        # screenshots at 3x
```
