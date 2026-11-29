# Naibihpma Hold, document 06: the second scenario

Draft 1, 2026-11-28. Written after v1, so every claim about the rules is checked against v1's code (`hold/src`), not only documents 01 to 05. A fresh reviewer then checked it again and corrected several claims. Where v1 and the documents differ, it says so.

**Built the same day** at Henry's request, to this document's defaults, since its open choices hadn't been answered. `hold/README.md` ("Starfall") lists where the build differs from this document and the balance it reached.

**The scenario: "Starfall at the Star Pond."**
- **The goal:** light the Star Pond: twelve stars in it, kept there from dusk to dawn.
- **You lose** if the Hall falls, as in the first.
- **Length:** 30 to 50 minutes, aiming at about 40, which is six or seven nights.

**Why this one.** The first scenario asks you to destroy one thing far to the east. Majesty's quests change the goal from one to the next: destroy, survive, gather, retrieve (`majesty/buildings.md`, section 10). This one asks you to gather and keep, mostly at night, against creatures who want the same things you do.

**What it adds.** No new kinds of creature. You said on 2026-11-28 that new kinds of enemies are fine, and open choice 6 asks whether Starfall should have one. It adds:
- stars that fall
- diving, for axolotls and the Olm
- a new line for each of the herons, crows and wisps, and two for the heroes
- the Lighting, the last night

Everything else is documents 01 to 04 as v1 built them.

## Stars

Document 03 already has the fiction: the orbs are fallen stars of the Star Pond, which herons swallow the way other birds swallow grit. This summer the stars are falling.

**A star is an orb.** Each is a Sun, Clargent or Meteor star, a third of each. Everything that takes an orb in the first scenario takes a star here: hatching an axolotl or the Olm, the Spawning Pool, the Olm's Cave, the star pearl and the venomiron spear.

**The sky is the only source.** In v1, half of all herons hatch carrying an orb, and a destroyed nest drops one half the time. Here herons hatch carrying nothing, and nests drop nothing. So every star in the game is one you saw fall, or could have.

**When they fall.** Only at night, after the crows' dusk flight (the first minute of the night in v1). So they fall in the last two minutes of each three-minute night.

| Night | 1 | 2 | 3 | 4 | 5 | 6 | then |
|---|---|---|---|---|---|---|---|
| Stars | 2 | 4 | 5 | 6 | 5 | 4 | 2 a night |

That's 26 in the first six nights, then a trickle that never stops. The game can't become unwinnable by losing stars.

**Where they fall.**
- Anywhere but rock and buildings, and never within 12 squares of a Hold building at the start.
- One in three falls in deep water.
- Now and then one falls straight into the Star Pond, and counts at once.

**What you see.**
- **A streak** across the night: a 1-pixel line in the star's colour, drawn over the map for half a second, and a soft chime.
- **A flash** where it lands, uncovering 2 squares round it.
- **A glow.** A lying star glows at night, and the glow shows on the map and the minimap even over unexplored ground.
- **By day** it's a pale pebble, seen only where someone can see it.

## How stars come home

**By habit, mostly.** Majesty 2 lost its soul partly because its heroes "needed more flags to get anything done" (`majesty-reference.md`). So here heroes fetch stars unasked, and rewards are for the stars they won't go for.

| Who | What it does unasked | Draft chance |
|---|---|---|
| **Newts** | Carry a star lying within 12 squares of a Hold building | as v1's carrying |
| **Toads** | At night, go for a glowing star within 25 squares | 60 |
| **Axolotls** | Dive for a sunk star within 20 squares of the water's edge they're at | 85 |
| **Any hero** | Pick up a star it passes. v1 already has this: toads within 15 squares, 70% of the times they think, and other heroes within 10. | as v1 |

