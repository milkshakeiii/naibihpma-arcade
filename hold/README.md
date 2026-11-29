# Naibihpma Hold

**v1**, built from the five design documents in `design/`, plus a second scenario, **Starfall**, built from document 06. A Majesty-like village of amphibians in *The Enchanted Forest of Naibihpma*.

You're the Elder, a giant salamander too old to leave the pool under the Hall. You can't order anyone. You:
- post dew rewards
- set what each building keeps
- place buildings
- work the Ancient Magic

Newts, caecilians, tree frogs and fire salamanders run the economy by RockCollector's rules. Toads, axolotls, bullfrogs, goliath frogs and the Olm decide for themselves whether your rewards are worth the risk. The album plays as the soundtrack, in order; nothing in the game depends on hearing it.

Two scenarios, chosen on the title screen (MAP, or M):
- **The Hollow** (document 05): break Gorf's Hollow, far to the east.
- **Starfall** (document 06): stars fall at night. Keep twelve in the Star Pond from dusk to dawn, against the herons, crows and wisps that want them too.

The five-minute demo Henry played on 2026-11-27 is kept in `demo-v0/`.

## Play it

```
cd web
./build.sh ~/Downloads/"Henry Solberg - Many Worlds - 2026 Car-Friendly Remasters.zip"
cd ../..
python3 -I .claude/skills/game-design/scripts/demo_server.py --dir hold/web/www --port 8766 --feedback hold/feedback.jsonl
```

Then open http://localhost:8766. The `hold` entry in `.claude/launch.json` starts the same server.
- `build.sh` needs the `wasm32-unknown-unknown` Rust target, and `ffmpeg` for the soundtrack. Without the zip, the game runs silently.
- In-game feedback (F9: keep, change, drop, or a note) is appended to `hold/feedback.jsonl`.

## Controls (document 04)

The mouse works as in Majesty:
- Click things to select them.
- Click the panel's buttons.
- Right-click to back out.

Every button also has a key, its yellow letter.

| Do | Mouse | Keys |
|---|---|---|
| Select | click it | Tab / Shift+Tab |
| Scroll | pointer at a screen edge, or click the minimap | hold W A S D, or the arrows; Home centres the Hall |
| A reward (Attack, Guard, Fetch) | select the target, then REWARD or GUARD | R or G, then M / L (or + / -) for more or less, C to cancel |
| An Explore reward | EXPLORE, then click the place | X |
| Build | select the building it's built from, then BUILD, choose, click where | B, a number, arrows and Enter |
| Stock levels | STOCK on a building | T, then up/down, + / -, R to reset to the defaults |
| Auto-hatch on or off | HATCH | H |
| Transport route | ROUTE, then click the building to feed | O (N removes it) |
| Puddle (5 dew) | PUDDLE on the Hall, then click dry ground | U |
| The Ancient Magic | the wand icon | F4, then 1 to 5 |
| Heroes, folk, rewards, log | the screens icon | F5, F6, F7, F8 |
| Pause, fast | the icons | P or Space, F3 |
| The menu (restart, hints) | right-click or Esc with nothing selected | Esc |
| Scanlines | | F2 |
| Playtest feedback | | F9 |

The first minute is a guided start. It walks through:
1. a reward on the lone nest
2. watching Pip take it and Bufo ask for more
3. raising it
4. ordering the Ironcap Cave from the Chorus Log

## What v1 changed from the documents

