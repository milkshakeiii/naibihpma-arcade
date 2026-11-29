# Naibihpma Hold, document 07: stakes and signals

Draft 2, 2026-11-29, reviewed by Henry the same day: build it to its defaults, without the dawn report. **Built the same day;** `hold/README.md` ("Stakes and signals") lists where the build differs and what the decisions test found. Written from Henry's notes after playing v1 and Starfall. Every claim about how the game works now was checked against the code in `hold/src`, then checked again by a fresh reviewer, who corrected several and proposed the assaults below. The proposals are drafts; their numbers get tuned by the tests at the end.

**What Henry said.** Two things are lacking, and they feed each other: challenge, and feedback. "Currently it seems to me like you can just build whatever, and stuff happens, and you win." Players want to see the difference their decisions make, leading them to victory, so failure has to be possible and the results of actions have to be clear. He also asked for:
- speech bubbles with single icons in them
- a way to build resource spots, or find them in the wild
- a level that's more spread out, with more open space
- defending-home behaviour, if the challenge goes up
- perhaps something like Majesty's guard towers

**The aim.** Each decision the Elder makes should change what happens in a way the player sees, where they're looking, and those decisions together should decide whether the Hold wins or falls. A loss should be explainable from what was on screen.

## Where v1 stands

Measured with the scripted Elders in `bin/probe`, 75-minute games:

| Elder | First scenario | Starfall |
|---|---|---|
| Does nothing at all | lost 1 of 5, survived 4 | survived 5 of 5 |
| Builds, never posts a reward | survived 5 of 5, never won | never won |
| The steady Elder | won 8 of 10 | won 10 of 10 |

The steady Elder builds in one fixed order and posts rewards: on raiders near the Hold, on the nearest lairs, on Explore, and finally on the turtles and Gorf's Hollow. It raises refused rewards and fetches husks. It never casts a spell, digs a puddle, sets a stock level or makes a route, and still wins 8 of 10. So:
- **You can't really lose.** An empty seat survives an hour and a quarter.
- **Rewards on lairs win.** Nothing tests whether the other levers, or the build order, change anything.
- **Some games never end.** Two of the steady Elder's ten, and four of five idle ones, are still going at 75 minutes. That's the worst result for feedback: no win, no loss, no reason.

**Why there's no challenge:**
- **Raids are a timetable that runs out.** In the first scenario seven nests send 1 to 3 herons on a fixed schedule (`World::setup`): the lone nest once, at minute 13, and the other six three or four times each. The last scheduled raid is at minute 41; Starfall's is at about minute 40 of play. After that the dangers are smaller: snakes every two or three minutes by day (they eat eggs at hatching buildings and take lone folk), wisps from Gorf's Stones draining dew at night, and herons hunting folk near their nests.
- **The Hold is tough.** The Hall has 1000 health, and other Hold buildings about two and a half times document 02's figures (README). Health is also build time, because a site is dug up to full health.
- **Heroes snowball.** Every hit on a lair gives (difficulty − 9)² experience, 25 a hit on Gorf's Stone. The reviewer saw an axolotl go from level 2 to 8 in 54 seconds.
- **Dew:** plentiful in Starfall (the Hall often holds 300 to 780 by mid-game), but often short in the first scenario, where the steady Elder's Hall mostly holds 0 to 260 between minutes 25 and 40.

