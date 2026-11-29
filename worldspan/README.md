# Worldspan

**v1**, built from `design/01-core-and-factions.md`. A PvP tower-building strategy game inspired by *NetStorm: Islands at War*, with one faction for each album of *Many Worlds*.

The seven worlds have broken apart, and their pieces drift in the Between. You hold a home island from one world. You:
- lay viaducts from a rack of random bridge pieces;
- Tap the Light Wells;
- build towers that shoot each other directly;
- break the rival's Core.

There are no walking units. Both players plan with the clock stopped, then watch five seconds of fighting. The album of your faction plays as the soundtrack, in order. Nothing in the game depends on hearing it.

## Play it

```
cd web
./build.sh ~/Downloads/"Henry Solberg - Many Worlds - 2026 Car-Friendly Remasters.zip"
cd ../..
python3 -I .claude/skills/game-design/scripts/demo_server.py --dir worldspan/web/www --port 8768 --feedback worldspan/feedback.jsonl
```

Then open http://localhost:8768. The `worldspan` entry in `.claude/launch.json` starts the same server.
- `build.sh` needs the `wasm32-unknown-unknown` Rust target, and `ffmpeg` for the soundtrack. Without the zip, the game runs silently.
- In-game feedback (F9: keep, change, drop, or a note) is appended to `worldspan/feedback.jsonl`.

On the title screen:
- Pick your faction (the cards) and your rival (the row of emblems).
- Pick **vs a rival** (the bot) or **two players** (hot seat: each plans in turn behind a hand-over screen).
- Pick whether the guided first minute is on.

## Controls

| Do | Mouse | Keys |
|---|---|---|
| Pick a bridge piece | click a rack slot (bottom left) | 1 to 4 |
| Pick a piece to build | click it in the bottom bar | 5 6 7 8 9 0 - in roster order; T Tap, Y Relay |
| Place | left-click on the map | |
| Turn the piece, or its facing | right-click, or the mouse wheel | R |
| Salvage your own piece | the recycle button, then click it | X |
| Undo the last planned order | the `<` button | Backspace or U |
| End the turn and watch the round | the play button | Space or Enter |
| Watch the last round again | the replay button | Z |
| Slower, faster, pause | the snail and the double arrow; play pauses during a round | `,` `.` Esc |
| Scroll | drag with the middle button, or point at the screen's edge, or click the minimap | W A S D or the arrows; Home centres your Core |
| The Chronicle advances an Age | the sunrise button | G |
| The Lost Wing turns a corridor piece | the turn button, then click the piece | C |
| A credit for Next Game | click it with nothing picked | |
| Scanlines | | F2 |
| Feedback | the speech bubble | F9 |

Hover anything for its name and numbers, given as icons:
- the heart is health;
- the shape icon is how it attacks, with its damage;
- the arrow is reach;
- the gold drop is Light.

While a piece is picked:
- dots show where your fields allow it;
- a ghost shows its reach;
- a red outline marks the first thing a Line gun would hit;
- red means it can't go there, and the word says why.

## What's in v1

**Everything in document 01**, simulated in `src/sim` with integer arithmetic, so a round replays exactly:
- the rack (cracked and hardened pieces);
- span, crumbling and falling;
- Light pulses and build streams;
- Sources, fields and tiers;
- the seven attack shapes;
- explosions, salvage, sight, hidden pieces and charting;
- all seven factions with their signature rules.

**Each faction's world:**
- Forms: alignment and mirrors
- Tomorrow Electric: the Grid, shuttle cables, the Express and the Museum's brass copies
- Marsh: growth, venom, regrowing Bastions, Bewitch and Gorf's Croak
- Cartographers: charting, Moonlets and 'Oumuamua
- Chronicle: Ages, Myth stones and Posthistory rendering
- Radiants: stacking auras, the Maser and Antimatter
- Lost Wing: hiding, levels, Wrong Turns, clocks, fog, Next Game and turning corridors

