# Marshworks of Naibihpma

A sim city of amphibians and monsters in a river marsh of the Enchanted Forest of Naibihpma, styled after 1600s Ming China. It mashes up Naibihpma Hold (Majesty-like indirect control) and Monster Workshop (the sokoban economy).

You're the old salamander magistrate. You never give orders. You:
- lay out the whole town on bare land
- recruit folk at the Gathering Hall
- choose what workshops make, or leave it to the town
- tell the market what to sell
- post purses on jobs

The creatures run Monster Workshop's whole economy themselves:
- They gather raw goods and push them tile by tile, slowed by weight. A good no push can move is carried.
- They fill pads, hang tools, craft with real quality, quantity and skill learning, and clear output mats.
- They build every building by pushing its materials onto its plan.

**How a game goes.**
- A decree from the Court opens it.
- Nine chapters of commissions lead from the first grove to the seven Works of Heaven:
  1. The Marsh
  2. Hands and Tools
  3. Thread and Cloth
  4. Fire and Clay
  5. The Market
  6. Bronze and Fire
  7. The First Work of Heaven
  8. Works of Heaven
  9. The Prefecture of Heaven
- Each chapter has a story card and two or three goals with progress counts. It pays a renown reward, can raise your rank from County Magistrate to Governor, and opens more building tabs.
- The goal panel (top left) always says what to do next and points at the button or building. Clicking a goal jumps to it.

The soundtrack is *The Enchanted Forest of Naibihpma*, in album order. Nothing in play depends on hearing it.

## Play it

```
cd web && ./build.sh && cd ../..
python3 -I .claude/skills/game-design/scripts/demo_server.py --dir marshworks/web/www --port 8767 --feedback marshworks/feedback.jsonl
```

Then open http://localhost:8767. The `marshworks` entry in `.claude/launch.json` does the same.
- `build.sh` needs the `wasm32-unknown-unknown` target.
- For music, it copies the album from the Hold's build if that's there, or pass the Many Worlds zip to extract it with ffmpeg.
- F9 records keep, change, drop or a note to `marshworks/feedback.jsonl`.

## Controls

| Do | Mouse | Keys |
|---|---|---|
| Scroll | right-drag, the screen edge, the wheel | WASD or arrows; Home goes to the hall |
| Build | a tab (bottom left), then a building, then click the map. Drag to lay roads, bridges or dikes | B cycles the tabs |
| Look at something | click it (folk, a good, a building) | Tab cycles the folk |
| Choose what a workshop makes | click a recipe icon to pin it; the cycle icon lets the town choose | |
| Choose a field's crop | click a crop icon | |
| Sell | on the market, click the goods to sell | |
| Hire | on the hall, click an applicant | |
| Purse | the coin button on a building (20 renown) | |
| Clear | the pick-axe button, then click | X |
| Pause, speed | the top-right buttons | Space or P; 1 to 4 |
| Cancel | right-click | Esc |
| Building names on or off | | L |
| Scanlines | | F2 |
| Feedback | | F9 |

Buildings are named on the map, the build menu is a named list with costs, panels say what's being made or missing, and each creature's panel says what it's doing. Hover anything for its name. Beyond that it's icons:
- A bubble over a building shows what it's making, or what it waits for (with a ?).
- A bubble over a folk shows what it wants or that it's stuck.
- Ghost icons on a plan show the goods still to be pushed in.
- The news box above the panel jumps to what happened when clicked.

## The rules in brief

- **Goods** are all 185 of Monster Workshop, which contain all of django's tech tree, plus 31 that close its chains. `data/marsh_goods.json` holds those, among them the potter's wheel, sappanwood, soybeans, pyrolusite, paper and rush rope.
- **Buildings:** `tools/gen_data.py` gives all 57, with every recipe placed. It checks that every good can be reached from the starting town, then writes `src/gen.rs`.
- **The board** (`src/sim.rs`) is pull-based, like Monster Workshop's loops: nothing is made that nothing wants.
  - Each building's needs become jobs: materials for a plan, inputs and tools for its recipe, food for the granary, great works for the plinths, the Court's tribute.
  - A need no good can meet becomes demand. A workshop left to choose takes up the most-wanted recipe it can feed. Raw goods are gathered where they grow.
  - The market sells only surplus and never sets production. To make goods for profit, pin a recipe and sell it.
- **Folk** choose jobs by liking, skill, distance and purses.
  - They eat at the granary, sleep at home, and leave after three hungry days or four nights without a bed.
  - Each kind has an ability. Newts' quick hands, toads' watchfulness against herons and tree frogs' climbing are three; the cyclops's strong back, the elf's long memory, the goblin's scrounging and the orc's pull are four more.
- **Stakes:**
  - Upkeep comes due each season, by django's formula. Three seasons in debt and the Court dismisses you.
  - From the second year the Court asks a yearly tribute; three misses and you're dismissed.
  - Herons and crows take plant goods left lying in the open.
  - The rains flood low ground and wash goods away unless dikes hold it back.
- **Winning:** the seven Works of Heaven, delivered to their plinths:
  - the Temple Bell
  - the Great Metal Statue
  - the Large Mirror
  - four Palace Tiles
  - two Royal Blue robes on the Court Barge
  - six Sycee for the Treasury
  - six decorated porcelains for the Pagoda

## Tools

- `cargo run --release --bin probe -- SEED MINUTES [--plan] [--sandbox] [-v] [--mix] [--why] [--ground]` runs the town headless.
  - `--plan` uses the scripted magistrate in `src/bot.rs`.
  - `--sandbox` builds everything at once.
- `cargo run --release --bin snap -- out.ppm SCALE "start; bot 9000; home; click X Y"` writes a screenshot.
- `cargo run --release --bin sheet -- DIR` writes contact sheets of all the art.

## Where it stands (v1)

- **The scripted magistrate's towns:**
  - They survive and grow for three hours and more on most seeds.
  - The best seed reached 54 buildings and 59 of the 216 goods in two and a half hours. Others plateau near 20, because it builds in a fixed order.
  - When it over-hires, upkeep sinks it. That's the intended loss for that mistake.
- **The everything-built sandbox:** finished its first Work of Heaven in about 30 minutes and reached 62 kinds of good within an hour.
- **A fresh-player test** found the goal unclear, unnamed icons, and placements going red with no reason. Since then:
  - the star opens the Works of Heaven
  - nearly every icon names itself on hover, and materials say where they're made
  - a red placement says why
- **The rest of the tree** is reachable by the rules, as `gen_data.py` checks. It hasn't yet been climbed end to end in a long run.