- **Folk stay near.** v1 sends folk for an orb lying anywhere on the map, however far, which here would empty the heath of newts every night. So folk carry only within 12 squares.
- **Stars go to the Star Pond.** v1 carries orbs to the Hall.
- **A Fetch reward** sends heroes past those ranges, or at a star in a dangerous place. Only axolotls and the Olm weigh a Fetch on a sunk star. The candidates list says why the rest decline: "CAN'T DIVE".

**A v1 bug this needed fixed, now fixed (2026-11-28).** In v1, a Fetch reward on something lying on the ground cancelled itself when a hero picked the thing up: the dew was refunded and the hero dropped it. It now holds until the hero brings the thing home and is paid, and a test checks it.

## Who else wants them

Four places a star can go, apart from the Star Pond. Each has its own hours and its own answer.

| Where it goes | Who takes it | When | How | How you win it back |
|---|---|---|---|---|
| **A heron's crop** | Herons | By day | **New line:** a heron that sees a lying star within 6 squares (its notice range in v1), and carries nothing, flies to it and swallows it. At night it roosts on its nest with it. | Kill the heron and it drops the star. Destroying the nest only scatters the herons, stars and all. |
| **The crows' roost** | Crows | The first minute of the day and of the night, as in v1 | Anything lying longer than 30 seconds goes to the roost, stars included (v1) | Destroy the roost and it spills everything. **New:** crows come back to the dead tree 10 minutes later, as v1's leech pools come back, with an empty roost. |
| **A Gorf's Stone** | Wisps | At night | **New line:** a wisp goes for the nearest lying star within 30 squares before any fern or dew, and floats it back to its stone. The stone keeps it, and glows. | Break the wisp on the way (it drops the star), or destroy the stone. A destroyed lair spills what it holds in v1, so the stars come out with it. |
| **Deep water** | Nobody | | A star in deep water sinks. Herons hunt only the shallows, crows and wisps can't see under water, and toads and newts float. | **New:** an axolotl or the Olm dives for it, which takes 100 ticks under water |

Majesty's thieves mostly want gold too (Trolls, Ratmen and Rogues), and what tells them apart is their hours, their homes and their answers. These are the same.

**What follows**, each checked against v1's numbers:
- **Night is the fetching time.**
  - Herons roost at night in v1. Raids come only by day here (see "The clock").
  - Dry builds three times slower at night in v1. A toad on open ground gains a stack about once a night. An axolotl, which dries four times as fast as a toad, can go farther than any day allows.
  - A toad walks a square in 10 ticks, and 15 in reeds. Stars fall in the night's last 1,800 ticks. One that falls early gives a toad time to walk 40 squares out and back through reeds. One that falls just before dawn is for whoever is nearest.
  - The race is with the wisps. They float a square in 12 ticks, through anything.
- **Dawn is each night's deadline.** Whatever still lies on open ground when the crows fly is theirs. So a star is safest in the Star Pond, in deep water, or in a hero's hands.
- **Day is for winning stars back.**
  - Each nest's herons, beyond the two that always brood in v1, hunt within 10 squares of it by day. Spears do better than slings against them, because herons dodge well (document 03).
  - The roost and the stones keep their stars until someone comes, so a reward there can wait for the right day.
- **The deep water is a bank only axolotls can draw on,** and each axolotl costs a Sun star. So the scenario's first real decision is whether to spend a star to fetch more.

**Striking wisps.** v1 heroes already strike wisps they see: every hero's "fight what it can see" line looks 7 squares, and toads hunt within 12. Guard rewards do too. **New:** armed newts and the Chorus Toad also strike a wisp that's carrying a star or hanging at the Star Pond.

## Spend or keep

Every star in the Pond is an orb the Hold can spend. Each one spent buys a better way to fetch stars or to keep them.

