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
