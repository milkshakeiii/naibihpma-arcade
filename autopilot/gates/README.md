# Gates

One gate for each of the five things that make Henry stop playing (`../TASTE.md`). A demo isn't shown to him until `gates.py` exits 0 on its bot traces. Bots measure balance and pacing, never fun: passing means the demo is fit to judge, not that he'll like it.

| Deal-breaker | What the gate checks | Default bar |
|---|---|---|
| Too shallow | The idle bot loses. The random bot loses most games. Taking any one lever away from the good bot makes it clearly worse. The fresh players felt their own choices decided how it went (bots measure balance, not fun). | idle wins 0; random wins ≤ 30%; a lever's removal costs ≥ 15 points of win rate or ≥ 10% of score; `_player.choices_mattered` is true |
| Solved it | Every simple plan the controls allow is tried as its own fixed bot, and the best of them fails the later scenarios; an adapting bot clearly beats that best one. For build games, more than one build wins, and the best build changes between scenarios. | ≥ 2 fixed plans; the best wins ≤ 40% of later scenarios; adapting wins ≥ 25 points more; ≥ 2 winning builds |
| Grind | No long stretch without a real decision. Watching (a fight running, a plan playing out) has its own, longer limit. Few decisions in a situation already met three times. | ≤ 25 s between real decisions; ≤ 45 s of watching; ≤ 50% repeats |
| Slow start | The newcomer bot (which plays the guided minute as taught) makes its first real decision early, the core idea is happening within a minute, and at most three rules come first. | ≤ 20 s; ≤ 60 s; ≤ 3 rules |
| Unexplained or meaningless mechanics | Every mechanic shows up in play, switching it off changes how the good bot does or what it chooses, and a fresh player explained it back from what it saw. | shows ≥ once; ≥ 5 points of win rate, 3% of score, or 0.10 shift in choices; explained |

Thresholds are starting guesses. Tune them per game in `gates.json` (`"thresholds": {...}`), and tune the defaults when Henry's verdicts disagree with them: a demo that passed and that he called shallow means a bar is too low. Record why in `../VERDICTS.md`.

## What a game provides

1. **Headless bots** that play the game's real simulation (in Node for a JavaScript game, `cargo run --bin probe` for a Rust one) and write one trace per game. Name each bot in its trace header:
   - `idle`: does nothing
   - `random`: picks uniformly among legal choices
   - `good`: plays well with a sensible plan; run it again with each lever switched off (`levers_off`) and each mechanic switched off (`mechanics_off`)
   - `fixed-<plan>`: one plan, the same every scenario (one build, one order). Write one for every simple plan the controls allow (each speed, each build, straight at the goal), not the one you expect to lose: the gate holds the best of them to the bar. Quiet Survey passed with `cruise straight` while `flank straight`, which Henry found in minutes, won 0.48 of later games (2026-12-02). Include the set-once plans too, named `fixed-once-<plan>`: each control set at the start (or once the first minute is over) and never touched again. The gate fails when there is none. Selection passed with bots that kept the lamp on the herd, while Henry set the lamp once in Big Jaws, did nothing more, and won with 40 alive (2026-12-04). "Later scenarios" means every scenario after the guided one.
   - `adaptive`: reads what's coming and counters it
   - `newcomer`: plays the guided first minute as it teaches, then plays on
2. **`gates.json`** naming the levers, the mechanics and the later scenarios:
   ```json
   {"game": "echo-raid", "levers": ["decoy", "switch"], "mechanics": ["turret-aim", "gate-plate"],
    "later_scenarios": ["fortress-3", "fortress-4"], "build_game": false}
   ```
   A lever is a kind of decision the player makes. A mechanic is a rule the game applies that the player must notice. Switching one off must leave a playable game: the game code takes a set of switches for this.
3. **`explained.json`** from the fresh-player test (`../../.claude/skills/game-design/references/agent-briefs.md`): for each mechanic, whether the fresh player's account of the rules got it right, judged by comparing its answer with the concept page. `{"turret-aim": {"explained": true, "said": "towers shoot whoever's closest"}}` Add `_player` from their answers on waiting, keeping on and whether their choices decided it: `{"_player": {"choices_mattered": false, "said": "wins felt like they happened to me"}}`. Without it the gates report "not measured", and the demo isn't ready.

Then:
```
python3 -I autopilot/gates/gates.py <game>/traces --config <game>/gates.json --explained <game>/explained.json
```
Exit 0: every gate passed. 1: a gate failed (the table says which and what to do). 2: bad input. 3: nothing failed but something wasn't measured; the demo isn't ready.

## Trace format

JSON Lines, one file per game played, in a folder of `.jsonl` files. Times are seconds of play (ticks / 15). `trace.js` writes it from JavaScript.

```
{"type":"game","game":"echo-raid","bot":"adaptive","seed":3,"scenario":"fortress-2","levers_off":[],"mechanics_off":[]}
{"type":"rule","t":2.0,"name":"ghost-replays"}
{"type":"decision","t":4.5,"choice":"decoy-west","lever":"decoy","situation":"two-towers","forced":false}
{"type":"mechanic","t":6.0,"name":"turret-aim"}
{"type":"phase","t":20.0,"name":"watch","edge":"start"}
{"type":"phase","t":38.0,"name":"watch","edge":"end"}
{"type":"core","t":24.0}
{"type":"result","t":61.0,"outcome":"win","score":140,"build":"decoy+switch+shooter"}
```

- `decision`: a choice. `forced: true` when only one option made sense; forced choices don't count as real decisions. `situation` is a short key for the kind of moment, used to spot repeats.
- `rule`: the first time the player meets a rule. `core`: the moment the core idea is happening.
- `result.outcome` is `win`, `loss` or `timeout`. `build` names the build or role split, for the build checks.

## Tests

```
python3 -I -m pytest autopilot/gates
```
A healthy set of traces passes, and each kind of broken demo fails the gate meant to catch it.