| Spend | On | What it does for the stars |
|---|---|---|
| A Sun star | An axolotl | Dives. Its lightning (1d12, range 7) breaks a 6-health wisp more often than not when it lands. Pond light, which hits a crowd, comes at level 3, after a lesson at the Pond. |
| A Clargent star, 10 fungiwood, 150 dew (v1's cost) | The Spawning Pool | Bullfrogs fight anything within 7 squares of home, wisps included, and call at night. A wisp choosing where to go goes for a calling bullfrog within 20 squares instead (v1). |
| Two Clargent stars and one of each | The Olm | The Spawning Pool's star, the Olm's Cave's star, then a star of each colour to hatch it: five in all. It dives and Alters. It sleeps, as in v1, and wisps don't wake it; the Deep Calling (50 dew) does. |
| A Meteor star | A star pearl (Daot), or a venomiron spear | The pearl halves Dry and adds +3 energy, so an axolotl can follow a toad past the water's edge |

**No star is spent unless you choose.** In this scenario:
- Hatching at the Star Pond starts off.
- The Star Pond keeps 12 of each star by default, so none of them count as spare for folk to carry elsewhere. v1's Pond keeps no orbs, and lets you raise its level to 5.
- Every other building starts keeping no stars. In v1, Daot's Grotto keeps a Meteor orb and a star pearl, so building it would quietly spend two.

So the count you're trying to raise is also your treasury, as gold is in Majesty's gold quests. A Hold that spends early fetches faster and defends better. A Hold that keeps everything is quickest to twelve and weakest on the last night.

## The Lighting

The last night is a fight over one building.

1. **The warning.** When the Pond holds twelve stars a minute before dusk, the panel says: "THE POND WILL LIGHT AT DUSK. GORF WILL SEND EVERY WISP."
2. **The night.** At dusk the Pond lights.
   - Every Gorf's Stone lets out five wisps at once, where it would usually keep up to three. They go for the Star Pond, not the ferns.
   - A calling bullfrog within 20 squares still comes first for a wisp choosing where to go, as in v1. Once a wisp has chosen, it doesn't change its mind.
   - Husk-wisps don't come. They're spirits caught by Gorf, not his.
3. **The theft.** A wisp that reaches the Pond hangs there for 300 ticks, v1's drain interval, then takes a star and floats home with it.
   - A broken wisp drops its star. Someone has to carry it back before dawn, or the crows will.
4. **The end.** At dawn, if the Pond still holds twelve, the Hold wins: "THE STAR POND IS LIT."
   - If not, it goes dark. The stones keep what their wisps carried home. It lights again at the next dusk when it holds twelve.

**What the Elder has for that night:**
- **A Guard reward on the Star Pond,** which lasts until dawn in v1. Rewards come before the call in a bullfrog's list, so a bullfrog that takes the Guard stops calling. You choose between the guard and the call.
- **Rain-call over a stone.**
  - Document 03 says wisps can't leave their stones in rain. Cast on a stone at dusk, Rain-call would keep its wisps in for 900 ticks.
  - v1 never built that rule. Its rain stops Dry, ripens every fern and takes dry ground out of asking prices, but wisps and herons ignore it. This scenario needs it.
- **The old song,** once the Chorus Toad is level 5. The map puts the Chorus Log beside the Star Pond, so the song reaches the Pond's defenders.
- **Fewer stones.** Each stone destroyed before the Lighting is five fewer wisps.

## The map

Same size as the first: 100 by 45, four screens across and three down. West is home, and the middle is water.

```
 W                                                                        E
 +--------------------------------------------------------------------------+
 | ^^^ cliffs ^^^ (caves)       reedbeds  ~~  o north nest        the heath  |
 |  ^ Daot's cavern ^          ~~~~~~~~~~~~~~~~~~~~~~            (dry, sand) |
 | ~stream~ (*)Star Pond       ~~~~~~~ THE MERE ~~~~~ o island     . . (crows)|
 | [THE HALL] Chorus Log       ~~~~~ deep water ~~~~~~~~~            . .      |
 |  ~ the Underbrush ~        ~~~~~~~~~~~~~~~~~~ o island      ::::::::      |
 |    old growth (ley stones)     ~~ shallows ~~               : Old  :      |
 |   ~~~~       o south nest            reeds                  : Stone:      |
 +--------------------------------------------------------------------------+
```

The sketch is not to scale. o marks a heron nest, (*) the Star Pond, and :: cursed ground.

| Region | Where | What's there | Named after |
|---|---|---|---|
| **The Underbrush** | the west fifth | The Hall on its pool, the stream, the ferns | track 1 |
| **The cliffs** | the north-west edge | Rock, where caves go, as in the first scenario | track 2, Daot |
| **The Star Pond** | 8 squares north-east of the Hall, with the Chorus Log beside it | Built at the start. The scenario's goal and its treasury. | track 4 |
| **The Mere** | the middle | A deep lake about 30 by 15, with shallows round its rim and two reed islands. A third of the stars fall in it. | |
| **The reedbeds** | north of the Mere | Wet, slow going (15 ticks a square), and the north nest | |
| **The old growth** | south of the Hall | Big trees and the ley stones | track 6 |
| **The heath** | the east third | Dry, sandy open ground with a few small pools, and the crows' dead tree. By day a toad gains a stack of Dry a minute there and turns back for water at four, and an axolotl can't go at all. At night it's open to anyone. | |
| **The Old Stone** | the south-east | A Gorf's Stone that has stood for years, on cursed ground | track 5, Gorf |

Gorf himself, his Hollow and its snapping turtles are not on this map. His stones and their wisps reach this far.

## Who and what is there

| Lair | How far from the Hall | Herons | Raids at (minutes), and how many |
|---|---|---|---|
| South nest | 16 squares, a damp route | 3 | 4, 16, 28, 40: 1, 1, 2, 2 |
| North nest | 30 squares, through the reedbeds | 4 | 10, 22, 34: 1, 2, 2 |
| Island nests (2) | 40 and 46 squares, out in the Mere | 4 each | 15, 21, 27, 33: 1, 2, 2, 2 |
| Crows' roost | 75 squares, on the heath | 2 crows (v1 has 3) | |
| The Old Stone | 85 squares | 3 wisps | none; it curses ground |

- **The island nests sit on the stars.** Their hunting herons work the Mere's shallows by day, which is where stars that miss the deep water land. Reaching them means wading: deep water is walkable in v1, at 12 ticks a square.
- **More Gorf's Stones** rise with the Hold's 10th, 13th and 16th buildings, where v1 puts them: 20 to 30 squares east of the newest building, on dry land. In this map that's the Mere's west shore.
- **Leech pools** come as in v1, in the nearest open water more than 8 squares from the Hall: the stream first.
- **Snakes** come from the edges by day from the eighth minute, as in v1.

**The clock.** The game starts on the first night, a minute after dusk, once the crows have gone to roost. So night 1 is two minutes long. After that, night *n* runs from minute 6*n* − 7 to 6*n* − 4, and every raid time above falls by day. In v1 a raid goes at its minute whatever the hour, which would put herons out at night.

**The weather:**
- **Dawn mist** on the first morning.
- **Clouds on night 3** (minutes 11 to 14), near the peak of the shower. "CLOUDS TONIGHT. YOU WON'T SEE WHERE THE STARS FALL."
  - There are no streaks, flashes or chimes.
  - The glow shows only where someone can see, so Explore rewards and Starlight find them.
- **Rain at dawn on day 4,** for v1's 1,500 ticks from minute 20. Nobody dries, every fern ripens, and herons stay on their nests, as document 03 says. A raid due in the rain waits until it stops. That's the morning to cross the heath.
- **A dry spell on day 5** (minutes 26 to 29), so the last nights count for more.

## The start

- **The time:** the first night, a minute after dusk.
- **Buildings:** the five from the first scenario (the Hall, the Burrow, the Twig Loft, the Chorus Log and Toad Hall), and the Star Pond. The Chorus Log stands beside the Star Pond.
- **Folk:** as in the first scenario: eight newts with Twen, two caecilians, two tree frogs and the Chorus Toad.
- **Heroes:**
  - **Pip** and **Bufo,** the two toads with slingshots.
  - **Xolo,** an axolotl at level 1. So diving is there from the first night.
- **Stock:** 100 dew, 6 fungiwood, 3 cap ingots, 4 wooden shovels, and no stars.

## The first minute

A guided start, shorter than the first scenario's, because it teaches only what's new. As in v1:
- It holds the lairs and the weather still while it teaches, so no raids and no wisps.
- Each step moves on when you've done it, or by itself after a while.

The two stars it drops are placed by the lesson, not by the night's schedule. Both fall more than 12 squares from any building, and the heroes' fetching habits wait until the lesson's last step, so nobody fetches them before you've acted.

| Step | The line | What you do | What it shows |
|---|---|---|---|
| 1 | "THE STARS ARE FALLING. KEEP TWELVE IN THE STAR POND." | Nothing; the goal line appears (see below). | The goal and its count, from the first second |
| 2 | "A STAR FELL FAR OUT IN THE REEDS. OFFER DEW TO FETCH IT." | A star streaks down 30 squares north-east, and the view follows it. Select the star and press Reward. | A Fetch reward |
| 3 | "AT NIGHT THE HERONS SLEEP. PIP WILL GO." | Nothing; Pip takes it. | Night is the time to fetch |
| 4 | "THAT ONE SANK. ONLY AXOLOTLS DIVE." | A second star falls into the Mere. Select it and press Reward. Xolo takes it; the toads decline: CAN'T DIVE. | Diving, and who can |
| 5 | "NEAR STARS, THEY FETCH ALONE. BRING THEM HOME BEFORE DAWN." | Nothing; the world runs. | Rewards are for the far ones |

**The goal line** says what counts, so the number never looks like a score you bank:
- "POND 3/12": only stars inside the Star Pond count.
- A second line when it matters: "CARRIED 1 · SUNK 2 · ROOST 4 · STONES 1". It shows only what the Hold has seen.

**Then hints, once each, as in v1:**

| When | The line |
|---|---|
| The first wisp takes a star | "A WISP IS TAKING A STAR TO GORF'S STONE." |
| The first dawn with a star lying out | "CROWS TAKE WHAT'S LEFT LYING." |
| A heron first swallows one | "A HERON SWALLOWED A STAR." |
| The first star spent | "HATCHING AN AXOLOTL SPENT A SUN STAR." (or whatever spent it) |
| Twelve, for the first time | "TWELVE. THE POND WILL LIGHT AT DUSK. KEEP THEM ALL NIGHT." |

## How a game should go

The timings are a target for tuning, not a result. Nothing here has been run.

| Part | Nights (minutes) | What happens | What you're deciding |
|---|---|---|---|
| **The first stars** | 1 and 2 (0 to 11) | Near stars and the Mere's. Xolo dives. The first crows at dawn. The south nest's first raid at 4. | Rewards on the far stars against building. Whether the first Sun star becomes a second axolotl. |
| **The peak** | 3 and 4 (11 to 23) | The cloudy night. The most stars fall. The first Gorf's Stone rises with the tenth building. The roost and the island herons fill up. | Which place to win stars back from, and when. Starlight or Explore on the cloudy night. |
| **Spend or keep** | 5 and 6 (23 to 35) | The dry spell. A Spawning Pool, or not. Herons raid in twos. | How many stars to spend, and on what |
| **The Lighting** | 6 or 7 (29 on) | Twelve at dusk. Every wisp comes for the Pond. | Guard or call, Rain-call on which stone, and whether to try now or wait a night |

A game that goes well lights the Pond on night 6 or 7, so it ends at the dawn after, at about 32 or 38 minutes. One that goes badly loses the Hall to the island nests' raids, or keeps failing the Lighting because it never spent a star on its defence. A Hold that spends every star never reaches twelve. But the trickle never stops, so it can always turn round.

## Stories this should make

Each comes from the rules above, and the numbers are v1's.

- **The race in the reeds.** A star falls at midnight in the reedbeds, 22 squares from Toad Hall. Pip sees the glow and goes, unasked. A wisp from the stone on the Mere's shore is coming for it too. Pip loses 15 ticks a square in the reeds, and the wisp floats over them at 12. Pip arrives as the wisp turns for home. A slingshot does 1d6 and a wisp has 6 health, so it takes a few stones. The wisp breaks at the reeds' edge, the star falls back into them, and Pip picks it up.
- **Xolo's long dive.** Three stars lie under the Mere. Xolo brings up two, unasked. The third is near the far shore, and a Fetch reward sends Xolo for it. Xolo surfaces with it as dawn comes, 30 squares from the Star Pond. The walk home is across open ground, and by day an axolotl gains a stack of Dry every 225 ticks.
- **The crows' fortune.** Nobody fetched the heath's stars on the cloudy night, and at dawn the roost has five. Two toads take a 40-dew reward on it. The roost spills five stars, the fungiwood the crows have taken from the caves, and a dead toad's purse. Ten minutes later the crows are back on the dead tree.
- **The heron with the Meteor star.** Bufo dreams of a heron carrying a Meteor star (v1's vision). It's one of the two that hunt from the north nest. A reward at noon brings two toads, and spears do best against herons.
- **Spend or keep.** The Pond has nine. A raid of two is coming from the islands. A Clargent star would start the Spawning Pool, and the Pond would drop to eight.
- **The Lighting.** Two stones let out ten wisps. One stone is within 20 squares of the Spawning Pool, and its two bullfrogs are calling as the wisps set out. So that stone's five go to the bullfrogs instead, and are smashed there. The other five reach the Pond, and the toads and Xolo break four at its edge. One gets a star away. Bufo chases it across the old growth and breaks it near the stone. The star lies there, glowing, until Bufo brings it home just before dawn.

## Density check

The same check as documents 01 and 03: what's new for each kind in this scenario.

| Kind | What's new for it here |
|---|---|
| Newts | Carry stars that land within 12 squares of the Hold, at night, when the herons are home |
| Toads | Fetch glowing stars by habit at night. Mostly fighting herons by day and wisps by night. |
| Axolotls | The only divers, and they dive by habit. Each costs a star. The dew bead, glow charm and star pearl decide how far from the water's edge they can follow. |
| Bullfrogs | Their call draws the last night's wisps to them, unless a Guard reward has them standing at the Pond |
| The Olm | A diver who Alters, at a cost of five stars, and who sleeps through wisps |
| Caecilians | The Star Pond's glow-spore puffballs are the night crop, and the glow charm and star pearl need them |
| Daot | The star pearl turns a Meteor star into an axolotl that can leave the water's edge |
| Herons | Swallow stars by day; carry them to the nest at night |
| Crows | Take each night's leftovers at dawn; their roost becomes a bank of stars that refills |
| Wisps | Carry stars to their stone; on the last night, come for the Pond itself |

## Building it

v1 plays one scenario from code: `World::setup` places it, `weather_tick` schedules its weather, and `check_end` wins it when Gorf's Hollow falls. The order to build this one, each step checked before the next:

1. **Fix the Fetch reward** on things lying on the ground. Done, 2026-11-28.
2. **Scenarios as data.**
   - Move the first scenario's start, lairs, raid times, weather and goal into a `Scenario`. RockCollector's `Scenario.cs` is the shape: lairs with their waves, the start, the props, and the win.
   - The title screen gets a choice of scenario.
   - The first scenario must play exactly as it does now. The guided-start tests and the balance gate check that.
3. **The map.** A second fixed map in `terrain.rs`, with the Mere, the heath and the Old Stone.
4. **The rules:**
   - stars falling, glowing and sinking, and diving
   - the heroes' two fetching habits, folk fetching only within 12 squares, and stars going to the Star Pond
   - the new lines for herons, crows and wisps, and folk striking wisps
   - rain keeping wisps and herons home, from document 03
   - the Lighting
5. **The bots.**
   - The scripted Elder learns Fetch rewards on far stars.
   - Tune the star counts, the crows and the Lighting's wisps over ten seeds, until a steady Elder lights the Pond between 30 and 50 minutes.
   - An Elder that spends every star shouldn't win in that time, and neither should one that never spends.
6. **The art.**
   - Stars lying, glowing and sunk, and the streak.
   - The lit Pond.
   - The Mere's islands and the heath's tiles.
   - The Old Stone.
7. **The first minute,** then a fresh-player test.
8. **Your playtest.**

## Two v1 bugs this turned up

Both were in the first scenario, and both were fixed on 2026-11-28, with a test each:
1. **Fetch rewards on things lying on the ground** cancelled themselves when a hero picked the thing up.
   - When two heroes took the same reward, the second claimed the item from the ground as soon as the first picked it up.
   - The first then gave up and dropped it.
2. **Snakes stopped for good once the crows' roost was destroyed.** v1 used the roost as the place it made them.

The balance runs are unchanged: on the same ten seeds, five won, four were unfinished at 75 minutes, and one lost at 25:47.

## Other shapes I considered

Each is named after a track, and each would need its own document. The reviewer argued that the first, **The Long Dry**, would suit you better than Starfall. Here's the case.

| Shape | The goal | For it | Against it |
|---|---|---|---|
| **The Long Dry** (Twen) | Keep the Hold alive through a drought, as the water shrinks day by day and the predators gather at what's left | <ul><li>Timberborn is on your list, and drought is its heart.</li><li>Dry is the Hold's most developed system, built from exactly the parts you asked for: a stacking condition, damp and dry ground, puddles, goliath frogs' pools, leeches as its mirror, and the Dry-halving baubles.</li><li>Nearly every kind already has a Dry habit.</li></ul> | <ul><li>Puddles are a 5-dew click each, so folk would have to choose where to dig.</li><li>It needs something to go and get. Without that it's a siege. With a guarded spring to free, it's the first scenario's goal again.</li></ul> |
| **The Siege** (Gorf) | Hold the Hall through Gorf's procession coming from three sides over five nights | Majesty's survive quests | Mostly waiting for waves, with little to go and get |
| **Daot's Cavern** (Daot) | A Hold underground, with fungus instead of ferns | A different look | Needs the most new art and new spots, which is close to new kinds |

I kept Starfall because it changes what you do from minute to minute: you fetch, win back, and choose what to spend. The Long Dry mostly makes the first scenario's systems harsher. If you'd rather have Dry at the centre, say so and I'll write that one instead.

## Open choices

These are my defaults. Tell me if any should go another way.

1. **Starfall, or The Long Dry,** as the second scenario.
2. **The last night.** The Hold wins after a night defending twelve stars, not the moment the twelfth arrives. Without the last night, the end is just waiting for a count.
3. **Twelve of any colour,** not some of each.
4. **Gorf stays off this map.** Only his stones and wisps reach it, so there are no turtles.
5. **Both scenarios are on the title screen from the start,** rather than the second waiting until you've won the first.
6. **A new enemy.** Starfall works without one.
   - **Where one would fit:** the nights. Herons sleep then, so the only danger to a fetcher is losing the race to a wisp.
   - **A likely candidate:** an owl. Real owls hunt frogs and toads at night, so fetching would carry a risk of its own.
   - **My default:** wait until a playtest says the nights are too safe, as we did with the amphibians.

Only a playtest can say whether three-minute nights are long enough to fetch in, and whether the crows are too quick.
