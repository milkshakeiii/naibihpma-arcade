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
| Pick a piece to build | click it in the bottom bar | E R T Y U I O P for your faction's pieces, F the Tap, G the Relay; each card shows its key, and the same key puts it down |
| Place | left-click on the map | |
| Turn the piece, or its facing | the mouse wheel | Q |
| Put it down (cancel) | right-click | Esc |
| Salvage your own piece | the recycle button, then click it | X |
| Undo the last planned order | the `<` button | Backspace |
| End the turn and watch the round | the play button | Space or Enter |
| Watch the last round again | the replay button | Z |
| Slower, faster, pause | the snail and the double arrow; play pauses during a round | `,` `.` Esc |
| Scroll | drag with the middle button, or point at the screen's edge, or click the minimap | hold W A S D or the arrows; Home centres your Core |
| The Chronicle advances an Age | the sunrise button | H |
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
- **Light and build streams travel 7.5 tiles a second**, not 5. The third fresh player waited three or four rounds for pieces at the front.
- **Wells rise every 12 rounds** (one game minute), not every 36. With the document's pace, every Well ran dry around round 60 to 100 and games stalled.
- **Sources, Taps and Relays need only the span, not a field.** The second fresh player could never extend their fields, because a Source had to stand inside one, so they never reached an islet. Higher tiers still need fields overlapping.
- **Beacons and the Cartographers' Core chart what they see**, as well as Survey Dishes. With Dishes alone, the Arrays seldom had a target.
- **Rack pieces harden in two rounds**, not four (one for the Marsh).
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
| Epsilon | damage 6 | 8 |
| Gamma | particle damage 60 | 70 |
| Tesla Coil | 700 Light | 600 |
| Starbridge | 1400 Light | 1200 |
| Spitter Toad | range 16, damage 15, every 3 s, 400 Light | range 14, damage 12, every 3.5 s, 450 |
| Venom | 4 a second | 3 a second |
| Bark Bastion | 1600 HP | 1300 |
| Probe Needle | range 7, damage 9 | range 8, damage 12 |
| Survey Dish | 350 Light | 250 |
| Beacon | 400 Light | 350 |
| Vesta Block | 600 Light | 500 |
| 'Oumuamua Launcher | 1000 Light | 800 |
| Long Baseline Array | 1600 Light, every 4 s | 1100, every 3 s |
| Hearth | (no cost given) | 450 Light |
| Sling Pit | 300 Light, every 3 s, damage 10 / 25 / 40 / 55 / 65 | 300, every 4 s, damage 8 / 20 / 32 / 44 / 54 |
| The Ages | 800, 1400, 2000, 2600 Light; 30 s each | 1000, 1600, 2200, 2800; 45 s each |
| Ultraviolet | radius 5, 5 a second, 250 Light | radius 6, 9 a second, 200 |
| Solar flare | 40 | 60 |
| Maser | range 22, +2/s every 5 s up to 16, 1000 Light | range 26, +2/s every 4 s up to 20, 850 |
| Antimatter | 1500 Light | 1200 |

## Stakes and signals

The scripted players are in `src/bot.rs`; run them with `cargo run --release --bin probe`. The **steady** bot:
1. Taps every Well it reaches.
2. Lays one piece toward the nearest Well and one toward the rival's Core.
3. Plants Sources toward the front.
4. Builds guns there, aimed at the nearest enemy.
5. Near the rival's Core, it sieges. It saves for its heaviest gun, raises fields in the Core's rows and columns, and lines Line guns up on them.

| Test (200 rounds, all seven factions, 4 seeds) | Result |
|---|---|
| Steady vs idle | steady won 27 of 28; 1 unfinished |
| Steady vs random | steady won 27 of 28; 1 unfinished; random never won |
| Random vs idle (3 seeds) | 0 wins, 21 unfinished: random play can't win |

**Levers.** Steady vs steady, mirror matches, 4 seeds, so 28 games each. The left bot (player 0) has one lever taken away (`--without0`). The baseline is 18 wins to 9.

