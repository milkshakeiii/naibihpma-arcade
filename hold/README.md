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
| Call the heroes home (document 07) | CALL, with nothing selected or the Hall or Chorus Log selected | C |
| Regrow the fallen at the Star Pond | REGROW on the Star Pond | R |
| Go to where the news happened | click the top line | J (again for the news before) |
| The Ancient Magic | the wand icon | F4, then 1 to 5 |
| Heroes, folk, rewards, log | the screens icon | F5, F6, F7, F8 |
| Pause | the pause icon | P or Space |
| Speed: 1X, 2X, 4X, 8X | the fast icon, a step faster each click, then back to 1X | F3 |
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
- **Costs:** the Spawning Pool costs 150 dew and the Olm's Cave 120 (since raised: see "Prices" below).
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
- **The bar shows the Hall's free dew,** what the Elder can spend. A building site sets its whole cost aside where it's built from until all of it is there, and newts on their way to fetch dew set theirs aside. The Hall's panel shows what's set aside ("30 DEW (20 SET ASIDE)"), and a refused reward, puddle or spell says so ("ONLY 10 DEW IS FREE. 20 IS SET ASIDE FOR SITES AND CARRIERS."). Puddles and spells now spend only free dew, as rewards always did. (Since replaced by one convention for showing dew: see "Reading the game".)
- **Fixed: a site destroyed by raiders kept its dew set aside for the rest of the game.** It now gives it back.
- **Heroes clear leech pools near the Hold by habit:** a toad, at 2% each time it chooses, and a bullfrog near its pool, at 10%, with at most two at a pool. A pool now stands five to eight minutes rather than until a goliath frog comes.
- **A cleared pool keeps new ones away for 10 minutes,** as document 03 says. It was never set, so a new pool could appear within the minute. Document 03's goliath frogs filling pools for good isn't built yet.
- With these, the first scenario's ten seeds: eight won (36 to 74 minutes), two unfinished, none lost. Starfall: all ten won, at 26 to 50 minutes.

Making is now visible, in both scenarios. When a workshop finishes an item, the item's icon rises from the workshop's front, and a quiet tap plays if it's on screen. The first of each kind the Hold didn't start with is told in the log ("CINDER MADE THE HOLD'S FIRST IRON SPEAR."). Messages now say "AN" before a vowel ("BOUGHT AN IRON SPEAR"). None of this changes the rules.

With these fixes, the first scenario's ten seeds: six won (42 to 72 minutes), three unfinished at 75, one lost at 27.

Starfall with the scripted Elder (`cargo run --release --bin probe -- --starfall`):
- **Steady:** lit the Pond on all ten seeds, at 26 to 50 minutes, mostly 26 to 32 (after the leech changes; 20 to 44 before). Since document 07, see "Stakes and signals" below.
- **No rewards:** never won in 75 minutes.
- **Idle:** lost the Hall on two of five seeds.

## Stakes and signals (document 07)

Built on 2026-11-29 to document 07's defaults, without the dawn report, as Henry decided. In both scenarios:
- **Gorf's assaults replace the raid timetable.** Gorf declares one a day ahead when the Hold clears a nest, reaches 8, 12 or 16 buildings, or a hero reaches the Hollow's ground. If two days pass with none of those, he grows bold and sends one at the Hall. A dotted line runs from the nest to the named target, with the number of herons and a countdown. Afterwards a pennant (held) or a heron's feather (fell) stays on the map.
- **Defence:** CALL HOME (C) has the Chorus Toad call every hero within 40 squares back, once per half-day. Watch stumps (from the Hall: 6 fungiwood and 2 cap ingots, and since "Prices" 45 dew) hold a newt who slings at anything hostile within 5 squares, harder and with poison if the stump keeps a venomiron catapult. Raiders go for a stump first. Folk run to the nearest refuge: home, the Hall or a stump.
- **Signals:**
  - **News stays on the top line:** deaths of heroes, buildings lost, lairs destroyed, assaults, finds. Click it, or press J, to go there; J again steps back through earlier news. The minimap pings where each happened.
  - **Routine lines go only to the log:** rewards taken, level-ups, purchases, falling stars.
  - **Speech bubbles with one icon:** alarm, skull (too dangerous), dew (wants more), flag, spear, running feet, heart, sun, and an item's own icon. They show for two seconds when something changes, at most eight on screen.
  - **The reward panel** keeps its reasons after someone takes it.
  - **The first scenario's goal line** shows nests cleared and the Hollow's health.
  - **The end card** names what decided the game.
- **Spots:** fern beds (from the Hall, 10 dew and since "Prices" 30, 3 ferns, on damp ground), and nine wild patches per map under the fog. Exploring finds them, and folk work them within 12 squares of a Hold building.
- **The map** is 140 x 70, with the Hold in a wide clearing and the first nest 30 squares away. The minimap is one pixel for two squares.
- **The Star Pond regrows the fallen only when its REGROW switch is on** (off at the start), for every hero, not only axolotls. With it off, a husk at the Pond rests there after a while (see "Prices").

Where the build differs from document 07, found while tuning:
- **A blow on a lair gives 1 experience,** and the lair's worth, (difficulty − 9)² x 8, is shared among its attackers when it falls. Before, each blow gave the whole (difficulty − 9)², up to a level a blow, and random play won.
- **Assaults grow:** 1 heron, plus one for every two standing nests, plus two for each assault already sent. From the fifth assault on, Gorf aims at the Hall and each assault grows by one more. A bold assault brings two extra. Each assault's herons are a level stronger than the last's, from 2 up to 6.
- **Heroes come unasked to fight raiders within 15 squares, not 25.** Further off, only CALL HOME brings them, which is what made calling matter.
- **The bubble is 13 x 14 with a 9 x 9 icon,** so item icons go straight in.

The decisions test (`bin/probe --ten`, with `--idle`, `--random`, `--heroes`, `--sprawl` or `--without=guard|call|stumps|gear`), ten seeds each, won / lost / unfinished at 75 minutes:

