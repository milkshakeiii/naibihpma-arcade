# Selection, rework: layout, then watch (2026-12-04)

Henry's verdict on the lamp version was "change". He then chose this rework when asked; the alternatives were to keep tuning the lamp or to drop the game. These are working notes for the run that builds it. They are not for Henry.

## Why the lamp version failed
- **Parking won.** "It was just shine the light and that's it." He set the lamp once in Big Jaws and won with 40 alive. Births outran every pressure.
- **Making parking lose didn't fix it.** Tried in the chat: ground worn by grazing recovers only in the dark (code kept outside the repository). Parking then lost every scenario. But following the herd with a narrow beam and the pool drained still won 0.48 of later scenarios. The grind gate also flagged the fix: "decisions in a situation met 3 times" went from 0.42 to 0.75, because moving to fresh pasture every day is a chore.
- **The light rule never came across.** Six fresh players missed "stalkers see only in the light". Don't carry it over.
- **What worked:** the DOS look ("as always, I'm pretty happy with the DOS look"), and getting the herd to high ground before the flood ("the only thing" with play in it). Trait bars and generations reading as evolution (every fresh player saw legs and bulk shift).

## The rework
- **A season = lay out, then watch.**
  - Before each season, the player places a small budget of features in the tank:
    - food plots (what grows, and where)
    - rocks to hide under (only the small fit)
    - channels and deep pools (only the long-legged wade)
    - maybe a lamp position
  - Then the season runs with no input (pause and speed only), and the player watches who lives, who breeds, and how the traits shift.
- **Each feature selects for a trait,** and the traits trade off:
  - Rocks favour small bodies, which winter kills.
  - Deep water favours long legs, which cost food.
  - Rich plots favour big mouths, but they draw predators.
- **The forecast drives the next layout.** The coming season's pressure (winter, a flood, big jaws, a faster stalker line) needs a trait the herd doesn't have yet. So the layout is a bet on what to breed now for what's next. A layout that worked last season should usually fail the next one.
- **The predators evolve too,** so a layout that fully answers them breeds their counter.

## Checks the build must pass
- Fixed plans include "the same layout every season" for each simple layout, and the best of them is held to the solved bar over every scenario after the guided one.
- Moves between seasons must not repeat as a chore: the grind gate's repeat measure should stay at or below 0.5.
- The first-season guide shows placing one feature and watching it change the herd. Words name the goal and the controls only.

## The first build (run 7, 2026-12-05)

What was built: eight floor slots; tools PLOT and POOL (and CLEAR); a free first layout, then three changes a season; seasons of 24 s that run with no input; stalkers that come in from one side, leave at the season's end, and give up after five misses; four later scenarios (JAWS, LONG WINTER, HIGH WATER, BIG JAWS).

What changed under the gates while building:
- **Rocks were cut.** Stalkers kill at a fixed rate while any prey is in reach, so hiding only decided *who* died unless the whole herd was already small, and nothing bred small quickly. Rock room, half-cost resting and frustrated stalkers didn't change that. The simulation still has rocks (`hide`), for a later drop with a lever that breeds small.
- **Boom and bust.** Births now need rich pasture under the parent, so a grazed-down tank stops breeding before it starves.
- **Walls.** Pools one slot in from a side wall off short-legged stalkers completely. Long-legged "waders" walk through them, so pools answer the jaws and size answers the waders.
- **A free first layout,** because three changes couldn't set up both sides against stalkers from both sides.

What the player decides each minute (LONG WINTER, the scenario after the guided one):
- Minute 1, the first layout: jaws come in from both sides. Pools one slot in on each side, or the herd is eaten; every pool is a plot fewer. Watch: the jaws stop at the water with "?".
- Minute 2, three changes before a calm spring and two winters: keep the walls (nothing is coming) or turn them back into plots (more food, more of the big ones breeding before the cold).
- Minutes 3 and 4: winter twice; plots wilt. Whatever the herd's size is now decides it.
- Set once and left: the best single layout (pools at slots 1 and 6) wins 0 of 12 LONG WINTER games and 0.31 of all later scenarios; the adapting bot wins 0.79.

What the fresh players said (two, desktop and phone): pools against the jaws were a real choice. But winter and drought "just happened"; "my role was to grow numbers in spring and hope". Nobody found a way to prepare for winter or drought, and the skull (starved) count was large every season and unexplained. Neither linked a stalker's jaw to the sizes it eats. `shallow` and `jaw` fail; Selection stays `building`.