**Why the player can't see why:**
- **Too much routine text.** One steady game (seed 3) logged about 870 lines, 402 of them "TAKES THE REWARD" and 144 level-ups. The top line shows one at a time, each replacing the last within seconds, so a death reads the same as a routine line.
- **Reasons are in lists, not on the map.** The reward panel and the F7 list do say why heroes pass (WANT MORE, TOO WEAK, TOO DRY, BUSY, HURT, ASLEEP, CAN'T DIVE), and the F5 list has a DOING column. But nothing on the map says it, and once anyone takes a reward the panel shows only "TAKEN BY".
- **Little forecasting.** The first raid gets a one-off hint, a dreaming toad can foresee the next, and weather and Starfall's Lighting are announced. Nothing else is.
- **Nothing adds up** a day, or a game, into causes.
- **The view is small:** 25 by 15 squares, a twelfth of the map, with no way to jump to where something happened.

## The decisions test

Before any rule changes, the bots learn to make bad decisions, so we can measure whether good ones matter.

**Elders that play badly:**

| Elder | What it does |
|---|---|
| **Random** | Every ten seconds, maybe builds a random building it can afford somewhere legal, posts a random reward on something visible, or raises one. |
| **Heroes only** | Hatches heroes and posts rewards, but builds nothing past the start: no caves, no forge, no gear. |
| **Sprawl** | Builds outward as fast as it can, and never guards. |

**The steady Elder with one lever taken away,** one lever at a time: no Guard rewards, no calling home (below), no watch stumps, no gear (stock levels at zero), a different build order. If taking a lever away doesn't make the steady Elder worse, that lever doesn't decide anything, and it's either made to matter or cut.

**The gates,** on ten seeds of each scenario:
- **Idle loses** every game, within about 40 minutes.
- **Random loses** most games.
- **Steady wins** seven of ten or more, in 30 to 60 minutes.
- **Every game ends** by 60 to 75 minutes, won or lost.
- **Each bad plan loses in its own way,** and the end account (below) names it.

These replace the current gate, which checks that the Hall survives.

## Stakes: Gorf's assaults

Pressure comes from Gorf, in answer to what the Elder does, never from a clock the player can't stop. The game still pauses, and every lever still works while paused.

**Few, big, and announced.** The scheduled raids are replaced by assaults: a handful per game, each a real test.
- **What brings one on.** Gorf answers the Hold:
  - when it clears a nest, the nearest standing nest answers
  - when it reaches 8, 12 and 16 buildings
  - when a hero reaches the ground around Gorf's Hollow
  - and if nothing has stirred Gorf for two days, he comes anyway, so a Hold that sits still is worn down
- **At most one a day,** declared at least a day before it comes.
- **Its size** is the herons of every standing nest that can fly, so clearing nests shrinks the assaults to come, and leaving them grows them. Draft: two herons plus one for each standing nest, plus one for each assault already sent.
- **Its target is named,** chosen by what herons want: a building that's hatching (eggs), the newest or furthest-out building, or in Starfall the Star Pond. Herons on the way take any folk in the open, as raiders already do (they hunt any Hold creature within 6 squares before going for a building).

**What you see.** When an assault is declared:
- the top line says so: "THE NORTH NEST WILL SEND 5 HERONS AT THE BURROW AT NOON."
- a dotted line runs from the nest to the target, with the number of herons and a countdown, on the map and the minimap

**What you can do.** Prepare with what's already there: a Guard reward on the target, Attack rewards on the nest beforehand to shrink it, calling the heroes home at the right moment, or a watch stump on the path.

**The map remembers.** After an assault, a mark stays at the target for the rest of the game: a ruin with a heron's mark if it fell, a reed pennant if it held. So you can read the game's history off the map.

**Smaller dangers stay as they are:** snakes by day, wisps at night, herons hunting near their nests, leech pools, crows, the curse.

**Losses stick.** A dead hero stays dead unless a friend or a Fetch carries the husk home, as now. The exception today is axolotls: their husks walk home by themselves and the Star Pond regrows them unasked. Draft: regrowing becomes the Elder's choice, a switch on the Star Pond like hatching.

## Defence

### What v1 already has

- **Heroes defend first.** Before anything else, a hero goes to fight if the odds look fair (`choose_hero`, step 1) when there's a raider or snake within 25 squares of it and within 8 of a Hold building, or any enemy within 10 squares of its own home. A hero already on a reward doesn't stop to check (`think.rs`, the danger interrupt skips rewards), so heroes out on rewards don't come back.
- **A few folk defend.** A newt with a shovel and its level-5 shovel blow defends its home against raiders and snakes within 20 squares; the Chorus Toad within 40. Every other folk runs home.
- **Bullfrogs** hold their ground against anything within 8 of their pool.
- **The Guard reward** keeps heroes at a building until the next dawn.

### Calling home, a lever

An automatic alarm would pull heroes off the rewards you paid for, and make the game decide for you. So calling home is the Elder's to use:
- **CALL HOME,** a button and a key: the Chorus Toad calls, and every hero within 40 squares drops what it's doing and comes back to the Hold. Its rewards stay posted, and it can take them up again after.
- **It costs** a short wait before it can be used again (draft: one per half-day), so choosing when is the decision.
- **Folk run to the nearest refuge,** the Hall or a watch stump, not only their own house.

### Watch stumps (guard towers)

Majesty's Guard House hires a guard who patrols, gives peasants a refuge and draws monsters away, because monsters go for the nearest building. The Hold's version is simpler:
- **A watch stump** is a hollow stump with a lookout on top, built from the Hall: 6 fungiwood and 2 cap ingots.
- **A newt keeps watch in it** and slings at raiders within 5 squares. It needs nothing stocked.
- **Stock a venomiron catapult in it** (from Daot's Grotto) and it hits harder and poisons. So crafting can arm the defence, but doesn't have to.
- **Folk shelter in it,** and raiders that reach it go for it first, which buys the houses behind it time.

It doesn't hold ground or lift the fog by itself. Where you put it, and whether it's worth the materials, is the decision.

## Signals

### Less noise first

- **Routine lines leave the top line.** "TAKES THE REWARD" becomes a bubble (below); level-ups go only to the log.
- **Lines that matter stay longer:** a death, a building lost, an assault declared or met, a nest cleared. They stay on the top line until something else that matters replaces them.
- **Jump to it.** Clicking the top line, or pressing a key, centres the view on where it happened. The last few such events can be stepped through the same way.
- **The minimap pings** where each of them happens.

### Speech bubbles

Henry's idea. A small bubble over a creature's head with one icon in it, shown for two seconds when something changes: a choice, a refusal, an alarm. Not a constant label.

| Icon | Means |
|---|---|
| ! | Saw raiders |
| A skull | Too dangerous: it won't go |
| A dew drop | Wants more dew for that reward |
| A flag | Took a reward |
| A spear | Going to fight, or defending |
| Running feet | Fleeing |
| A heart | Healing, or following someone to heal them |
| A sun | Too dry, going to water |
| An item's icon | Bought it, made it, or (Starfall) going for a star |

- **Everyone shows them.** At most eight are on screen at once; alarms, refusals and fights come before routine ones.
- **The same icon doesn't repeat** for a creature within ten seconds.
- **The look:** an 11 by 11 bubble with a 1-pixel tail and a 7 by 7 icon, like the item icons, with a 1-pixel dark hull, palette colours only. It doesn't blink.

### Why heroes pass, on the reward

The reward's panel keeps its reasons after someone takes it ("TAKEN BY PIP. 2 TOO WEAK, 1 WANT MORE"), and each hero that saw it shows the matching bubble. It doesn't invent reasons the rules don't have: distance raises a hero's price but never makes it refuse.

### Progress toward winning

The goal line shows how far there is to go, as Starfall's "POND 7/12" already does. In the first scenario: "NESTS CLEARED 3/7. HOLLOW 400/400." The README names the snapping turtles round the Hollow as where games usually stall, and the reviewer counted most of the steady Elder's hero deaths there. So the Hollow's panel says what guards it, and heroes who refuse it say why. (The game doesn't yet record what killed each hero; the end account needs it, so it will.)

### The end account

The end card names the three to five things that decided the game: "THE HALL FELL AT 38:20 TO 5 HERONS FROM THE NORTH NEST. NO HERO WAS WITHIN 20 SQUARES: BUFO AND PIP WERE AT THE EAST NEST ON A 60-DEW REWARD."

## Resource spots

**Now** spots come only with buildings (document 02): 4 ferns at the Hall, 2 at a Newt House, 1 fungiwood at the Burrow and the Twig Loft, 4 plots at each Morel Cave and Ironcap Cave, 2 at a Fairy Ring, 2 puffballs at the Star Pond.

### Fern beds, to build

- **A fern bed** is a patch of ferns you build from the Hall, on damp ground: 3 ferns, 10 dew, no house. One placement, like any building, not one square at a time.
- **It's dew where you want it,** and a target: herons take the newts picking it.
- Fungus stays with the caves. More caves is still how you grow more fungus.

### Wild patches, to find

- **The map has wild patches** under the fog: fern glades (4 to 6 ferns), fallen logs with morels (3 fungiwood), ironcap rocks (2 cap ingots), fairy rings (2 spotted caps), puffball hollows.
- **They're richer than plots but out in the open,** often toward the nests.
- **Explore rewards and wandering heroes find them,** and a found patch shows on the minimap.
- **Folk work a patch only within 12 squares of a Hold building,** so the choice is whether to build out toward it, and how to guard it.

## A roomier map

- **Bigger:** the first scenario's map grows from 100 by 45 squares to about 140 by 70, so a walk from the Hall to Gorf's Hollow takes about 40% longer. The tests check the game still fits 30 to 60 minutes.
- **The Hold starts in a wide clearing,** with room for about twenty buildings before it has to spread.
- **The first nest is about 30 squares away,** not 19.
- **More open meadow** between places, with fewer reed beds, so the map reads as places with space between them, and wild patches sit in that space.
- **The minimap** shows the whole map at one pixel for every two squares, so it still fits its corner.
- **Starfall's heath** gets the same treatment.

A bigger map makes it harder to see what's happening, so the jump-to-event control and the minimap pings come first.

## Starfall

All of the above applies: assaults, calling home, watch stumps, bubbles, the end account. In Starfall an assault's favourite target is the Star Pond. Its own pressure, the thieves and the Lighting, stays as built.

## Build order

1. **The decisions test:** the bad Elders and the one-lever-less steady Elders, run on v1 as it is, for a baseline.
2. **Signals:** less noise, jump to an event, bubbles, why heroes pass, progress, the end account. These don't change balance, and they make the next playtests readable.
3. **Stakes:** Gorf's assaults replace the raid timetable, and the map's marks.
4. **Defence:** calling home, refuge, watch stumps.
5. **Spots:** fern beds and wild patches.
6. **The map.**
7. **Tune** until the gates pass. Then run a fresh-player test that asks: why did you win or lose, and which decision mattered most? If the player can't name it, the signals aren't done.

## Open choices, as Henry answered them

Henry reviewed this on 2026-11-29 and took every default, except that there's no dawn report for now (it's been taken out of this draft). So:

1. **Assaults:** a few big ones provoked by what you do.
2. **Calling home:** a lever you use.
3. **Bubbles:** everyone, eight at most on screen.
4. **Watch stumps:** kept by a newt.
5. **Resource spots:** fern beds and wild patches.
6. **Map size:** about 140 by 70.
7. **Axolotls regrowing:** the Elder's switch.
8. **New enemies:** none yet; wait for a playtest.
