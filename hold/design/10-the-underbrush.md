# Naibihpma Hold, document 10: the Underbrush

Draft 2, 2026-11-30. The fourth scenario. Henry picked it from two pitches:

> In the Underbrush, Gorf's beasts hunt in packs that grow while their lairs stand, and your heroes stand their ground only when enough of them can hurt the pack in front of them, so you mass one counter, break that pack, then choose which to turn on next.

**What Henry asked for:** "the problem is beating that scenario is still just a matter of building everything. let's make another, even harder one. instead of an even kingdom winning, you should need to focus on a counter (rather than simple HAVING a counter in your army)."

**His rule, when he picked it:** "make it clear that the heroes who flee are fleeing due to a magical effect. We can't just have different AI for different scenarios, that would be confusing." So the packs carry a spell, and heroes react to it by rules they already follow everywhere. Two fixes below would change hero rules in every scenario; they're questions for Henry, marked **needs your answer**.

**How this draft came about:**
- **Concepts.** Five concepts went to a fresh reviewer. It found that a band's damage grows in proportion to its numbers, so a balanced army does about as well as a focused one. Focus needs a rule that pays more than in proportion, and it proposed this one: heroes stand against a pack only with enough company that can hurt it.
- **Draft 1.** A prototype showed the rule working for one pack. Then a second fresh reviewer tested draft 1 against the code and found:
  - Toads carry a spear and a sling at once, so massing toads answered two packs.
  - Frightened heroes still defend their home, because defending comes before fleeing.
  - Wisps hatch only at night, so their lair stood empty all day.
  - A pack that won raids became the one Gorf always sent, a clock in disguise.
  - Turtle lairs fell faster to spears than to slings, because demolition favours melee.
  - Some claims about the game were wrong.
- **This draft** fixes each of those, and the two hero-rule fixes are questions for Henry.

**Henry's answers to draft 2 (2026-11-30):**
- **Toads keep both weapons:** "toads should be allowed to carry both spears and slings."
- **Blocking no longer trains heroes,** so the walls are gone (README, "Blocking teaches nothing").
- **Prototype before designing further.**

**Built in full (2026-11-30),** after Henry said "no rough prototype please, make it the full presentation". It has every default above except one weapon per toad, plus:
- **its own map** (by a map agent) and **art for the shrike and the three lairs** (by an art agent)
- **the rolled dread,** with the two-thirds rule and fallen heroes counting for 30 seconds
- **DREAD answers** to rewards
- **the guided start** with two perched shrikes
- **the end account**

Where the build differs from draft 2:
- **Ferns give three quarters of their dew,** not half. At half no Elder grew.
- **A pack's wisps keep by their ring between raids.** Under the canopy they had camped at the Hold.
- **The Hall is a raid target only when Gorf comes for it.**

The README's "The Underbrush" section has the results. **Balanced does as well as focused,** because one army of two-weapon toads answers shrikes and turtles. That's the open question for Henry.

**The prototype (2026-11-30)** is in the code as `Scen::Underbrush`, on the bog's map with existing creatures and art. It isn't on the title screen; run it with `probe --underbrush`.
- **The packs:** herons at a nest, turtles in a new lair, the Wallow, on the citadel's island, and wisps at a Gorf's Stone. Each starts with 4 at level 3.
- **Raids:** in turn, each taking half its pack. A pack whose raid wins grows by one and a level, at most once a day.
- **Lairs** can't be broken while any of their pack lives, and fall with the last of it.
- **Wisps** stay by day under the canopy.
- **The dread** is the plain version: no roll, and no two-thirds rule yet.

**Bot faults it found:**
- A watch stump was ordered against cap ingots the Toad Hall keeps for itself. They never reached the site, and an unfinished site blocks every other build. This fix applies in every scenario.
- An Explore reward was posted on deep water, and every hero sat on it for good.
- The first scenario's reward on "any turtle" sent everyone at the turtle pack.

**Results, 30 seeds each,** won / lost / unfinished:

| Elder | With the dread | Without it (`--no-dread`) |
|---|---|---|
| Balanced: pushes packs as the focusers do, every answer raised evenly | 3 / 21 / 6 | 25 / 4 / 1 |
| Smart: focuses on the smallest gap between a pack and those who can hurt it | 9 / 16 / 5 | 24 / 3 / 3 |
| Focus, biggest first | 8 / 13 / 9 | 18 / 4 / 8 |
| Focus, fixed order | 7 / 16 / 7 | |
| Steady; steady plus one rule; builds everything | 0 / 12 / 18; 0 / 15 / 15; 0 / 15 / 15 | steady and builds everything, 10 seeds: 0 of 10 each |
| Idle; random | 0 / 20 / 10; 0 / 26 / 4 | |

What it shows:
- **The dread does what it's for.** Without it, the balanced Hold is the best plan (83%). With it, balanced falls to 10%, and focusing does about three times better.
- **It's hard for everyone:** the best Elder wins 30%.
- **Reading barely pays yet.** Smart (30%) only just beats the fixed orders (23 to 27%). Choosing which pack matters little, while focusing at all matters a lot.
- **Doing nothing doesn't always lose:** idle survives 75 minutes in a third of games, because the first raids are only 2 creatures.
- **Steady and builds-everything never win, with or without the dread.** They never push a pack's creatures, only its lair, which won't break while the pack lives.

**The aim:** a balanced Hold can't break any lair, because every pack's dread holds against it. A Hold that masses one counter breaks that pack, then has to turn to the next while the others raid. Which pack, and when to turn, are the decisions.