| Elder | First scenario | Starfall |
|---|---|---|
| Steady | 9 / 0 / 1 (39 to 62 minutes) | 8 / 0 / 2 (32 to 62 minutes) |
| Does nothing | 0 / 10 / 0 | 0 / 10 / 0 |
| Random | 2 / 3 / 5 | 1 / 3 / 6 |
| Heroes only | 0 / 10 / 0 | 2 / 6 / 2 |
| Sprawl | 0 / 10 / 0 (39 buildings lost) | 5 / 4 / 1 |
| Steady without Guard | 6 / 2 / 2 | 10 / 0 / 0 |
| Steady without CALL HOME | 9 / 1 / 0 | 10 / 0 / 0 |
| Steady without stumps | 9 / 0 / 1 | 7 / 0 / 3 |
| Steady without gear | 4 / 1 / 5 | 4 / 4 / 2 |

For comparison, before document 07 random play won 5 and 10 of 10, and doing nothing survived 75 minutes on 4 of 5 and 5 of 5.
- **Gates passed:** doing nothing always loses, and the steady Elder wins about 9 of 10. In the first scenario, heroes-only and sprawling plans lose. Gear and Guard decide games.
- **Not yet:** random play loses fewer than half its games and leaves about half unfinished. CALL HOME and stumps change little for the scripted Elder, and in Starfall Guard and CALL don't help it. Sprawling is a fair plan in Starfall, because folk carry stars near any Hold building.

Fixed after a fresh-player test of this build:
- **Nests are named by distance and side,** "THE NEAR NORTH NEST" to "THE FAR SOUTH NEST". Compass names gave four nests the same one, so a nest seemed to attack after it was destroyed.
- **News that comes while other news is new waits its turn.** The first assault's warning had been overwritten in the same frame.
- **Long top lines go on two lines.** The log wraps long lines instead of cutting them.
- **A hero's death says what lair it was by:** "A HERON TOOK PIP BY THE NEAR NORTH NEST."
- **The goal line says where the Hollow is until it's found:** "THE HOLLOW: FAR EAST, NOT YET SEEN".
- **The view jumps quickly** across the bigger map (it crawled 12 pixels a frame).
- **A one-off hint explains the bubbles** the first time a hero refuses a reward.
- **The assault label stays on screen,** and the watch stump's and fern bed's descriptions fit the build menu.

And after a second fresh-player test:
- **Losses say by what and where:** "A HERON DESTROYED THE IRONCAP CAVE TO THE NORTH-EAST." A destroyed lair names the hero who did most of it: "PIP DESTROYED THE LONE NEST."
- **The assault label stays below the goal line,** and "J: GO THERE" goes when its news does.
- **A reward's panel counts the willing** ("8 WILLING, 4 WANT MORE"); raising one used to make the willing vanish into "NOBODY HAS SEEN IT YET".
- **A building's residents read "4/5 HOME",** not like health.
- **Fixed, older:** an aimed spell stayed in aiming mode after it was cast.

What that test still found, not yet acted on:
- **Dew piles up** past 1,000 with nothing worth buying, in both tests. The scripted Elder runs short because it spends on rewards, but a new player doesn't.
- **The nests are a "too weak" wall early,** and herons by the nests take heroes, so a newcomer made little progress in 27 minutes (1 and 4 of 7 nests cleared).
- **The Star Pond's deep pond and the caves' rock are hard to find** on the bigger map.

## Prices (after document 07)

Henry asked on 2026-11-29 whether buildings cost enough and whether regrowing a hero costs dew. I measured ten games of each scenario with the steady scripted Elder, and the answer was no.
- **Buildings:** a whole town's dew came to about 5 minutes of income (about 70 to 145 dew a minute), in games of 40 to 60 minutes. Six buildings cost no dew at all.
- **Rewards aren't a sink.** Heroes spend their purses in the Hold's shops, and the takings go back to the Hall.
- **Deaths were cheap.** A new hero cost 10 dew, about 7 seconds of income. Regrowing cost 10 dew a level.
- **So dew piled up.** The Hall ended 17 of the 20 games with over 1,000, and up to 9,200.

What changed, in both scenarios:
- **Buildings cost three times the dew,** and every one has a dew price: Twig Loft, Ember Log, Newt House, Fern Bed and Fairy Ring 30; Watch Stump 45; Burrow, Morel Cave, Ironcap Cave, Shell Forge and Cauldron 60; Star Pond 75; Toad Hall 90; Chorus Log and Daot's Grotto 150; the Olm's Cave 360; the Spawning Pool 450. Other materials are unchanged.
- **Hatching a hero costs 40 dew** besides its 10-dew purse, so 50 in all, waited for at its home. A home's panel shows the wait: "NEXT TOAD: 20/50 DEW". Folk still cost 5.
- **Regrowing costs 30 dew a level,** set aside at the Star Pond one husk at a time. A set-aside may go past the Pond's stock limit, so a high-level hero can come back. The old stock level stopped at 250, and a hero above level 8 would have waited for good.
- **The Hall starts with 200 dew,** not 100. The guided start's Ironcap Cave line quotes its real price, and a test keeps them in step.
- **Fixed: a husk at the Star Pond with REGROW off stayed there for good.** Its home still counted it as alive, so no replacement ever hatched, and the Hold's heroes dwindled. REGROW is off at the start. With REGROW kept off, 7 to 15 husks waited at the Pond on four of five seeds, and 3 or 4 heroes were left at 45 minutes. A husk at the Pond now rests there after its usual time (3 minutes plus 20 seconds a level, from when it arrives), and its home hatches a new hero. Its panel says how long is left and what regrowing would cost. Two tests cover it.

The scripted Elder had to change too, because it couldn't play under scarcity:
- **It doesn't wait on a building it can't get yet,** such as the Star Pond without a Sun Orb, or a building whose source isn't built. It used to stop building altogether while the dew piled up.
- **It keeps 60 dew free for rewards** when it orders a building. A site sets its whole price aside at once, so rewards stopped and the Hold fell.
- **It orders a watch stump only with cap ingots to hand or an Ironcap Cave.** A stump site without ingots waited for ever and held up every other site.
- With the old prices, these changes take the steady Elder from 10 to 7 of 10 won in the first scenario. Its other three games: one lost, two unfinished.

Price levels tried, steady Elder, first scenario, ten seeds (buildings x the old dew, then the hero and regrow prices):

