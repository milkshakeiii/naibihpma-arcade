# Creature Fitter playtest

A page for trying the design.
- **Watch a battle:** pick a team, scout the opponent, pick a map, and watch the solver fight it
  out.
- **Build teams:** fit creatures in an EVE-style fitting window and place them on a team's
  thermometer. It follows the DOS rules in `AGENTS.md`. On a desktop the frame is 640x360 on a
black bezel. On a phone it uses the phone shape from §7, reusing Worldspan's shell.

- `data.js`: the species and items from `design/data.md`. The point costs are the PRICES table
  from `design/points-draft-2.md`, made by `tools/reprice/`.
- `engine.js`: fitting rules, maps, the battle simulation and the solver. It is deterministic
  for a given seed and runs at 30 ticks a second.
- `teams.js`: example fits and the cached opponent teams.
- `fitter.src.js`: the screens. `shell.js` is the page around them (frame, input, sound, notes).
- `nb/`: the creature art, made with nb-pixel and Nano Banana 2.1.
  - `generate.py` holds the prompts.
  - `pack.py` cuts the sheets into `nb_art.js`.
  - The fitting window and the title show the creatures as drawn, 30 to 70 px.
  - The battlefield's 12 px tiles get copies reduced offline by a whole factor (1/2 to 1/4), then
    re-outlined.
- `build.py`: inlines everything into `index.html`. Run `python3 -I build.py`.
- `tests/sim.js`: checks that every fit is legal, every team is within budget, every map can be
  crossed by a 3x3 creature, and every pairing ends. `tests/diag.js` prints one battle in detail.
  `tests/test_page.py` drives the page as phones and a desktop.

The artifact's store keeps:
- notes typed into the page, as `feedback/<id>`, together with what was on screen;
- your fits, as `fits/<id>`;
- your teams, as `teams/<id>`.

Fits and teams are mirrored in the browser's local storage, and they appear as opponents too.

## Rules the engine had to settle

These are Claude's guesses, to be confirmed or changed. They aren't Henry's decisions.

- **Distance:** distance is measured in tiles between the nearest edges of two footprints,
  diagonals included. Reach 1 means touching.
- **Movement:** creatures move in eight directions at their speed in tiles per second. Corners
  can't be cut past walls.
- **Attacks of opportunity:** a creature that steps out of an enemy's melee reach takes that
  enemy's strongest melee attack.
  - Each enemy gets one reaction every 2 s.
  - Frogs never provoke.
  - A creature that is held, or in a summoning stance, doesn't react.
- **Weapons:** each held weapon attacks on its own cycle, so a creature with two weapons uses
  both.
- **Area spells:** an area spell is a 3x3 or 5x5 square.
  - Every creature it touches takes damage × acc / (acc + dodge / footprint area), allies
    included.
  - Stones take full damage.
- **Damage reduction and poison:** DR is taken off each hit of its type. Poison glands add a
  separate poison hit to each physical hit.
- **Stacking:** the first two copies of an item count fully, the third counts 30%, and every
  copy after that 10%. Overlapping water amulets stack the same way.
- **Mana flood:**
  - On an enemy, mana can go past its maximum. At max(2 × max mana, 40), the target dies
    spellified.
  - On an ally, the flood gives half its mana, up to the ally's maximum.
- **Hold:** a held creature can't move or act for the duration.
- **Summoning stance:** the stance is switched on and off as an action. While it is on, the
  creature loses HP and adds heat every second and can do nothing else.
- **Arrival:** creatures arrive at the nearest free tile to their stone, with full HP and 25% of
  their mana (Henry's fix after the first playtest).
- **Fielding a team:**
  - A fit needs at least 1 max HP to be fielded.
  - A team needs at least one creature at heat 0.
- **Overtime:**
  - After 150 s, both thermometers gain 5 heat a second, and all damage grows by 2% a second.
  - At 300 s, the remaining strength decides the battle: a share of the stone's HP plus the
    points of living creatures, scaled by their HP.
- **The solver:** it scores every ready action against every target, then does the best one.
  - Scores weigh damage against the target's threat, kills, friendly fire, and the creatures
    that heat would bring in.
  - When there is no worthwhile action, the creature walks toward a target.
  - Heat makers stay home and save mana for heat while creatures are waiting to arrive.
