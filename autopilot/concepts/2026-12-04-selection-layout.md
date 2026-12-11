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

## Run 11 (2026-12-09): reeds for legs, fear shown, marks on the tank

What was built:
- **Reeds** (`reeds`): a pool grows reeds where it is 8 deep or more (its middle 8 cells), 1 unit per 8 steps, none under a flood. Only a grazer whose legs stand in that depth (legs 3 and up) wades out to them, so a pool walls off short-legged jaws and breeds long legs before a flood. A pool kept from last season keeps its reeds; a new one starts bare. A child born in the reeds with legs too short for them wades to the nearest ground it can stand on (before, it stayed where it was born and could drown). Pool slots read "LEGS 3+" while laying out, and the LEGS chart's pool mark starts at 3.
- **Fear shown.** A grazer a stalker came at stays scared for 150 steps. Hungry and scared, it cowers (legs bent, a drop of sweat, its eye wide). The first one that starves scared floats "TOO SCARED TO EAT", and a season card whose starved were mostly scared labels the skull "AFRAID", with a sweat drop.
- **Season marks on the tank:** the coming season's drop, dry or rot mark is drawn twice the size, high over each plant slot with a dotted line down to it; the season after's mark sits small beside it. The slot corners are clear.
- **Scenarios:** JAWS now ends on a flood instead of a winter, target 36. LONG WINTER's target is 27, HIGH WATER's 31. FIRST LIGHT's is 12: played exactly as taught (one plot, one pool) it wins 37 of 40 seeds; at 14 it won 27 of 40, and a fresh player lost it that way.

Why JAWS changed: with reeds, pools set once inside pods (TWTTTTWT) won 9 of 12 JAWS and 8 of 12 LONG WINTER, and in JAWS the adapting bot did no better (26.5 alive against 27.8). That layout answered jaws, waders and the winter at once, and run 10's code already let it win 5 of 12. Ending JAWS on a flood rots the pods beside the walls and drowns short legs: the adapting bot averages 44 alive (never under 35), every set-once layout 27 or fewer. Slower reed growth (16 to 40 steps) didn't change the set-once results.

Gates: every bot check passes except pods' lever check (below). The best set-once layout (PPWPPWPP) wins 0.08 of later scenarios; the adapting bot 0.71. Plots, pools and reeds cost 25%, 56% and 9% of score when taken away. Pods fail their lever check (win 0.77 → 0.63, score 8%; bars 0.15 and 10%): without pods LONG WINTER falls from 8 of 12 to 0, but the adapting bot plays BIG JAWS better without them (11 of 12 against 8), the same lookahead weakness run 8 found there.

What the player decides each minute (JAWS):
- Minute 1, the free layout: plots for numbers, and a pool on the right where the jaws will climb in.
- Minute 2, before the jaws: the right side walled; the reeds in that pool start breeding legs.
- Minute 3, before the waders, which walk through pools and eat sizes 3 and under: pods to breed big, at the cost of births.
- Minute 4, before the flood: the plants beside each pool will rot, and short legs drown. Move food off the pools' sides; keep the pools whose reeds bred the legs.
- Set once and left: the best single layout reaches the target of 36 in 3 of 12; the adapting bot in 10 of 12.

Fresh players (two: desktop, upright phone; 13 and 11 tries over all five levels):
- **Fear reads, and has an answer:** "so it's fear, not teeth" (phone). Both walled with two-deep pools and saw it work ("pools at 2/4/7 kept 24→24", desktop).
- Spring, the predators and the drought are theirs in both. Winter is theirs on desktop, not on the phone ("I found nothing that raises size besides deaths").
- **The flood still happens to them.** Neither tied reeds to legs: "Selecting for legs ahead of a flood probably matters too, but I never managed it deliberately" (desktop). The phone player saw legs fall 2.2 → 1.3 → 0.4 over BIG JAWS's winter and drought, then all 21 drowned: long legs cost upkeep, so lean seasons breed them out, and nothing on screen says so.
- Also named: hovering a slot shows the tool, not what's there; snowflake clusters over a crowded herd blur into white blobs; floating words overlap; the pre-flood rot mark reads as "a branch or fork with blue drops"; the result card is partly hidden under the note bar.
- `shallow` (`_player`), `water` and `reeds` fail, and so does pods' lever check; Selection stays `building`.

Next:
- **Legs that last through lean seasons.** Long legs costing upkeep in winter and a drought undoes the reeds before the flood. Candidates: legs cost nothing in a winter (the cold already picks on size), or reeds keep growing through the frost the way pods do. Then check the set-once plans again.
- **Show the reeds feeding long legs:** a short-legged grazer balking at the reeds' edge already shows a wave; make the wade visible (a long-legged one standing in the water eating, a "LEGS 3+" floating over the first), and draw the rot mark as a plant under water, not a fork.
- **The adapting bot in BIG JAWS:** it does better with pods taken away. Fix its lookahead there (it plays pods before the winter and pays for it in the drought), then re-check pods' lever.
- Small: hover shows what's in the slot with the tool as a ghost beside it; thin the snowflakes over a crowded herd.