| Prices | Won / lost / unfinished | Median free dew at 30 minutes |
|---|---|---|
| Old (x1, 0, 10 a level) | 7 / 1 / 2 | 1,056 |
| x2, 30, 20 | 4 / 2 / 4 | 806 |
| **x3, 40, 30 (chosen)** | **5 / 3 / 2** | **460** |
| x4, 60, 30 | 1 / 4 / 5 | 39 |

At x4 with 60 a hero the Hall is empty from the fifth minute, rewards stop, and replacing the dead costs more than every building together.

Median free dew in the Hall at 10, 20, 30, 40 and 50 minutes, in the games still going:

| Elder | Old prices | New prices |
|---|---|---|
| Steady, first scenario | 416, 917, 1,056, 687, 1,262 | 96, 355, 460, 112, 89 |
| Slow (acts once a minute), first scenario | 308, 786, 1,404, 1,635, 1,691 | 91, 397, 753, 195, 86 |
| Steady, Starfall | 446, 1,234, 2,028, 3,467, 5,010 | 102, 243, 352, 497, 1,860 |

The decisions test at the new prices, won / lost / unfinished at 75 minutes, with document 07's results in brackets (those were the older bot at the old prices):

| Elder | First scenario | Starfall |
|---|---|---|
| Steady | 5 / 3 / 2 (9 / 0 / 1) | 8 / 0 / 2 (8 / 0 / 2) |
| Does nothing | 0 / 10 / 0 (0 / 10 / 0) | 0 / 8 / 2 (0 / 10 / 0) |
| Random | 0 / 9 / 1 (2 / 3 / 5) | 2 / 3 / 5 (1 / 3 / 6) |
| Heroes only | 0 / 10 / 0 (0 / 10 / 0) | 2 / 8 / 0 (2 / 6 / 2) |
| Sprawl | 0 / 10 / 0 (0 / 10 / 0) | 6 / 4 / 0 (5 / 4 / 1) |
| Steady without Guard | 0 / 9 / 1 (6 / 2 / 2) | 7 / 3 / 0 (10 / 0 / 0) |
| Steady without CALL HOME | 3 / 2 / 5 (9 / 1 / 0) | 8 / 0 / 2 (10 / 0 / 0) |
| Steady without stumps | 3 / 4 / 3 (9 / 0 / 1) | 7 / 1 / 2 (7 / 0 / 3) |
| Steady without gear | 0 / 10 / 0 (4 / 1 / 5) | 3 / 6 / 1 (4 / 4 / 2) |

- **Better:** in the first scenario every bad plan now loses or stalls, and taking away any one lever (Guard, CALL HOME, stumps, gear) costs the steady Elder games. Random play no longer wins there.
- **Harder and longer:** the steady Elder wins only half the first scenario, at 40 to 74 minutes. Two of its three losses came after the hour, when Gorf's assaults had grown: the Hold grows more slowly, but Gorf's clock didn't slow with it.
- **Not yet:** Starfall's Hall still fills after 40 minutes; it earns more and has less to buy. CALL HOME and stumps still change little there, and sprawling still wins 6 of 10.

## Reading the game (after Henry's notes, 2026-11-29)

Henry asked for these after playing the new prices:
- **Resource spots can be selected.** Click a fern, morel, ironcap, toadstool or puffball. The panel gives:
  - its name: wild, a building's, or a planted bed
  - what a pick gives, as an icon and a number
  - what it's doing: growing and how far, ripe, picked and when it's back, or empty
  - if it isn't growing, why: not damp, not night, a dry spell, or Gorf's curse
  - who picks it, and whether a wild patch is in the Hold's reach

  The growth rules and the panel share one function, so the panel can't drift from the rules.
- **The build menu states facts instead of selling.** Each building gets one row:
  - its name, and what blocks it in red ("ONLY ONE", "NEEDS A SUN ORB")
  - its price as icons and numbers, red where the Hold hasn't got enough (dew against the free dew)
  - up to two lines of facts read from the game data, each led by a verb and separated by dots: HOUSES, GROWS, PLANTS, MAKES (icons, with names when they fit), CASTS, and the few jobs data can't say ("CALLS HEROES HOME", "REGROWS FALLEN HEROES", "SLINGS AT RAIDERS", "A REFUGE"), then where it goes ("UNDER CLIFFS", "ON THE DEEP POND", "ON DAMP GROUND")

  A building with nothing in stock shows the same facts in its panel. The old one-line descriptions, such as "LEADS TO IRON", are gone. A test checks that every building's facts fit.
- **Dew has one convention.** The bar and the Hall's panel show the dew icon, the free dew, and the dew set aside in dim brackets: "29 (45)". A one-off line explains the brackets the first time dew is set aside. Refusals just say "NOT ENOUGH DEW: 30 NEEDED". A reward's panel shows its dew as an icon and number beside its title.
- **Progress towards a price has one convention.** A site shows "MATERIALS AT THE HALL", and a home waiting to hatch shows "NEXT TOAD". Under that label, each thing is an icon with have/need.
- **Four speeds:** 1X, 2X, 4X and 8X. The fast icon and F3 step through them and back to 1X. The speed shows under the minimap, beside the day, when it isn't 1X.

## Sites in order (Henry, 2026-11-29)

Henry saw dew spread across building sites, and asked that it, and every other material, go to sites in the order they were placed.

Before, a site's materials gathered in one shared pile at the building it's built from:
- **Completion:** any site whose whole price was in that pile finished, so a later, cheaper site could jump the queue.
- **Carriers** brought things to whichever building wanted something nearest to them, so sites built from different buildings filled side by side.
- **The site panel** showed the whole pile against each site, so two waiting sites looked as if they each had it.