**The rest:**
- **Art:** pixel art for every piece, Age and Level in `art/*.txt` (see `art/ART.md`), drawn by three art subagents and checked by `art/preview.py`. The void, islands, viaducts and effects are painted by code.
- **Screen:** a 640x360 framebuffer at exact integer scale (3x on 1080p, 4x on 1440p), with scanlines on F2, the hardware pointer, and the indexed palette at VGA precision (`AGENTS.md`, with the larger resolution you asked for).
- **Interface:** mostly icons, with numbers and a few words. The two Cores' health sits at the top. The minimap is at the bottom right.
- **Teaching:** a guided first minute: Tap your Well, end the turn, lay a bridge, build a gun, end the turn, then the goal.
- **Opponents:** a steady bot, and hot-seat play for two people. **There's no network play yet.**
- **Sound:** quiet sound effects in your world's timbre: glass bells for the Forms, zaps for Electric, plucks for the Marsh, and so on.

## How v1 differs from document 01

**Rules changed while building:**
- **Guns see as far as they shoot.** With every piece seeing 8 tiles, guns longer than 8 tiles could never see their targets. Hidden pieces and Nebular cover still hide beyond 6 tiles.
- **Both Cores are always visible.** Your own span also lets you see 2 tiles around it, so an islet you join is seen.
- **The map is 92 by 56 tiles**, and the Cores are 71 tiles apart. The first fresh player went 21 turns without meeting the rival on a 112 by 64 map.
- **The rack refills two slots after each round**, not one.
- **A Tap sends a pulse every 50 ticks** (3.3 seconds), not every 5 seconds.
- **Wells rise every 12 rounds** (one game minute), not every 36. With the document's pace, every Well ran dry around round 60 to 100 and games stalled.
- **Taps and Relays need only the span, not a field.** Otherwise Light beyond your fields would be unreachable early on.
- **A Croak's sound grows too.** A young Croak (under 70% grown) only cracks hardened tiles; a grown one also breaks cracked ones.