What the next run should try (the core, not signals):
- **A visible lever for each trait.** Legs already have one (a plot behind a pool: only long legs wade to it, and the short ones balk with a wave mark). Size has none: big mouths win at crowded plots, which nobody can see. Candidate: two plot kinds, a low moss bed anyone can graze and tall stalks only big bodies reach, so a player breeds big for winter by planting tall. Then winter is prepared for, not endured.
- **Lean seasons with a layout answer,** so the season itself is a decision: in a drought, water plants by a pool (plots next to pools keep growing), in winter shelter (rocks, which then come back).
- **Quieter churn:** fewer births that starve, so a skull means something went wrong.
- **The jaw:** a stalker's jaw size drawn as a line across the SIZE chart, the same line as its jaw on the forecast card.

## Run 8 (2026-12-06): pods, a drought answer, calmer births

What was built:
- **Pods** (`tall`, `T`): canes with hard pods only a size-4-or-bigger mouth cracks. They grow slower than a plot in spring but keep growing through winter, so the season before a winter is where you breed big. Small grazers under pods they can't crack show a pod over their head; a big grazer's head is drawn bigger. An amber mark under SIZE 4+ while pods are on the floor.
- **Water in a drought:** plants within 20 px of a pool keep growing; everything else stops. The floor previews it while you lay out the drought (plants no pool waters turn brown), and damp soil shows beside every pool.
- **Calmer births:** a birth needs a full patch (10 → 14 plant units) and fewer than two others within a body's length, and the young start fuller. Starved per spring season fell from 15 to 30 to about 2 to 10.
- **The jaw** as a dotted red line across the SIZE chart with a jaw mark; "TOO BIG" instead of "BLOCK".
- **Old age** has its own counter (a gravestone), and the season card says how many were born, so the numbers add up.
- Scenarios: JAWS starts with a pod slot; HIGH WATER is spring+jaws, winter, flood, drought (a winter so alternating pools alone stop working: set once, they beat the adapting bot); BIG JAWS's third season is a drought with jaws. Targets 25, 24, 18, 23.

Gates: all bot checks pass. The best set-once layout (TWTTTTWT) wins 0.21 of later scenarios; the adapting bot 0.58. Plots, pools and pods each cost 16 to 57% of score when taken away. The adapting bot is weak in BIG JAWS (a walls-and-plots layout set once does as well there); looking three seasons ahead didn't fix it.

What the player decides each minute (LONG WINTER):
- Minute 1, the first layout: jaws come from both sides. Pools one slot in on each side; plots for numbers or pods to start breeding big.
- Minute 2, three changes before spring: the forecast shows two winters next. Turn plots into pods now so the herd is big by winter, and give up spring births to do it.
- Minutes 3 and 4: winter twice. Plots frost over (shown on the floor while you lay it out); the herd lives on pods. One change left to spend: a pod where a wall stood, now the jaws are gone.
- Set once and left: the best single layout (pods everywhere inside two walls) wins 3 of 8 LONG WINTER games; the adapting bot 7 of 8.

Fresh players (three): all three said predators and winter were theirs to decide, and explained pods, jaw sizes and the cold. All three said flood and drought happened to them. Nobody used a plot behind a pool to breed long legs before a flood, and only one half-found the drought's answer. `shallow` and `water` fail; Selection stays `building`.

Next: make the flood and the drought answerable on sight.
- Drought: let a pool water its whole neighbouring slot (WET = a slot), so the rule is "a plot beside a pool stays green", one slot at a time, and mark watered slots with a drop in the layout view before a drought.
- Flood: show the leg lever. A plot behind a pool already feeds only long legs; draw the herd's short-legged ones balking at the water's edge more plainly, or give the flood its own preview (water level drawn on the floor while laying out, with the LEGS line it drowns).

## Run 9 (2026-12-07): wet slots, rot in a flood, the coming season on the tank

What was built:
- **A pool waters the slots beside it, whole.** In a drought those slots keep growing and the rest stop; in a flood the plants in those slots rot (lose a unit every 24 steps) while the rest grow. One rule, read both ways, so a flood followed by a drought (HIGH WATER) pulls the layout two ways with three changes between.
- **While laying out, the tank shows the coming season.** Before a drought: a drop on every plant slot a pool waters, a dry mark on the rest (the browning was already there). Before a flood: the line the water will reach, dotted across the tank; a bubble over every grazer whose legs are too short; a wave on every plant slot that will rot, and those plants drawn grey. Before a winter: a flake over every grazer too small to keep warm.
- **The flood as a line across the LEGS chart**, like the jaw across SIZE; the bars it drowns in brighter blue.
- **"LEGS 4+" under plant slots across a pool from where most of the herd stands** (only legs that stand in a pool reach them).
- **Scenarios:** HIGH WATER's target 18 → 20 (pools set once got easy once the wet reach grew). BIG JAWS is now spring, winter, drought with jaws from both sides, and a flood with waders from the right; target 19. Before, walling only the left (WWPPPPPP) set once beat the adapting bot there.