The rules were ported to Rust with the enemies in, and tuned with scripted Elders (`src/bot.rs`, `cargo run --release --bin probe`). These numbers moved, all in `src/data.rs`:
- **Herons:**
  - 6 health, dexterity +2, a 1d4 beak, four to a nest, a new heron every 1,800 ticks.
  - They notice prey only within 6 squares, and hunt within 10 of their nest (Testario's skeletons hunted within 10 and looked 5).
  - Their call reaches 8 squares.
  - Raids are smaller (1 to 3 herons), and raiders fly home after two minutes.
- **Hold buildings** have about two and a half times document 02's health, and demolition difficulty 15. Small raids were flattening them in seconds.
- **Costs:** the Spawning Pool costs 150 dew and the Olm's Cave 120.
- **Snapping turtles** have 30 health and a +6 shell; Gorf's Hollow has 400 health.
- **Enemies stop at level 6.** In RockCollector every block teaches, which made the turtles unbeatable.
- **Wisps** drain a dew every 300 ticks.
- **Leeches** do a point of damage every 300 ticks a stack, and drop off slowly once out of the water.
- **Folk** run from any predator close by. Only an armed newt (level 5, with a shovel) or the Chorus Toad defends against raiders.
- **Heroes** weigh the odds round their target, counting the heroes already there, so company makes them braver. They flee at 1.5 times their nerve.
- **The start** places Toad Hall and the Chorus Log away from the lone nest, and the near nests further north and south.
- **The early pace,** after the first fresh-player test:
  - a fern gives 20 dew;
  - the Hall starts with 100;
  - mending by hand takes 20 ticks a point;
  - heroes look at a new reward at once, rather than finishing their stroll first.
- **Puddles** are dug by any newt, faster with a shovel, before it goes back to carrying.
- **Creatures that stop to work, fight or rest take a square of their own** (Henry, 2026-11-28). Moving through each other is fine.
- **Heroes going home leave a fifth of their purse above 30 dew** (Majesty's guild share), so late-game dew comes back to the Hall.
- **Slings hit buildings** for their dice, where RockCollector gave ranged weapons no demolition multiplier.
- **The start shows more,** after the second fresh-player test:
  - the cliffs north of the Hold start explored, so the guided start can show where caves go;
  - while you place a building, every place it fits is marked in green;
  - the build menu says what each building is for;
  - the event line sits at the top of the map;
  - nights are a step lighter.

With the scripted Elder, which never casts a spell or digs a puddle:
- **Wins:** on the last run of ten seeds, five won (between 40 and 75 minutes), four survived 75 minutes without finishing, and one lost at 26 minutes.
- **The usual stopping point** is the end: the turtles round the Hollow, and dew running short for the last rewards.

## Starfall (document 06)

Built to document 06's defaults, since its open choices weren't answered:
- the last night (the Lighting) wins
- twelve stars of any colour
- Gorf off the map
- both scenarios on the title screen
- no new enemy yet

What's in it:
- **Stars** fall at night (2, 4, 5, 6, 5, 4 on the first six nights, then 2 a night), a third of them into deep water, never within 12 squares of the Hold. Each is an orb, so the count is also the treasury.
- **Heroes fetch by habit:** toads go for a glowing star within 25 squares at night, and axolotls dive for a sunk one within 20. Newts carry stars within 12 squares of the Hold. Fetch rewards are for the rest. Only axolotls and the Olm can dive, and a Fetch on a sunk star gets "CAN'T DIVE" from everyone else.
- **Thieves:** herons swallow stars by day and keep them until killed. Crows take what's left lying at dawn and dusk to their roost, which comes back 10 minutes after it's destroyed. Wisps carry stars to their Gorf's Stone at night. A stone or roost holding stars glows through the dark, so you can find it.
- **The Lighting:** twelve in the Pond at dusk lights it. Every stone sends five wisps for the Pond; each that reaches it hangs there 20 seconds, then takes a star. Still twelve at dawn wins.
- **Weather:** clouds on night 3 hide where stars fall; rain at dawn on day 4 keeps herons and wisps home, and raids wait it out; a dry spell on day 5.
- **The guided start** teaches a Fetch reward, then a sunk star that only Xolo the axolotl will dive for, and raising a reward when Xolo wants more.

Where it differs from document 06:
- **No building keeps stars by default, the Star Pond included.** Stars stay in the Pond because nobody else asks for them. To spend one, raise another building's level for it, or turn hatching on at the Pond. Document 06 had the Pond keep 12, which would have made spending take two changes.
- **A Fetch reward on a star takes one hero.** A second taker would only have walked along.
- **Raiders fly home at dusk,** and a toad's star habit skips stars by a nest, so "at night the herons roost" holds.
- **A stone or roost that takes in a star is revealed,** so a reward can be put on it.
- **Xolo is steady, not bold,** so the guided start also teaches raising a reward.

Bugs found and fixed while building it (they affected the first scenario too):
- **Crows and wisps dropped what they'd just taken** as soon as they decided what to do next, so the crows' roost never filled. Enemies that finish taking something now keep it.
- **A walker could step into a building's footprint** next to a door and, deep inside, find every neighbouring square blocked, and stand there for the rest of the game. It now steps out first.

Fixes after the first fresh-player test, for both scenarios:
- a reward's "WANT MORE" says how much the cheapest hero wants: "3 WANT MORE (FROM 45)"
- the spell list says what each spell does
- the hero and folk lists have column headers
- the log's clock counts from the scenario's start
- a flag on a moving creature follows it as drawn
- the mode prompts at the foot of the map sit on a shaded bar
- "1 HERON IS RAIDING", "HATCHING AN AXOLOTL"

Starfall also gained a clock to dawn or dusk on its goal line, a note on the Star Pond's panel about what hatching spends, and stars named as stars throughout.

Dew and leeches, in both scenarios:
- **The bar shows the Hall's free dew,** what the Elder can spend. A building site sets its whole cost aside where it's built from until all of it is there, and newts on their way to fetch dew set theirs aside. The Hall's panel shows what's set aside ("30 DEW (20 SET ASIDE)"), and a refused reward, puddle or spell says so ("ONLY 10 DEW IS FREE. 20 IS SET ASIDE FOR SITES AND CARRIERS."). Puddles and spells now spend only free dew, as rewards always did.
- **Fixed: a site destroyed by raiders kept its dew set aside for the rest of the game.** It now gives it back.
- **Heroes clear leech pools near the Hold by habit:** a toad, at 2% each time it chooses, and a bullfrog near its pool, at 10%, with at most two at a pool. A pool now stands five to eight minutes rather than until a goliath frog comes.
- **A cleared pool keeps new ones away for 10 minutes,** as document 03 says. It was never set, so a new pool could appear within the minute. Document 03's goliath frogs filling pools for good isn't built yet.
- With these, the first scenario's ten seeds: eight won (36 to 74 minutes), two unfinished, none lost. Starfall: all ten won, at 26 to 50 minutes.

Making is now visible, in both scenarios. When a workshop finishes an item, the item's icon rises from the workshop's front, and a quiet tap plays if it's on screen. The first of each kind the Hold didn't start with is told in the log ("CINDER MADE THE HOLD'S FIRST IRON SPEAR."). Messages now say "AN" before a vowel ("BOUGHT AN IRON SPEAR"). None of this changes the rules.

With these fixes, the first scenario's ten seeds: six won (42 to 72 minutes), three unfinished at 75, one lost at 27.

Starfall with the scripted Elder (`cargo run --release --bin probe -- --starfall`):
- **Steady:** lit the Pond on all ten seeds, at 26 to 50 minutes, mostly 26 to 32 (after the leech changes; 20 to 44 before).
- **No rewards:** never won in 75 minutes.
- **Idle:** lost the Hall on two of five seeds.

## Files

| File | What it holds |
|---|---|
| `src/data.rs` | Every number: items, kinds, abilities, conditions, spots, buildings, spells |
| `src/terrain.rs` | The two 100 x 45 maps (the Hollow's marsh, and Starfall's Mere and heath): tiles, damp and dry, the curse, pathfinding, fog |
| `src/world/` | The rules: the world and its tick (`mod.rs`), the economy (`econ.rs`), combat and conditions (`fight.rs`), minds and tasks (`think.rs`), the marsh's dangers (`marsh.rs`), and the Elder's commands and rewards (`elder.rs`) |
| `src/game.rs` | The screen: panel, windows, keys, the guided start, hints, feedback, title and end |
| `src/art.rs` | The palette and every sprite and tile |
| `src/fb.rs` | The 400 x 300 indexed framebuffer, font, and integer-scale presentation with scanlines |
| `src/bot.rs` | Scripted Elders, and the balance tests |
| `src/bin/probe.rs` | `cargo run --release --bin probe [seed] [-v] [--starfall]` plays a scenario headless and prints how it went |
| `src/bin/snap.rs` | `cargo run --release --bin snap -- <scene> out.ppm [x,y]` writes a 2x screenshot; `sf-` scenes are Starfall's |
| `src/bin/play.rs` | `cargo run --release --bin play -- moves.txt out.ppm` replays a script of clicks, keys and waits, and writes the screen where it ends. The fresh-player tests used it. |
| `design/` | The five design documents v1 was built from, document 06 (a second scenario, not built), the Majesty research, and the economy simulation they were tuned with |
| `web/` | The WebAssembly exports, the page, and `main.js` (scaling, cursor, input, soundtrack, sound effects, feedback) |

`cargo test --release` runs:
- the terrain checks
- the guided start, played with the mouse and keys
- a pass over every key and button
- a Fetch reward on something lying out is paid to the hero who brings it home (fixed 2026-11-28: it used to refund itself on pickup)
- snakes keep coming after the crows' roost falls (fixed 2026-11-28: they used to stop)
- the balance gate: a steady Elder keeps the Hall for 30 minutes on at least four of five seeds
- Starfall: its map reaches every lair; its guided start plays with the mouse; a steady Elder lights the Pond within an hour on at least four of five seeds, and one who posts no rewards doesn't