**Pieces and placement:**
- **The far end of a Shuttle cable must stand on an islet** within 10 tiles of an unlinked Pylon. Its own stream crosses the cable once it's strung.
- **Your Core is a Source and a Junction** (Electric pieces near it have power), and it collects Light. It earns nothing by itself.
- **The Moonlet is placed by clicking one of your tall pieces.**
- **Starting Light is 900.**
- **Salvaging a site** (a piece whose stream hasn't arrived) gives all its Light back.

**Not built yet:**
- **The Forms' closed Delta polygon** (twice the repair inside it).
- **Network play.** Two people can play hot seat on one screen. Each plans behind a hand-over screen, but the fight is shown with both sides' sight, so hidden pieces are seen during the fight.
- **Maps.** Each game draws a new symmetric map from a seed; there are no hand-made maps.

**Tuned by bot matches** (`src/data.rs`):

| What | Document | Now |
|---|---|---|
| Probe Needle | range 7, damage 9 | range 8, damage 12 |
| Survey Dish | 350 Light | 250 |
| Long Baseline Array | 1600 Light, every 4 s | every 3 s |
| Beacon | 400 Light | 350 |
| Vesta Block | 600 Light | 500 |
| Spitter Toad | range 16, damage 15, 400 Light | range 14, damage 12, 450 |
| Venom | 4 a second | 3 a second |
| Bark Bastion | 1600 HP | 1300 |
| Ultraviolet | radius 5, 5 a second | radius 6, 7 a second |
| Solar flare | 40 | 60 |
| Maser | +2/s every 5 s, up to 16 | +2/s every 4 s, up to 20 |
| Sling Pit | 300 Light | 250 |
| The Ages | 800, 1400, 2000, 2600 | 700, 1300, 1800, 2400 |
| Spitter Toad reload | 3 s | 3.5 s |
| Antimatter | 1500 Light | 1200 |
| Ultraviolet | 250 Light | 200 |
| Maser | 1000 Light | 850 |
| Long Baseline Array | (above) | 1200 Light |
| 'Oumuamua Launcher | 1000 Light | 800 |
| Tesla Coil | 700 Light | 600 |
| Starbridge | 1400 Light | 1200 |

## Stakes and signals

The scripted players are in `src/bot.rs`; run them with `cargo run --release --bin probe`. The **steady** bot:
1. Taps every Well it reaches.
2. Lays one piece toward the nearest Well and one toward the rival's Core.
3. Plants Sources toward the front.
4. Builds guns there, aimed at the nearest enemy.
5. Near the rival's Core, it sieges. It saves for its heaviest gun, raises fields in the Core's rows and columns, and lines Line guns up on them.

| Test (200 rounds, all seven factions, 4 seeds) | Result |
|---|---|
| Steady vs idle | steady won 28 of 28, mostly in 40 to 60 rounds |
| Steady vs random | steady won 23 of 28; 5 unfinished; random never won |
| Random vs idle (3 seeds) | 0 wins, 21 unfinished: random play can't win |

**Levers.** Steady vs steady, mirror matches, 4 seeds, so 28 games each. The left bot (player 0) has one lever taken away (`--without0`). The baseline is 10 wins to 17: the bot does better in player 1's seat (below).

| Without | Left wins / right wins | So |
|---|---|---|
| facing (guns face at random) | 6 / 19 | facing matters |
| Sources (tier 1 only) | 0 / 5, 23 unfinished | can't siege a Core |
| expansion (home Well only) | 0 / 25 | Light decides |
| walls | 12 / 15 | **doesn't matter for the bot** |
| spacing (packs guns) | 10 / 17 | **doesn't matter for the bot** |
| signature (never uses its faction's special) | 10 / 16 | **doesn't matter for the bot** |
| patience (lays cracked pieces at once) | 16 / 10 | **eager laying does slightly better** |

The bot uses walls, spacing and each faction's special by simple rules. Walls, for instance, go two tiles in front of its most exposed gun. Whether these levers matter in a person's hands is for playtesting; if they don't, they should be made to matter or cut. Laying cracked pieces at once costs a bot little, because towers never shoot bridges and bots seldom cut them. That's the clearest candidate for change: cracked tiles could crumble faster, or explosions could reach farther.

**Factions**, by the steady bot against each other (`probe --matrix --seeds 3`), out of 36 games each:

| Faction | Won |
|---|---|
| Marsh | 26 |
| Chronicle | 21 |
| Radiants | 20 |
| Lost Wing | 19 |
| Electric | 16 |
| Cartographers | 12 |
| Forms | 10 |

These numbers measure the bot's skill with each faction as much as the factions themselves.
- **Player 1 leans ahead:** 90 games to 54 here, and 38 to 28 over ten seeds of mirror matches. That's the bot's seat against a person, so the bot plays with a slight edge. I haven't found the cause; it isn't tie-breaking in the bot's choices.
- **Game length:** mirror matches last about 60 rounds, about five game minutes of fighting, plus planning time.

## Tools

- `cargo run --release --bin probe -- [--a F --b F] [--style0/1 steady|random|idle] [--without0 LEVER] [--seeds N] [--rounds N] [-v] [--matrix] [--dump=ROUND]`
- `cargo run --release --bin snap -- title|start|mid|fight|end|tool out.ppm [a,b] [rounds]`: a screenshot of a scripted scene.
- `cargo run --release --bin play -- script.txt`: play from a script of clicks, keys and waits, with screenshots (see the file's header). Used for fresh-player tests.
- `python3 -I art/preview.py art/forms.txt out.png`: check a sprite file and render it.
- `cargo test --release`: the rules, the guided minute played with the mouse for all seven factions, keys-only play, and feedback.

**Pitfall:** `cargo test` doesn't rebuild `target/release/probe`. Run `cargo build --release` before comparing probe runs.