| Without | Left wins / right wins | So |
|---|---|---|
| facing (guns face at random) | 10 / 14 | facing matters |
| signature (never uses its faction's special) | 13 / 15 | the specials matter |
| walls (shields its most exposed gun) | 16 / 11 | walls matter a little |
| Sources (tier 1 only) | 0 / 3, 25 unfinished | can't siege a Core |
| expansion (home Well only) | 0 / 25 | Light decides |
| spacing (packs guns) | 19 / 9 | **doesn't matter for the bot** |
| patience (lays cracked pieces at once, even near enemy guns) | 21 / 5 | **laying at once does better** |

**Patience.** The steady bot waits for hardened pieces only near enemy guns, and laying at once still beats that.
- **Why:** towers never shoot bridges, so a cracked tile only breaks to an explosion beside it, to salvage, to a Croak or to a rogue body. Speed wins.
- **Tried:** letting lob impacts break cracked tiles. It handed the lobbing factions the game (the Chronicle won 35 of 36), so it's out.
- **For your playtest:** this is the clearest lever to look at.

**Spacing.** Packing guns doesn't hurt the bot measurably. Chain explosions do happen, but the bot rarely loses a packed cluster at once.

**Factions**, by the steady bot against each other (`probe --matrix --seeds 3`), out of 36 games each:

| Faction | Won |
|---|---|
| Chronicle | 25 |
| Marsh | 25 |
| Electric | 20 |
| Lost Wing | 18 |
| Cartographers | 15 |
| Forms | 10 |
| Radiants | 7 |

These numbers measure the bot's skill with each faction as much as the factions themselves. One small change moves a faction by 5 to 10 wins: the Radiants went from 14 to 7 when streams got faster. Treat them as a rough order, not a verdict.
- **Seats:** player 0 won 79 games and player 1 won 61, and 7 were unfinished.
- **Game length:** mirror matches last 46 to 88 rounds, about four to seven game minutes of fighting, plus planning time.

## Fresh-player tests

Three fresh agents played from the title screen with the headless `play` tool, using only the in-game teaching.
1. **The first** met no rival in 21 turns and couldn't read the cards. This led to the smaller map, faster rack and Taps, Cores always visible, sight around your span, tooltips, highlighted islets and drawn streams.
2. **The second** played 47 rounds as the Chronicle and could never extend its fields. It also found a dozen interface slips. This led to Sources anywhere on your span, refusal reasons shown all the time, thinner cliffs, the cut-off alert, Wells announcing when they run dry, a guided bridge step that waits for an islet, title tooltips and the top bar fixes.

## Tools

- `cargo run --release --bin probe -- [--a F --b F] [--style0/1 steady|random|idle] [--without0 LEVER] [--seeds N] [--rounds N] [-v] [--matrix] [--dump=ROUND]`
- `cargo run --release --bin snap -- title|start|mid|fight|end|tool out.ppm [a,b] [rounds]`: a screenshot of a scripted scene.
- `cargo run --release --bin play -- script.txt`: play from a script of clicks, keys and waits, with screenshots (see the file's header). Used for fresh-player tests.
- `python3 -I art/preview.py art/forms.txt out.png`: check a sprite file and render it.
- `cargo test --release`: the rules, the guided minute played with the mouse for all seven factions, keys-only play, and feedback.

**Pitfall:** `cargo test` doesn't rebuild `target/release/probe`. Run `cargo build --release` before comparing probe runs.
3. **The third** played the Radiants and won on round 54. From the game alone, it stated the goal and the rules correctly: Taps, bridges, fields and tiers, Line guns, cut-offs, salvage. It named the decisions that changed the game: a Maser lined up on the Core, a northern flank of Solars, home defence. It also found:
   - the first 20 rounds were slow;
   - losses and Core damage it never saw happen;
   - a Line gun silently blocked by its own pieces;
   - the Core's rows were hard to find;
   - the dry-Well notice covered placement reasons.

   This led to:
   - faster streams;
   - red loss markers each turn, and each Core's loss shown under its bar;
   - a "Z" over idle Line guns;
   - guide lines along the rival Core's rows and columns while a Line gun is picked;
   - news at the top of the screen;
   - longer-lasting shot effects;
   - labels on the end screen.

   This third round of fixes hasn't been tested by a fresh player yet.