**Builds on** documents 08 and 09 as built:
- RockCollector's three strikes, each against one defence
- heroes who know what they can hurt (CAN'T HURT IT)
- the marks on strikes (BLOCK, DODGE, RESIST)
- Frightened, the condition Gorf's croak casts

## How it differs

| | Gorf's bog | The Underbrush |
|---|---|---|
| Goal | break the Sunken Citadel | wipe out the three packs |
| What wins | every answer ready and fed | one answer massed, then the next |
| Where raids come from | the citadel | three lairs, one pack each |
| Who Gorf sends | the force you're slowest against | the packs in turn |
| The line at the top | rounds per force | each pack's size, and how many of yours can hurt it |
| New rule | none for heroes | the packs' dread, a spell |

## The pack's dread

**A pack** is every creature from one lair.

**The dread** is a spell each pack creature carries, as Gorf carries his croak. Every few seconds, each pack creature takes stock of what's within 20 squares of it:
- the pack-mates there, against
- the heroes there who **can hurt it well** (below).

If the heroes are fewer, it casts the dread on every hero within 8 squares of it.

**The dread rolls, as the croak does** (RockCollector's conditions always roll):
- d20 + the pack's level + 3 for each hero short, against the hero's protection: 10 + its level + its Wisdom + what protects it.
- A hero it takes hold of is **Frightened**, and Frightened creatures flee.

**Can hurt it well:** the strike the hero would use up close, as it chooses one now, hits on 14 or better (d20 + skill against 10 + the defence that strike tests). That's three times in ten. A lucky graze doesn't count, and practice in one strike doesn't creep across to another pack.

**A band that stands keeps standing** until its count falls below two thirds of the pack. Heroes who fell still count for 30 seconds. So one death or one straggler doesn't send a whole band running.

**Fear feeds the pack:** a hero newly frightened heals every pack-mate near it by 5, at most once a minute per hero. A band below the line can't wear the pack down a few blows at a time.

**Rewards know about the dread.** A hero asked to take a reward on a pack, or on its lair, while the dread would hold, answers "DREAD: 3 OF 6" with the skull bubble, as it answers CAN'T HURT IT now. It's the same for every reward in every scenario; only the Underbrush has dread.

**The first prototype**, headless, 6 seeds each: a band of 8 level-6 toads posted on a nest of level-6 herons.
- It's a simpler rule than the one above: "can hurt it well" was "holds a spear", there was no roll, and no feeding.
- Shrikes, the pack it stands for here, worked the same way in the reviewer's rerun of draft 1's exact rule.

| Band | 4 herons | 6 herons | 8 herons |
|---|---|---|---|
| 8 spears | broken 6 of 6, about 47 s | 6 of 6, about 42 s | 6 of 6, about 72 s |
| 5 spears, 3 slings | 6 of 6 | 6 of 6, about 2 min | 4 of 6, about 4 min |
| 3 spears, 5 slings | 3 of 6, about 6 min | 5 of 6, about 5 min | 2 of 6, about 7 min |
| 8 slings | 0 of 6 | 0 of 6 | 0 of 6 |
| (no dread: 8 slings) | 6 of 6 | 5 of 6 | 4 of 6 |

Turtles didn't work in the reviewer's rerun:
- 8 slings broke 4 turtles only 3 times in 6 and lost half the band.
- At 12 against 12, the band broke nothing, because one death dropped the count and everyone fled.

The fixes are the two-thirds rule, counting by the strike actually used, lairs that fall with their pack (so demolition doesn't matter), and tuning turtles in the build.

## The packs

| Pack | Lair | Strong in | Hurt well by |
|---|---|---|---|
| **Shrikes** (new: thorn-birds of the Underbrush, beak) | the Thorn Rookery | Dodge +10, Resistance +10 | melee: spears, shovels |
| **Snapping turtles** (jaws) | the Wallow | Defence +10, Resistance +10, as in the bog | ranged: slings |
| **Wisps** (chill) | the Wisp Ring | Defence +10, Dodge +10 | weaponless: light |

**One weapon per toad** (needs your answer). Today a toad carries a spear and a sling together. Toads can buy both, and the Toad Hall makes both for the same price: a fungiwood and a cap ingot. So a Hold of toads would count against shrikes and turtles at once, and massing toads would answer two packs. The fix is a rule for every scenario:
- **A toad is a spearman or a slinger.** It takes whichever weapon the Toad Hall has in stock when it first arms, and keeps to it.
- **It changes trade** by trading its weapon in at the Toad Hall for the other, when the Elder sets the stock that way.
- Then "spears or slings" is a stock-level choice at the Toad Hall, and a pivot means re-arming and practice.
- It would change the first three scenarios' balance a little, and I'd rerun their decisions tests.

**Shrikes** are a new kind, with art by an agent. Herons warded with Resistance +10 would do instead (open choice 1).

**Wisps stay out by day under the canopy.** Today wisps hatch only at night and fade at dawn, so the Wisp Ring would stand empty at noon and fall to anyone. In the Underbrush the canopy keeps it dim:
- wisps neither hatch only at night nor fade at dawn here
- it's shown: "UNDER THE CANOPY THE WISPS DON'T FADE"
- it's a property of the place, as rain keeping wisps in their stones is in Starfall

**Light's ceiling is five:** the Star Pond is one per Hold and houses four axolotls, plus the Olm. So the wisp pack is capped at 5.

## Packs, raids and growth

Henry's rule is "never an unstoppable clock".
- **Start:** each pack starts with 4 at level 3.
- **Lairs:**
  - A lair hatches its pack back up to its size, one every 2 minutes (a heron nest's pace), while any of the pack lives.
  - **When the last of a pack dies, its lair falls.** So the goal is the pack, not the building, and demolition doesn't decide it.
- **Raids:**
  - Gorf sends the packs **in turn**, one raid at a time, each declared a day ahead.
  - A raid takes **half the pack**, at least 2, and the rest guard the lair.
- **Growth:**
  - A raid that breaks or haunts its target adds one to its pack and a level to all of it, up to level 6.
  - At most one per pack per day.
  - Caps: shrikes 10, turtles 10, wisps 5.
- **A raid that's beaten** loses those killed. The lair hatches them back, and the pack's size doesn't grow.

**The raids:**
- **Shrikes** come by day and break their target, as heron flights do.
- **Turtles** march as a column.
- **Wisps** haunt their target till the next dawn. A building haunted till dawn is lost, as in the bog.

**At the Hold, heroes defend as they do now.** Defending the Hold comes before fleeing in every hero's rules, so a raid at the Hold is an ordinary fight: heroes defend if their odds are good, whatever the dread. So the dread decides the fights out in the Underbrush, at the packs and their lairs.

**Fear at home** (needs your answer). If you'd rather the dread also sent defenders running at the Hold, fleeing would have to come before defending for every hero, in every scenario. That would also change Gorf's croak at the Hollow.

**What holds the raids off while you focus:**
- defending heroes
- watch stumps: they hit turtles about 3 times in 4, but shrikes and wisps only about 1 in 4 or 5
- repairs

## Why a balanced Hold loses

- **Balanced:**
  - With four spearmen, four slingers and two axolotls, every pack of five or more holds its dread out in the Underbrush. No band you send stands, so no lair falls.
  - Raids at the Hold are fought with whoever can hurt that pack, and big raids win.
  - Packs that win grow by one a day.
- **Focused:**
  - Eight spearmen wipe out the shrikes, and the Rookery falls.
  - Meanwhile turtles and wisps raid in turn, and some win.
  - Then you re-arm, and turn.
- **The economy has to make this a choice.**
  - In the bog, a Hold's free dew at 30 minutes had a median of 180 to 650 (the README), and the builds-everything Elder's was about 940.
  - In the Underbrush, **ferns give half their dew in the shade**, which shows on each fern's panel.
  - The decisions test checks that one answer's full band is all a Hold can raise at a time.

## Showing why

- **The line at the top:** "PACKS: SHRIKES 6 (3) · TURTLES 4 (1) · WISPS 5 (0)".
  - It shows each pack's size, and in brackets how many of yours can hurt it well.
  - A pack your heroes could stand against is in the good colour, and the next to raid is in Gorf's.
  - It's the plan. The fight itself counts what's within 20 squares, as below.
- **A pack creature's or lair's panel:** "DREAD: 6 OF THE PACK HERE, 3 OF YOURS WHO CAN HURT IT."
- **The first fright from each pack, in the news:** "THE SHRIKE PACK'S DREAD SENDS PIP RUNNING: 3 OF YOURS AGAINST 6."
- **A reward's answers:** "DREAD: 3 OF 6", with the skull bubble.
- **The Frightened icon** and bubble on a fleeing hero.
- **The hero's panel:** "FRIGHTENED BY THE SHRIKE PACK'S DREAD".
- **Strike marks** show why a hero doesn't count.
- **The end account:** "THE TURTLE PACK WAS 9. 2 OF YOURS COULD HURT IT. IT BROKE THE HALL AT 41:20."

## The Underbrush

A new map, by a map agent:
- **The Hold** sits in a clearing in a thicket.
- **The three lairs** stand 25 to 35 squares out, in three directions, along paths through the brush.
- **The brush** slows walkers and hides what's in it until a hero is close. The lairs start unexplored.
- **Fewer, smaller fern glades,** and under the canopy ferns give half their dew.
- **Rock** for the caves, and **a deep pond** for the Star Pond.

## The Hold's start

- **Buildings:** the Hall, the Burrow, the Twig Loft, the Chorus Log, the Toad Hall and the Star Pond.
- **Dew and orbs:** 150 dew and one Sun Orb.
- **Two toads:** Pip, a slinger, and Bufo, a spearman.
- **Packs:** four in each, at level 3.
- **The first raid** is declared after the guided start.

## The guided start

Away from the Hold, because at home heroes defend whatever the dread.

1. "YOUR GOAL: WIPE OUT THE THREE PACKS OF THE UNDERBRUSH."
2. Two shrikes perch on the path, 12 squares out. "OFFER DEW FOR THE TWO SHRIKES."
3. Pip and Bufo take it. Bufo's spear can hurt them well and Pip's sling can't: one against two, and both flee. "A PACK'S DREAD SENDS HEROES RUNNING, UNLESS AS MANY WHO CAN HURT IT STAND TOGETHER."
4. "THE LINE AT THE TOP: EACH PACK, AND HOW MANY OF YOURS CAN HURT IT."

## Stories this should make

- **Spears first.**
  - Shrike raids break the Twig Loft on day two.
  - You set the Toad Hall to spears, hatch toads, and post rewards on lone shrikes for practice.
  - At SHRIKES 7 (8), your band walks up the path and nobody flees. The Rookery falls with its last shrike.
- **The pivot.**
  - Now eight spearmen are idle, and the turtles are 9.
  - You set the Toad Hall to slings, and the spearmen trade in one by one.
  - Your first two slingers flee from the column, and the turtles win a raid and grow to 10. You wait for more.
- **The wisp ring.**
  - The Rookery's fall left Sun Orbs. The Pond hatches to four axolotls, and with the Olm's light that makes five against five.
  - The ring holds its dread till the fifth light arrives, then breaks.
- **The balanced Hold.**
  - Four of each, and the line reads 6 (4), 5 (4), 5 (2).
  - Every band you send flees, the raids win more often than not, and the packs grow.
  - The end account names the pack, its size, and the four who could hurt it.

## The decisions test

**The Elders:**
- **Balanced:** keeps equal numbers of each answer.
- **Builds everything.**
- **Steady,** and **steady plus one rule** (raise the answer to the pack raiding next).
- **Focus, fixed order:** shrikes, then turtles, then wisps.
- **Focus, biggest first.**
- **Hit the raiding pack's lair:** attacks a lair while half its pack is out raiding.
- **Smart:** focuses where its able count is closest to a pack's size, re-arms once a pack falls, and guards each raid's target.
- **Idle, random.**

**The gates,** on 20 seeds:
- **Smart** wins 12 or more, in 45 to 70 minutes.
- **Balanced, builds everything, steady, and steady plus one rule** each win 4 or fewer.
- **The fixed focus orders and "hit the raiding pack's lair"** each win 8 or fewer.
- **Idle and random** lose.
- **Dew:** a slow Elder's median free dew at 30 minutes is under 300.
- **Each loss's end account** names the pack, its size, and how many could hurt it.

## Build order

1. **The dread:**
   - a spell on pack creatures
   - the count of who can hurt it well, by the strike each would use
   - the roll, standing at two thirds, and feeding
   - the reward answer
   - tests: a focused band stands, a mixed one flees, and nothing changes where there's no dread
2. **One weapon per toad,** if Henry says yes. Rerun the first three scenarios' decisions tests.
3. **Showing it:** the top line, the panels, the news, the end account.
4. **Packs:**
   - lairs that hatch back to the pack's size and fall with their last creature
   - raids in turn, taking half the pack
   - growth by raids won, with caps
5. **Shrikes,** and their art by an agent. **Wisps under the canopy.**
6. **The Underbrush:**
   - the map, by a map agent
   - shade on ferns
   - the start, the guided start, MAP: UNDERBRUSH on the title screen
7. **Tuning:**
   - the Elders
   - tuning turtles so 8 slingers reliably wipe out 8 turtles
   - tuning to the gates
   - a fresh-player test
   - the README

## Open choices

These are my defaults. The first two **need your answer**, because they change how heroes behave in every scenario.

1. **One weapon per toad** (needs your answer). A toad is a spearman or a slinger and changes trade at the Toad Hall (my default). Without it, toads count against shrikes and turtles at once, and massing toads answers two packs.
2. **At the Hold, heroes defend whatever the dread** (needs your answer). This is today's rule, and my default. The alternative is that the dread sends defenders running at home too, which puts fleeing before defending for every hero, everywhere, and changes Gorf's croak.
3. **Shrikes,** a new kind (my default), or herons warded with Resistance +10.
4. **The dread rolls, as the croak does** (my default). Or it always takes hold when the count is short, which is plainer. A rolled dread lets a hero of very high level and Wisdom stand alone. That's the "walls" problem from the bog: practised toads reach Defence 68. I'd raise it with you separately.
5. **Packs grow only by raids won,** one a day at most (my default), or also slowly with time.
6. **The goal is all three packs** (my default), or one the player chooses.
7. **Ferns give half their dew under the canopy** (my default), or the bog's economy.
