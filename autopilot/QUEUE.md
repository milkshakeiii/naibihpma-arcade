# Queue

One row per game the autopilot has seeded, pitched or built. The hub page is built from this table (`hub/build.py`), so keep its columns and stage words exactly.

Stages, in order: `seeded`, `pitched`, `picked`, `building`, `fresh-tested`, `ready`, `played`, `kept`, `deepening`, `dropped`.
- `line` is the one-sentence pitch while `pitched`; from `ready` on, it says how to start and the keys.
- `link` is the game's artifact URL once published, otherwise `-`.
- Concept pages and check notes are in `concepts/`; a built game lives in its own top-level folder.

| id | title | stage | line | link | updated |
|---|---|---|---|---|---|
| echo-raid | Echo Raid | pitched | You crack a fortress inside a simulation that keeps every attempt: each 20-second run you fly comes back as a ghost beside the next, so one past self holds the gate switch, one draws the turrets, and you fly in. (Virtual History) | - | 2026-12-02 |
| five-seconds | Five Seconds | pitched | You command four drones aboard a drifting station against a rival crew, planning five seconds at a time (hold a door, flank it, or rush the core) and then watching both plans play out at once. (Stellar Cartography) | - | 2026-12-02 |
| lost-wing | Lost Wing | dropped | Fit a lone fighter from salvage between shooter sorties. Dropped before pitching: fitting was a lookup, and it overlaps Creature Fitter. | - | 2026-12-02 |
| lantern-theorems | Lantern Theorems | dropped | Discover each window's hidden law from which stones glow. Dropped before pitching: free feedback replaced reasoning, and it overlaps Flowerku. | - | 2026-12-02 |
| comet-core | Comet Core | dropped | Drill into a reacting comet for its cores. Dropped before pitching: grind by the third dive, and too little to decide. | - | 2026-12-02 |