## Run 12 (2026-12-10): pools keep the flood low, plots frost over

Why: five runs of signals hadn't made the flood a decision, because its only answer was breeding legs, which is slow and weak. In the simulation, pools move LEGS about as much as pods move SIZE in a calm season (alternating pools 2.2 → 3.2 over three springs against plots 2.2 → 1.7), but nothing a player places before a flood changed the flood itself. And the adapting bot drowned 20 a game in JAWS and still won by breeding back: the flood culled, then didn't matter.

What was built:
- **Pools keep a flood low** (`drink`). A flood lifts the water 11 px over the floor with no pool dug, and 2 px less for each pool, down to 3: no pools, legs 4+ stand; two pools, legs 2+ (the old flood); four pools, everyone stands. But the slots beside each pool rot in the flood, so the answer is clustering pools away from the food, or fewer pools and longer legs. Spread pools (PWPPWPWP) starve a full herd to nothing in one flood; clustered (WWWPPPPP) keep 30 of 44.
  - While laying out a flood, the line moves as pools go in and out, with "FLOOD LOWER" or "FLOOD HIGHER" and an arrow, and "LEGS n+" (or "ALL STAND") by the wave at the glass. Water pours into each pool from the line, and again while the flood rises.
- **Plots frost over** in a winter and grow nothing; pods keep growing. Before, plots grew at a quarter, enough that the adapting bot played BIG JAWS better without pods. Now pods are the winter's food everywhere: without them LONG WINTER falls from 7 of 12 to 0 and BIG JAWS from 7 to 4. A flake over each plot slot while laying out a winter.
- **The slots say what the coming season does to their food:** ROTS (flood, beside a pool), WATERED or DRIES (drought), FROSTS (winter, plots). The rot icon over the tank is gone: round 1's players read it as "a gauge" and "a perch or bucket".
- Hover names what's in a slot, with the tool above it ("→POOL"). Flakes and bubbles over a crowded herd thin out (one per few). The first grazer out in the reeds floats "LONG LEGS ONLY".
- Targets: JAWS 27 (was 36; the adapting bot averaged 30 with the drink rule), BIG JAWS 22 (was 19; walls on both sides set once had averaged 18). The fixed plans gained seven clustered-pool layouts.

Gates: every bot check passes, pods' lever too (win 0.72 → 0.53, score 22%). The best set-once layout (PPPPPWWW) wins 0.15 of later scenarios; the adapting bot 0.65. `drink` explained back by all four players. `shallow` (`_player`) and `reeds` fail.

What the player decides each minute (HIGH WATER):
- Minute 1, the free layout: pools as a wall one slot in from the left, where the jaws climb in; plots for numbers.
- Minute 2, before the winter: plots will grow nothing (FROSTS). Turn plots into pods, and give up births to do it.
- Minute 3, before the flood: how many pools, and where. Each one lowers the water a step (LEGS 3+ → 2+ → 1+), and every food slot beside one ROTS. Cluster the pools at one side and keep the food at the other, or keep two pools and accept the drowned.
- Minute 4, before the drought, three changes later: the opposite. Only food beside a pool is WATERED. Spread the pools back between the food.
- Set once and left: no single layout reaches 31 in any of 12 games (the best, WPPPPPPW, averages 21 alive; at most 1 of 12 for any other); the adapting bot does in 7 of 12, averaging 31.

Fresh players (two rounds of two, desktop and upright phone, 10 to 12 tries each):
- Round 1 (before the slot words): both saw that pools lower the flood ("LEGS 3+ → 1+ → ALL STAND") and cut drowning to 0, then watched the herd starve ("28→5", "30→0", "24→0, all starved"), with nothing read as the cause. The rot icon didn't read. Flood: "no, I found nothing that worked".
- Round 2 (with ROTS/WATERED/FROSTS): the rule read in both. The phone player won JAWS on the trade ("Clearing one pool for pods (LEGS 3+, more food) won Jaws, 47→27") and called the flood "yes, but it's a trade-off". The desktop player: "Adding pools to reach LEGS 1+ cut drowning to 0, but rotted the food ... Flood: mostly happened to me. I never kept a population through a flood." Nobody tried clustering pools away from the food.
- Winter: theirs on desktop ("48→30, then 30→27 in the second winter. That was the win"); partly on the phone ("I never found a way to stop most of the freezing").
- Also named: previews undercount (the thinned flakes and bubbles read as a count: "about 9 snowflakes and 24 froze"); retries start from a different herd, so the same layout gives 38 one time and 30 the next; old age the biggest killer in some seasons (13 to 20) with nothing to do about it; a pool on the very edge slot lets stalkers climb in past it; "TOO SCARED TO EAT" over "EATEN"; LEGS 3+/4+ still unexplained; a tap on a creature places the tool in its slot.