Now:
- **Each site has a share of the pile, item by item,** given out in the order the sites were placed. A later site gets only what the earlier ones don't need. A site finishes when its share is all of its price. Set-asides that aren't for sites (a hatching, a regrowing, a carrier's pickup) come before sites, as they did. The function is `World::site_shares`.
- **Carriers keep their usual priorities** (buildings with something set aside first, nearest first, then stock levels). A building is brought a site's material only when its site is first in line for that material. Carriers that served sites ahead of everything else starved hatching and gear deliveries: the steady Elder then won 0 to 1 of 10.
- **The site panel shows its own share** as icons with have/need. If other sites are ahead of it, the panel says so: "2 SITES AHEAD OF IT".
- Two tests cover it: a later, cheaper site doesn't finish first, and a carrier standing by a later site's source still brings the earliest site's dew.
- **A site whose building is destroyed** waits at the nearest standing building of that kind, and sets its price aside there. With none standing, its panel says "ITS TOAD HALL WAS DESTROYED. IT WAITS FOR A NEW ONE." Found by Henry, 2026-11-29: a Cauldron sat at 1 of 5 cap ingots beside ripe ironcaps. The site was still tied to its destroyed Toad Hall, so nothing was carried for it. The picked ingots lay on the ground, and since lying ingots count against what the Hold wants, the caecilians stopped picking. A rebuilt Toad Hall is a new building, so it didn't help. In the bog, wisps take the Toad Hall on most first nights. A test covers it.

The decisions test with the queue, won / lost / unfinished, with the run before it in brackets:

| Elder | First scenario | Starfall |
|---|---|---|
| Steady | 6 / 3 / 1 (5 / 3 / 2), won at 37 to 74 minutes | 8 / 0 / 2 (8 / 0 / 2) |
| Does nothing | 0 / 10 / 0 (0 / 10 / 0) | 0 / 8 / 2 (0 / 8 / 2) |
| Random | 0 / 10 / 0 (0 / 9 / 1) | 2 / 1 / 7 (2 / 3 / 5) |
| Heroes only | 0 / 10 / 0 (0 / 10 / 0) | 2 / 8 / 0 (2 / 8 / 0) |
| Sprawl | 0 / 10 / 0 (0 / 10 / 0) | 5 / 5 / 0 (6 / 4 / 0) |
| Steady without Guard | 0 / 7 / 3 (0 / 9 / 1) | 8 / 2 / 0 (7 / 3 / 0) |
| Steady without CALL HOME | 3 / 2 / 5 (3 / 2 / 5) | 8 / 0 / 2 (8 / 0 / 2) |
| Steady without stumps | 2 / 6 / 2 (3 / 4 / 3) | 6 / 1 / 3 (7 / 1 / 2) |
| Steady without gear | 0 / 10 / 0 (0 / 10 / 0) | 3 / 6 / 1 (3 / 6 / 1) |

## RockCollector's combat, restored (Henry, 2026-11-29)

Document 08's reviewer found that fights were decided by things the port had left out of RockCollector's combat (`GAME_RULES.md`, sections 13 and 14). Henry asked for just those omissions to be put back, with nothing invented:
- **Enemies strike with their own weapons,** as Testario's skeletons and ghouls carry axes. Beaks, snake bites, pecks and jaws are melee weapon strikes, rolled against Defence (blocked), no longer weaponless strikes against Resistance. On buildings they start at RockCollector's melee multiplier of 2, not 1. This is a flag on those four abilities (`AbilityInfo::natural`), rather than items in the creatures' gear, so beaks can't be stocked, bought or dropped.
- **Only the Hold gains experience and skill.** Foes keep the level and skills they hatched with, demolition included. The Hold's own cap that stopped enemies at level 6 is gone with it.
- **Skill bonuses by kind of creature** (RockCollector's creature type bonuses) replace the turtle's single shell number. The turtle gets +6 to Defence, Dodge and Resistance, the v1 build's value; Testario's Ghoul has +10.
- **A kill teaches the skill the killing blow used.** It used to teach the first weapon the hero carried, so a toad's spear never learned and an axolotl's Energy never grew.
- **Condition protection from worn items and active conditions** joins the roll against a harmful condition: 10 + level + the guarding attribute + these. No item or condition gives any yet, as in RockCollector's Tribling data. The snakes' immunity to newt poison stays its own rule (document 03).

What it did, from a strike log of six first-scenario games (before, then after):

| Strikes | Before | After |
|---|---|---|
| Herons on toads | 50% hit | 12% |
| Herons on axolotls | 6% | 32% |
| Herons on bullfrogs | 35% | 6% |
| Herons on newts | | 15% |
| Turtles on toads | 74% | 17% |
| Turtles on axolotls | 9 to 12% | 22% |
| Toads' slings on herons, level 7 and up | 51% | 64% |
| Axolotls' lightning on turtles, level 4 and up | 13 to 15% | 48% |

- **Armour counts, and foes no longer harden.** Turtles don't learn Resistance from blocks, so light keeps working on them.
- **The walls moved; they're still there.** RockCollector gives experience for every block, and foes' attack skills no longer grow. So whoever blocks best now climbs: the top toad reached level 40, a newt 42, the Chorus Toad 37 (axolotls 27). Under RockCollector's rules the lever against this is the foes' numbers, such as creature type bonuses to their attack skill, like the Ghoul's +10 to axes. That's tuning, not yet done.

The decisions test, won / lost / unfinished, with the run before this change in brackets:

| Elder | First scenario | Starfall |
|---|---|---|
| Steady | 5 / 1 / 4 (6 / 3 / 1) | 8 / 0 / 2 (8 / 0 / 2) |
| Does nothing | 0 / 10 / 0 (0 / 10 / 0) | 0 / 6 / 4 (0 / 8 / 2) |
| Random | 0 / 9 / 1 (0 / 10 / 0) | 3 / 1 / 6 (2 / 1 / 7) |
| Heroes only | 0 / 8 / 2 (0 / 10 / 0) | **8 / 1 / 1** (2 / 8 / 0) |
| Sprawl | 0 / 8 / 2 (0 / 10 / 0) | **9 / 1 / 0** (5 / 5 / 0) |
| Steady without Guard | 2 / 5 / 3 (0 / 7 / 3) | 10 / 0 / 0 (8 / 2 / 0) |
| Steady without CALL HOME | 5 / 0 / 5 (3 / 2 / 5) | 9 / 0 / 1 (8 / 0 / 2) |
| Steady without stumps | **8 / 0 / 2** (2 / 6 / 2) | 9 / 0 / 1 (6 / 1 / 3) |
| Steady without gear | 0 / 10 / 0 (0 / 10 / 0) | 6 / 0 / 4 (3 / 6 / 1) |

- **Starfall got easy.** Its threat is herons, and herons now hit armoured heroes about one time in eight, so a Hold that only hatches heroes wins 8 of 10 and sprawling wins 9. Decisions barely matter there now.
- **In the first scenario,** bad plans still lose. But the steady Elder leaves four games unfinished: it holds every assault and then stalls at the Hollow, where turtles keep hatching while the heroes kill them. Without stumps it does better (8 won). Stumps cost cap ingots and fungiwood that would otherwise become gear.
- **The test `doing_nothing_loses_and_the_steady_elder_wins` fails** (the steady Elder won 1 of seeds 1 to 3). It's left failing until the numbers are tuned.
- **Next:** tune the foes' numbers within RockCollector's rules, chiefly attack bonuses for herons and turtles by kind, as the Ghoul has for axes. Then rerun this table.

## Foes that need countering, and Gorf's forces (Henry, 2026-11-29)

Henry pointed out that after RockCollector's combat came back, every foe struck the same way. Beaks, bites, pecks and jaws were all melee weapon strikes against Defence, so armour answered everything. He asked for a mix that needs countering, built together with document 08's forces. Only RockCollector's three strikes and its skill bonuses by kind are used.

**Each foe strikes one way and is strong in one defence:**

| Foe | Strikes with | So the Hold needs | Strong in (skill bonus) | What beats it |
|---|---|---|---|---|
| Heron | beak: melee, its own weapon (+2 Spears) | Defence: armour, Constitution | Dodge +6 | spears, shovels, light |
| Snapping turtle | jaws: melee, its own weapon | Defence | Defence +10, Resistance +4; no bonus to Dodge (slow) | slings, light |
| Crow | dropped stones: ranged, its own weapon (range 3) | Dodge | Dodge +4, with its Dexterity | light |
| Snake | bite: weaponless, as the Triblings' Bite | Resistance: Wisdom | Resistance +6 | slings, spears, shovels |
| Wisp | chill (new): weaponless | Resistance | Defence +10, Dodge +10 | light only |
| Gorf | spells: weaponless | Resistance | +6 to all three | many heroes |

- **Heroes split by their attributes.** Toads and bullfrogs have Constitution and armour against beaks and jaws, but little Wisdom against bites and chills. Axolotls are the reverse.
- **Heroes know what they can hurt.** A strike that would hit only on a natural 20 doesn't count. A hero won't pick a fight it can't win that way, and passes on such a reward: "CAN'T HURT IT", with the skull bubble.
- **A foe's panel says what beats it,** worked out from its three defences: "LIGHT WORKS BEST".
- **Crows now fight.** They pelt whoever struck them in the last 20 seconds, and anyone at their roost. Before, they never attacked.

**Gorf's forces.** Each assault is one force, chosen by what provoked it:
- **Clearing a nest** brings a heron flight from another nest.
- **The Hold's growth** (8, 12 and 16 buildings) brings a wisp procession from a Gorf's Stone, if one stands, else herons.
- **A hero on the Hollow's ground** brings a turtle column.
- **A bold assault,** after two quiet days, is the force the Hold has the fewest heroes able to hurt.

How each force works:
- **Herons** come by day, as before.
- **A turtle column** marches from the Hollow at 20 ticks a square, a quarter the size of a heron flight. Gorf's recall leaves it alone.
- **A wisp procession** comes only at night and haunts its target till dawn. While its wisps are there, the building hatches nothing, crafts nothing, and nothing is carried in or out. They drink its dew and chill anyone close. It holds only if the wisps are broken before dawn ("THE TOAD HALL IS FREE: THE WISPS ARE BROKEN"), else "THE WISPS HAUNTED THE TOAD HALL TILL DAWN".
- **Declarations name the force,** and the first one of each kind says what beats it: "GORF'S STONE WILL SEND 8 WISPS TO HAUNT THE IRONCAP CAVE TOMORROW AT DUSK. WISPS: LIGHT WORKS BEST."
- **The map label** names the force: "6 HERONS IN 1:55", "6 WISPS HAUNTING".
- **A haunted building's panel** says so: "HAUNTED BY 6 WISPS".

**Tuning, and changes to the scripted Elder:**
- **Herons' beaks get +2 to Spears.** Without it, herons hit armoured heroes about one time in eight, and Starfall was won by doing anything (10 of 10). With +4, too many heroes died.
- **Turtle columns are a quarter of a heron flight.** At a third, six shelled turtles broke the Hall.
- **The steady Elder withdraws a reward nobody would take at any price** after two minutes. It used to sit on an untaken turtle reward for the rest of the game, its dew tied up, and never reached the Hollow.
- **The steady Elder no longer posts Explore rewards within 15 squares of the Hollow.** It had kept sending heroes past the Hollow to look for nests, and turtles took 36 heroes there in six games.

Four tests cover it:
- each foe strikes against its own defence
- only light hurts a wisp, and heroes know it
- Gorf sends the force that was provoked
- a haunted building stops working until its wisps are broken

The decisions test, won / lost / unfinished, with the run before (RockCollector's combat restored, every foe melee) in brackets:

| Elder | First scenario | Starfall |
|---|---|---|
| Steady | 6 / 1 / 3 (5 / 1 / 4) | 8 / 0 / 2 (8 / 0 / 2) |
| Does nothing | 0 / 10 / 0 (0 / 10 / 0) | 0 / 5 / 5 (0 / 6 / 4) |
| Random | 0 / 2 / 8 (0 / 9 / 1) | 1 / 2 / 7 (3 / 1 / 6) |
| Heroes only | 0 / 7 / 3 (0 / 8 / 2) | 2 / 8 / 0 (**8** / 1 / 1) |
| Sprawl | 0 / 10 / 0 (0 / 8 / 2) | 1 / 9 / 0 (**9** / 1 / 0) |
| Steady without Guard | 3 / 7 / 0 (2 / 5 / 3) | 6 / 1 / 3 (10 / 0 / 0) |
| Steady without CALL HOME | 7 / 1 / 2 (5 / 0 / 5) | 7 / 0 / 3 (9 / 0 / 1) |
| Steady without stumps | 7 / 1 / 2 (8 / 0 / 2) | 8 / 0 / 2 (9 / 0 / 1) |
| Steady without gear | 0 / 10 / 0 (0 / 10 / 0) | 4 / 5 / 1 (6 / 0 / 4) |

- **Better:** in Starfall, the bad plans lose again; heroes only and sprawling had won 8 and 9 of 10. Gear and Guard decide games in both scenarios.
- **Not yet:**
  - The steady Elder wins 6 and 8 of 10. By Henry's later rule, that's fine for these first two scenarios but isn't a target: a simple fixed plan shouldn't do well in later ones. What's missing is a smarter Elder that clearly beats it (document 08, "The decisions test").
  - Random play in the first scenario mostly stalls (8 unfinished) rather than losing.
  - CALL HOME and stumps still don't help the scripted Elder.
  - The steady Elder never prepares for the force that's declared. It doesn't hatch axolotls for a procession or stock slings for a column. That's the next thing to teach it, and the decisions test for counters (an Elder that prepares against one that doesn't) needs it.

## Gorf's bog (document 09)

The third scenario, a harder one, built with document 09's defaults. Pick it on the title screen (MAP: BOG).

**Goal:** break the Sunken Citadel, in deep water in the middle of the bog.

**Gorf's eye.** A line at the top shows, for each force, how many rounds the Hold's heroes would need to beat one of that force's assaults: "GORF'S EYE: HERONS 45 · TURTLES 18 · WISPS 99+". NEVER means nothing of yours can hurt it. Gorf always sends the slowest one, drawn in red, and the declaration says why: "GORF'S EYE: NOTHING OF YOURS CAN HURT HIS WISPS."

**Forces:**
- Everything sets out from the citadel, its own garrison first. A held assault leaves its towers or gate empty until it hatches more.
- **Assault size** is 2, plus 1 for each standing nest or stone, plus 2 for each of the last three assaults not held. It never grows with time alone.
- **Wisps:** a building haunted till dawn is lost. The Hall haunted till dawn ends the game.
- **The curse:** the citadel's curse spreads 3 squares for each assault not held, and pulls back 3 for each one held and each stone felled.

**The answers:**
- **Herons** (Dodge +6): spears, shovels, light.
- **Turtles** (Defence +10, and Resistance +10 in the bog): slings; light only through blinding.
- **Wisps** (Defence and Dodge +10): light only. Each light strike burns a dew from the Star Pond. When it runs dry the light goes out, and that's in the news.

**The Hold's start:**
- the Hall, Burrow, Twig Loft, Chorus Log, Toad Hall and the Star Pond
- 150 dew and one Sun Orb
- two sling toads, Pip and Bufo
- every outlying lair holds a Sun Orb, so clearing lairs is how the Hold gets more light

**The bog** is a new map, drawn by a map agent. The Hold starts on a low island in the west. Reed islands are joined by shallows. The citadel is reached by three causeways across deep water. Deep water stops walkers; only axolotls, the Olm and turtles swim it, twice as fast as they walk.

**Habits:**
- spear toads look for herons by day
- axolotls hunt wisps round the Hold at night while the Pond has dew
- herons fish folk wading in the shallows first

**Showing why:** every strike that misses shows BLOCK, DODGE or RESIST over its target.

**The citadel** has 2400 health, against the Hollow's 400. Practised heroes demolish about 10 a second each, so at 600 it fell in under a minute. Its garrison (3 herons, 3 turtles, and wisps at night) hatches at the strength of Gorf's current forces. While struck, it hatches four times as fast.

**The decisions test,** on 30 seeds (1 to 30), as won / lost / unfinished:

| Elder | Bog | Gate |
|---|---|---|
| Smart: steady-plus, keeps both answers stocked, feeds the Pond, pushes when the eye finds nothing slower than 8 rounds and its heroes average level 6 | 18 / 7 / 5 | 6 in 10 or more: **met (60%)** |
| Steady plus one rule: raises the answer to the declared force | 19 / 6 / 5 | 3 in 10 or fewer: **not met (63%)** |
| Steady | 11 / 14 / 5 | 3 in 10 or fewer: **not met (37%)** |
| Builds everything, feeds nothing | 4 / 25 / 1 | met (13%) |
| Does nothing | 0 / 30 / 0 | met |
| Random | 0 / 30 / 0 | met |

- **Not yet:**
  - **Reading only the declaration is enough.** A day's warning is long enough to hatch an axolotl once the Hold has an orb. The smart Elder's extra rules don't beat plain steady-plus. Hatching axolotls ahead, to keep three, lost more: each hatch spends its price and purse before the first night, when dew is shortest.
  - **Smart wins come too early,** from minute 23. The gate asks for 45 to 70.
  - **Walls:** practised heroes reach levels 30 to 44 and then block, dodge or resist up to 93% of strikes. The gate is 75%. Dodge and Defence grow with every use, while Gorf's foes stop at level 6. The Hollow has the same problem.
  - **Dew:** a Hold's free dew at 30 minutes has a median of 180 to 650, depending on the Elder. The gate is under 300.
  - No fresh-player test yet.

## Blocking teaches nothing (Henry, 2026-11-30)

RockCollector gave a defender practice and experience for every strike it blocked, dodged or resisted. Here that made walls:
- practised toads reached Defence 26 to 68 and level 57
- they avoided up to 93% of strikes
- the late game was safe whatever the scenario

Henry said: "let's do it. the game needs to be harder, anyway." Now a block, dodge or resist teaches nothing. A hero's defences come from its attributes, level, gear and conditions. It still learns from its own strikes, its kills and its work.

**Measured after the change:**
- By 45 minutes no hero is above level 15.
- In the bog, the hardest hero to hit avoids 44 to 62% of strikes. The gate is 75%.

**Heroes' panels show experience.** A yellow bar under the health bar fills towards the next level, which takes the level squared in experience. The heroes list (F5) has the same bar in an XP column.

**The decisions tests,** won / lost / unfinished, with the run before in brackets:

| Elder | First scenario (10 seeds) | Starfall (10) | Gorf's bog (30) |
|---|---|---|---|
| Steady | 1 / 9 / 0 (6 / 2 / 2) | 6 / 0 / 4 (8 / 0 / 2) | 6 / 19 / 5 (11 / 14 / 5) |
| Smart | | | 21 / 5 / 4 (18 / 7 / 5) |
| Steady plus one rule | | | 19 / 9 / 2 (19 / 6 / 5) |
| Builds everything | | | 3 / 27 / 0 (4 / 25 / 1) |
| Does nothing | 0 / 10 / 0 | 0 / 9 / 1 | 0 / 30 / 0 |
| Random | 0 / 4 / 6 | 1 / 4 / 5 | 0 / 30 / 0 |
| Heroes only | 0 / 10 / 0 | 0 / 10 / 0 | |
| Sprawl | 0 / 9 / 1 | 0 / 10 / 0 | |
| Steady without Guard | 0 / 10 / 0 | 6 / 3 / 1 | |
| Steady without CALL HOME | 0 / 6 / 4 | 6 / 0 / 4 | |
| Steady without stumps | 2 / 8 / 0 | 7 / 0 / 3 | |
| Steady without gear | 0 / 10 / 0 | 2 / 8 / 0 | |

- **Harder everywhere.** The first scenario's steady Elder wins 1 of 10, losing at 44 to 68 minutes, usually with every assault held: 10 to 25 of its heroes die each game. After the Toad Hall's dew stock went, it won 1 of 30. A simple heuristic needn't be able to win every map (Henry, 2026-11-30), so the test for the first scenario now checks only that doing nothing loses.
- **In the bog the gap opened:**
  - The steady Elder fell to 20%, which now meets its gate of 30% or less.
  - The smart Elder rose to 70%.
  - Steady plus one rule is still at 63%.

## The Underbrush (document 10)

The fourth scenario. On the title screen, press M until it reads MAP: UNDERBRUSH.

**Goal:** wipe out the three packs of the Underbrush.

**The packs:**

| Pack | Lair | Hurt well by |
|---|---|---|
| Shrikes (new: thorn-birds, Dodge and Resistance +10) | the Thorn Rookery, north | spears, shovels |
| Snapping turtles (Defence and Resistance +10) | the Wallow, east, on a mere | slings |
| Wisps | the Wisp Ring, south-west | light |

- **Size:** each starts at 4, level 3.
- **Raids:** the packs raid in turn, each with half of itself, at least 2. A pack whose raid wins grows by one and a level, at most once a day, up to 10 (wisps 5).
- **A lair can't be broken while any of its pack lives.** It falls with the last of them, and drops a Sun Orb.
- **Wisps:** under the canopy they don't fade at dawn. Between raids a pack's wisps keep by their ring.

**The dread** is a spell every pack creature carries, as Gorf carries his croak:
- Every second each one counts its pack-mates within 20 squares, against the heroes there who can hurt it well (their best strike hits on 14 or better).
- If the heroes are fewer, the dread rolls against each hero within 8: d20 + the pack's level + 3 for each hero short, against 10 + the hero's level + Wisdom + protections. A hero it takes is Frightened, and Frightened creatures flee, as everywhere. Heroes' own rules don't change.
- A band that has stood keeps standing until it's below two thirds of the pack. Heroes who fell there count for 30 seconds.
- Each new fright heals the pack by 5, once a minute per hero.
- Heroes defending the Hold fight whatever the dread, as before.

**Showing why:**
- **The top line:** "PACKS: SHRIKES 4 (1) · TURTLES 4 (1) · WISPS 4 (0)", each pack's size with how many of yours can hurt it well. Green when you outnumber it, red for the next to raid.
- **Panels:** a pack creature's says "DREAD: PACK OF 4. 1 OF YOURS CAN HURT IT." A lair's says it falls with the last of its pack.
- **The news:** the first fright from each pack names it and the count. A fleeing hero's panel says "FLEEING THE SHRIKE PACK'S DREAD".
- **Rewards on a pack** are answered "DREAD: 1 OF 4", with the skull bubble, until the Hold has as many heroes who can hurt it as the pack is big.
- **The end account** names the pack that broke the Hall, its size, and how many of yours could hurt it.

**The canopy:** ferns give three quarters of their dew, shown on their panels ("SHADED"). At half, no scripted Elder could grow at all: the best won 1 game in 10.

**The start:** 300 dew (the bog starts with 150), and the three lairs already seen. A fresh-player test with 150 sat at no dew for three minutes, and couldn't find two of the packs. Clicking a pack on the top line goes to its lair.

**The guided start:** two shrikes perch on the path. You offer dew for one; Pip (a sling) says CAN'T HURT IT and Bufo (a spear) says DREAD: 1 OF 4. Then the top line is explained.

**The map** is new, by a map agent: the Hold in a clearing in the middle of a thicket, paths to the three lairs, and a mere and channel for the turtles. The shrike and the three lairs are new art, by an art agent.

**The Toad Hall keeps no dew stock** (Henry, 2026-11-30). Its dew stock stopped at 30 while a toad costs 50, and the fresh player tried to raise it to pay for one. Hatching never used the stock: it sets its own price aside, which may go past a building's limit (document 02). Nothing else at the Toad Hall spends dew, so the stock only confused, and gave wisps something to drink. This applies in every scenario.

**Fixed while building it:**
- Early raids could target the Hall, because it was "the building that's hatching". The Hall is now a target only when Gorf comes for it. This fix applies in every scenario.
- The scripted Elder ordered watch stumps against cap ingots a workshop kept for itself, which deadlocked every site. This fix applies in every scenario.

**The decisions test,** 30 seeds each, won / lost / unfinished:

| Elder | The Underbrush |
|---|---|
| Balanced: pushes packs as the focusers do, every answer stocked | 14 / 10 / 6 |
| Builds everything | 14 / 13 / 3 |
| Focus, biggest first | 13 / 8 / 9 |
| Focus, fixed order (shrikes, turtles, wisps) | 11 / 13 / 6 |
| Steady | 9 / 11 / 10 |
| Smart: focuses where the gap is smallest | 9 / 16 / 5 |
| Does nothing; random | 0 / 18 / 12; 0 / 17 / 13 |

- **Hard:** no Elder wins more than half its games, and doing nothing or acting at random never wins.
- **Any Elder that rewards packs does about as well.** With the lairs in sight, the steady and builds-everything Elders reward them too. Heroes answer DREAD until the Hold can match a pack, so they go only when it can.
- **Not yet:**
  - **Balanced does as well as focused.** Toads carry a spear and a sling, so one army of toads answers shrikes and turtles alike, and stocking both costs little. In the prototype, with herons that light also hurt, balanced fell from 83% to 10% with the dread. Here the real choice is toads against light.
  - **Reading doesn't pay yet:** a fixed order does better than the smart Elder.
  - **Doing nothing doesn't always lose:** 12 of 30 idle games last 75 minutes.
  - **Left from the fresh-player test:**
    - the heroes list (F5) cuts off its last column
    - nights are very dark
    - CALL, ROUTE and GUARD have no tooltips

## Scouts, a dew fountain, and heron flights that fight (Henry, 2026-11-30)

**Heron flights stay big, and now fight.** Henry found a flight of 19 herons flying over a thriving Hold to break the Hall while its heroes stood by. Flights keep their sizes: outside the bog they still grow with every assault, and in the bog with lairs and failures. What changed is how a flight behaves, and how heroes meet it:
- **Herons go for heroes.** A raider goes for the nearest hero within 8 squares before any building. A flying raider breaks off its raid when a hero comes within 5.
- **A flight spreads out.** Its herons are shared between the named target and the two buildings nearest it, within 10 squares, instead of all striking one.
- **The Hall isn't an early target.** It no longer counts as a hatching building for early raids.
- **Heroes never flee while defending the Hold.** A raider at any of its buildings, or an enemy at a hero's own home, is fought whatever the odds, the hero's wounds or its fear.

Flights are now much more dangerous to heroes. In the first scenario a game loses about 36 heroes, and in Starfall about 19. A flight the Hall survives can still take the Star Pond and most of the heroes with it, and then the next flight finds nobody.

**The leopard frog** is a new hero, a scout like Majesty's ranger:
- **Body:** slim and spotted, with 5 + 3 health a level, Dexterity +3 and Wisdom +1. It's the fastest hero (7 ticks a square), sees 9 squares, and dries as slowly as a toad.
- **Weapon:** a sling. It buys the venomiron catapult when one is in stock.
- **Exploring:** with nothing better to do, it walks to the nearest edge of the fog it can reach. It keeps 8 squares from lairs it knows and 15 from Gorf's seat. It takes Explore rewards for half what others ask.

**The Lookout,** built from the Chorus Log for 60 dew and 4 fungiwood:
- It houses three leopard frogs and keeps slingshots for them.
- It lifts the fog 10 squares around it.
- It slings at anything hostile in reach, with nobody inside, as a watch stump does with its newt.

The scripted Elders build one after the Ironcap Cave. In the Underbrush the three lairs start hidden again, and the leopard frogs find them.

**The dew fountain,** built from the Star Pond for 80 dew, 4 fungiwood and 2 cap ingots. No scenario starts with one:
- **What it gives:** while it runs, a hero short of dew for the best thing it could buy goes to it and gets the difference from the Hall's free dew. That's something in stock, in a slot the hero has, better than what it carries. At most 60, once every two minutes.
- **When it gives nothing:** when the hero isn't short, when the Hall can't spare it, or when it's shut.
- **The switch:** FLOW:Y / FLOW:N on its panel (W). Switched off, it's drawn dry: empty stone bowl and basin, no streams.
- **Showing it:** the dew arcs from the fountain to the hero.

**Smaller things:**
- **The Toad Hall keeps no dew stock.** Hatching sets aside its own 50.
- **The experience bar** shows its empty part in slate, so it shows on a new hero too.
- **Daot gives off sparks** from its staff while it crafts.

**The decisions tests,** 10 seeds each, won / lost / unfinished:

| Elder | First scenario | Starfall | Gorf's bog | The Underbrush |
|---|---|---|---|---|
| Steady | 3 / 5 / 2 | 8 / 0 / 2 | 3 / 7 / 0 | 2 / 6 / 2 |
| Smart | 0 / 5 / 5 | 8 / 0 / 2 | 5 / 1 / 4 | 4 / 5 / 1 |
| Steady plus one rule | 3 / 5 / 2 | 8 / 0 / 2 | 8 / 1 / 1 | |
| Builds everything | 3 / 5 / 2 | 8 / 0 / 2 | 5 / 1 / 4 | 5 / 5 / 0 |
| Focus, fixed order; balanced | | | | 6 / 3 / 1; 8 / 2 / 0 |
| Heroes only; sprawl | 0 / 10 / 0; 0 / 10 / 0 | 1 / 9 / 0; 0 / 10 / 0 | | |
| Does nothing | 0 / 10 / 0 | 0 / 5 / 5 | 0 / 10 / 0 | 0 / 6 / 4 |
| Random | 0 / 0 / 10 | 2 / 1 / 7 | 0 / 10 / 0 | 0 / 4 / 6 |

- **The first scenario is now hard for every scripted Elder.** They lose half their games, mostly to a flight around minute 50. None of them plays well against flights, so this measures the Elders as much as the game.
- **Starfall:** random play wins 2 in 10 again.
- **The Underbrush:** the balanced Elder now does best, ahead of the focused one.
- **Leech pools:** heroes rarely clear one now, about one game in eight, since blocking stopped teaching them.

## Files

| File | What it holds |
|---|---|
| `src/data.rs` | Every number: items, kinds, abilities, conditions, spots, buildings, spells |
| `src/terrain.rs` | The four 140 x 70 maps (the Hollow's marsh, Starfall's Mere and heath, Gorf's bog, and the Underbrush): tiles, damp and dry, the curse, the wild patches, pathfinding (walkers, swimmers, flyers), fog |
| `src/world/` | The rules: the world and its tick (`mod.rs`), the economy (`econ.rs`), combat and conditions (`fight.rs`), minds and tasks (`think.rs`), the marsh's dangers (`marsh.rs`), and the Elder's commands and rewards (`elder.rs`) |
| `src/game.rs` | The screen: panel, windows, keys, the guided start, hints, feedback, title and end |
| `src/art.rs` | The palette and every sprite and tile |
| `src/fb.rs` | The 400 x 300 indexed framebuffer, font, and integer-scale presentation with scanlines |
| `src/bot.rs` | Scripted Elders, and the balance tests |
| `src/bin/probe.rs` | `cargo run --release --bin probe [seed] [-v] [--starfall\|--bog] [--ten\|--twenty] [--smart\|--plus\|--everything\|--idle\|--random]` plays a scenario headless and prints how it went, with each assault's force, size and result |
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