Gates: every bot check passes. The best set-once layout (TWTTTTWT) wins 0.21 of later scenarios; the adapting bot 0.71. In HIGH WATER the best set-once layout reaches the target in 3 of 12 games, in BIG JAWS 0 of 12. `water` and `cold` change outcomes only thinly (score 3% and 2%; they pass on shifted choices).

What the player decides each minute (HIGH WATER):
- Minute 1, the free layout: jaws come in from the left. Pools as a wall on that side; plots for numbers or pods toward the winter.
- Minute 2, before the winter: turn plots into pods so the herd is big (flakes over the small ones show who's at risk), or keep plots for births.
- Minute 3, before the flood: the plants beside each pool will rot (grey, wave marks), and short legs drown (bubbles). Move food away from the pools, or let a pool go.
- Minute 4, before the drought, three changes later: the opposite. Only plants beside a pool grow. Rebuild around the pools you kept.
- Set once and left: the best single layout (TWPPPPWT) averages 16 alive against a target of 20; the adapting bot 25.

Fresh players (two: desktop, sideways phone): the drought is now theirs ("Put plots right next to a pool. Creatures gathered there and survived"). Winter and the flood still mostly happened to them:
- Winter: the flakes appear only while laying out the winter itself, when pods are a season too late ("the snowflake warnings came after I'd already committed").
- Flood: the desktop player used the marks (plots on the unmarked middle) but read them as "which slots flood", and lost 7 to drowning and 8 to old age without knowing why ("I didn't feel in control").
- Both: the five death icons are never named; the tombstone (old age) killed 7 to 9 a late season and read as a mystery. The phone player misread the stalker line's arrow and was wiped out by jaws in HIGH WATER's spring twice.

Next:
- **Lead time.** Show the at-risk marks for the season after the one being laid out too (fainter), so pods go in a season before the winter and long legs a season before the flood.
- **Name the deaths** where the numbers sit (season card and panel): starved, eaten, drowned, frozen, old.
- **Old age** in late seasons: either quieter, or tie it to something the layout decides.
- **The rot:** make the plants visibly sink and brown under the water as they rot, so it isn't read as the slot flooding.

## Run 10 (2026-12-08): a season of lead time, deaths named

What was built (drawing only; the simulation is unchanged, so the bot traces are the same as run 9's):
- **The season after, fainter.** While laying out, the tank shows the season after the coming one as well: dim flakes over grazers too small for a winter, dim bubbles over legs too short for a flood, a sparse flood line, a dim drop or dry mark (drought) or rotting-plant mark (flood) at each plant slot's right. Under the trait bars, an ice mark under the sizes the next winter freezes and a water mark under the legs the next flood drowns.
- **The coming season's stalkers wait at the glass** on the side they climb in from, with their count and an arrow ("3→").
- **Deaths named.** The first death of each cause in a scenario floats its name (STARVED, EATEN, DROWNED, FROZEN, OLD AGE) where it happens; the season card names each cause under its icon. Old age now leaves a gravestone mark, and a grazer's back goes grey in its last stretch.
- **Rot.** The flood's mark is a plant under a wave; rotting plants give off bubbles during the flood, and the first flood floats "ROTTING" over the first slot it rots.
- The PAUSE and FAST buttons are gone once a scenario is over.

What the player decides each minute (HIGH WATER): as in run 9, but the winter's flakes and the flood's bubbles now show while laying out the season before, so pods go in a season ahead, and long legs could be bred a season ahead.

Fresh players (two: desktop, upright phone):
- **Winter is now theirs:** "Switch to pods, and push size up a season earlier" (desktop); "Build pods one or two seasons ahead so the herd is big" (phone). The drought stays theirs.
- **The flood is still not:** both saw that only legs bred earlier would help, and neither found how to breed them ("Nothing you place on the flood turn seems to help"; "I found no counter"). Nobody used a plot behind a pool, and the adapting bot's leg means stay near 3, so the leg lever is weak in the simulation too.
- **New complaint: fear starvation.** Predators roam to the plots, the herd flees to the walls and starves with food on the field. "The predators make everyone starve in a corner and nobody tells you why" (phone). The phone player won 1 of 7 tries.
- Both found the slot-corner icons too small to read.
- `shallow` and `water` fail; Selection stays `building`.

Next:
- **A direct lever for legs,** the way pods are one for size: candidate, reeds growing in a pool that only legs long enough to wade there can graze, so a pool both walls off short jaws and breeds long legs before a flood. Re-gate `water` and `wade` after, and check the set-once plans.
- **Show the fear:** a herd pinned at the wall by a predator on the plots should look frightened (cowering, eyes on the predator), so "starved" in a predator season reads as the predator's doing, and a pool wall reads as the answer. Or let frightened grazers creep back to food sooner.
- **Bigger marks:** draw the season marks on the tank (over the plants) rather than in the slot corners.