Next:
- **The flood's answer has to be findable:** clustering pools away from food is the strong play and nobody tried it. Candidates: rot only the slot right beside a pool's deep side; or show the flood line and ROTS changing together as you drag a pool; or a softer rot (food beside a pool stops growing instead of rotting) so spread pools lose some, not all.
- **Count, don't thin:** one mark per grazer at risk, or a number by the mark.
- **The same herd on a retry,** so a layout can be compared with the last try.
- Then two fresh players.

## Run 13 (2026-12-11): reeds off, the trade in numbers, the same herd on a retry

What was built:
- **Reeds are off** (`reeds: false`; the code stays). Two rounds of fresh players never tied them to legs, and since pools lower the flood (`drink`) the flood has an answer that doesn't need bred legs. The "LEGS 3+" pool label and "LONG LEGS ONLY" went with them.
- **The trade in numbers, by the glass.** While laying out a flood: "LEGS n+", then "n DROWN" and "n OF m FOOD ROTS", so moving a pool shows both costs at once and clustering the pools reads as the rot count falling. While laying out a winter: "SIZE 4+ WARM" and "n COLD". The season after shows dimmer: "NEXT WINTER: n COLD" or "NEXT FLOOD: n DROWN". The marks over the herd still thin out over a crowd; the numbers are the count.
- **The same herd on every try** of a level (the seed no longer moves with the number of tries), so a layout can be compared with the last one.
- **JAWS:** the jaws come from both sides (2 + 2) instead of 3 from the right. From one side, plots everywhere set once won 6 of 12, about as often as the adapting bot.
- **Targets:** HIGH WATER 31 → 18 and BIG JAWS 22 → 13. Without reeds the adapting bot averages 20 and 14 there (it had 31 with reeds). The rest of the run's starvation is in the drought after the flood, with pools no longer food.
- The end card shows each level's best try, not the last. "FLOOD LOWER/HIGHER" prints above the counts instead of over them.

Gates: every check passes (37 of 37). The best set-once layout (PWPTTPWP) wins 0.08 of later scenarios; the adapting bot 0.65. Per later scenario, adapting / best set-once: JAWS 8/12 (avg 30) / 4/12 (WWPPPPPP, avg 16); LONG WINTER 8/12 / 3/12; HIGH WATER 8/12 (avg 20) / 3/12 (PWPTTPWP, avg 14); BIG JAWS 7/12 (avg 14) / 1/12.

What the player decides each minute (HIGH WATER):
- Minute 1, the free layout: jaws climb in from the left. Pools one slot in from that side (an edge pool lets them past); plots for numbers. The tank shows "NEXT WINTER: n COLD" over the herd.
- Minute 2, before the winter: "SIZE 4+ WARM, 30 COLD" and every plot reads FROSTS. Turn plots into pods with the three changes, giving up spring births.
- Minute 3, before the flood: each pool moved changes "LEGS n+", "n DROWN" and "n OF m FOOD ROTS" together. Pools bunched at one end lower the water without rotting much food; spread pools drown no one and starve the herd.
- Minute 4, before the drought, three changes later: only food beside a pool is WATERED. Spread the pools back among the food.
- Set once and left: the best single layout reaches 18 in 3 of 12 (avg 14); the adapting bot in 8 of 12 (avg 20).

Fresh players (two: desktop 1200x900, 13 tries; upright phone, 14 tries; all five levels): **both said their choices mostly decided it**, the first round where both did.
- Flood: decided in both. "The trade-off of drowning against rotting food is clear and good" (desktop); "the drown count and LEGS hint respond directly to pools" (phone). The desktop player won BIG JAWS by taking pools out once legs were long: "2 of 6 food rotting instead of 3 of 3".
- Winter, drought, spring and short-jawed predators: decided in both.
- Happened to them: old age (10 to 18 a late season, no lever), and the long-legged waders that walk through pools (BIG JAWS's flood on the phone, where all five tries lost).
- Waiting: every season is watch-only (13 to 20 s). Both would keep playing "for a while" / "for a few more runs".
- Also named: the guided start teaches only PLOT, POOL and GO, so pods, CLEAR, the three-change limit and the bar underlines are learned by losing; the forecast counts can come out under the real deaths (births during the season); "AFRAID" on the season card is a plain skull elsewhere; the end card showed the last try (fixed); Enter on a loss means NEXT, which skips the retry; the NOTE bar reads as developer UI to a stranger.

Next (once Henry has played; his verdict comes first):
- Old age: tie it to something the layout decides, or make it quieter late in a level.
- Waders: a layout answer (pods that only the big reach, so waders' jaw 3 can't take them?), or say on the forecast what they ignore.
- The guided start could show pods and the change limit in the second level.
