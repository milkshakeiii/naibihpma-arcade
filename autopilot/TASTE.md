# Henry's taste, for the autopilot

What every autopilot run designs against. Each line says where it comes from:
- `[his list]`: the list of loved and disliked games Henry wrote himself.
- `[answered]`: his answer to a question, with the date.
- `[his words]`: something he said while playing or reviewing, with where it is recorded.
- `[inferred]`: Claude's reading. Treat it as a hypothesis. Confirm it with him, or let a verdict settle it.

Edit this file only from his words or his verdicts. When a verdict teaches something general, add it here, with its source.

## The arrangement

- He wants to play games he did not design. The autopilot pitches, builds, tests and deepens them; he picks, plays and judges. `[answered 2026-12-01]`
- His time: 15 to 30 minutes, a few times a week. `[answered 2026-12-01]`
- Where: a desktop browser most days, a phone sometimes. `[answered 2026-12-01]`
- A demo without his music is fine. `[answered 2026-12-01]`
- Setting a game in one of his *Many Worlds* albums is a bonus, interpreted loosely. It is not a requirement. `[answered 2026-12-01]`
- Creature Fitter (`creature-fitter/`) is his own design, "not an automated game-design project". `[his words, creature-fitter/README.md]` Don't touch it, and don't pitch a near-copy of it. `[inferred]`
- Don't pitch near-copies of the games already in this repo either: Naibihpma Hold (Majesty-like village), Marshworks (amphibian city sim), No Mind Wing (draw your own ships, arcade RTS), Worldspan (tower game), Flowerku (Meowdoku flower puzzles), Monster Workshop (sokoban economy). He already has those. `[inferred]`

## What he wants from play

He picked three on 2026-12-01 `[answered]`:

1. **Build, then watch.** Fit a loadout or a system under hard limits, then see it run and be tested.
   - From his list: EVE Online, Siralim Ultimate, Cogmind, Rift Wizard, Noita, Factorio. `[his list]`
   - His own projects keep coming back to it: designing ships (No Mind Wing) and creatures (Creature Fitter), and his older repos (Lifeform, CreatureCommander, creaturesgame, monsterworkshop, screeps, battlecode, theaigames). `[inferred from repo names]`
2. **Hands-on control.** Real-time, moment-to-moment, with physical feel.
   - From his list: Race the Sun, Tyrian 2000, pinball, Dig Dug, Gauntlet Legends, Smash Bros. `[his list]`
3. **Crafted puzzles.** One clean problem at a time, up to the point of insight.
   - From his list: The Witness, Portal, Zachtronics "but only to a certain extent". `[his list]`

Also on his list, not picked or offered on 2026-12-01:
- **Systems that make their own stories,** often commanded indirectly: Dwarf Fortress, Majesty, Timberborn, Roller Coaster Tycoon, SimCity 2000, Zeus + Poseidon, Islanders. `[his list]`
- **Commanding at scale:** Homeworld, Warcraft III, StarCraft 2, Savage, chess. `[his list]`
  - What Savage is to him: "It's the fact that the units are so smart all you have to give them is suggestions and they figure everything out themselves". `[his words, nomindwing/MATCH.md]`
- **Sci-fi atmosphere:** EVE, Homeworld, Dual Universe, Dune: Awakening, Space Pirates and Zombies, Intergalactic Fishing. `[his list]`

Not picked when offered: **explore and collect** (wander a map, unlock zones, fill a book). Use it as a wrapper around a core, never as the core. `[answered 2026-12-01; the reading is inferred]`

His full list:
- Loves: Dwarf Fortress, EVE Online, Homeworld, Warcraft III, Savage: The Battle for Newerth, Pathfinder: WotR, Timberborn, Race the Sun, Factorio, Intergalactic Fishing, The Witness, Noita, Siralim Ultimate, Dune: Awakening, Cogmind, Rift Wizard, Roller Coaster Tycoon, Dave the Diver "minus the minigames", Majesty, Space Pirates and Zombies, Guns of Icarus, Dual Universe, Islanders, Zeus + Poseidon, Zachtronics "but only to a certain extent", Portal, SimCity 2000 and other old Maxis games, Gauntlet Legends, Dig Dug, pinball, Smash Bros, StarCraft 2, chess, Tyrian 2000. `[his list]`
- Dislikes: GTA, Counter-Strike, Roblox, DotA. `[his list]`

## What makes him stop playing

Five deal-breakers, each with an autopilot gate (`gates/README.md`):

1. **Solved it:** one best strategy, nothing left to discover. `[answered 2026-12-01]`
   - No Mind Wing round 1: "spread-out flak plus extra cores beats everything, whatever its shape". `[his verdict, nomindwing/ROUNDS.md]`
   - "A simple heuristic like 'steady' shouldn't do very well ideally, unless you put a lot of smarts in there." `[his words, hold/design/09-gorfs-bog.md]`
   - "You should need to focus on a counter (rather than simply HAVING a counter in your army)." `[his words, hold/design/10-the-underbrush.md]`
2. **Grind:** repetition without new decisions. `[answered 2026-12-01]`
3. **Too shallow:** not enough meaningful choices. `[answered 2026-12-01]`
   - No Mind Wing toy 1: good feel, no depth. `[his verdict, nomindwing/README.md]`
   - "You can just build whatever, and stuff happens, and you win." `[his words, hold/design/07-stakes-and-signals.md]`
4. **Slow start:** too much to learn before the fun begins. `[answered 2026-12-01]`
5. **Unexplained mechanics, especially when they also feel meaningless.** "Another thing that often makes me stop playing is unexplained game mechanics, especially when they additionally feel meaningless." `[his words, 2026-12-01]`
   - "I'm also still not noticing why my creatures succeed, it still feels like build city -> win." `[his words, hold/design/08-counters-and-causes.md]`

Number 5 sits with "show, don't tell", not against it. A mechanic should explain itself by what visibly happens. One that changes no decision is the meaningless kind; cut it.

## Limits

- **Show, don't tell.** Words name the goal and the controls. Rules, causes and advice show themselves in what happens on screen. "No one expects games to spell everything out in words. They just expect to see fear affect their units and then they figure out how to get around it." `[his words, 2026-11-30]`
- **No thinking against a clock he can't stop.** Planning games are self-paced or pausable. Real-time pressure belongs to direct control, and comes from the world, never an arbitrary timer. `[his verdict on Many Worlds Line, 2026-11-26]`
- **No mechanics that need hearing music.** Rhythm play, beats, instruments as creatures, events timed to a song. He didn't like Crypt of the NecroDancer. `[his words, game-design skill]`
- **Decisions must be able to lose,** and the player must see the difference they made. `[his words, 2026-11-29]`
- **Not spammy.** After No Mind Wing slowed down: "I'm loving the changes so far. Mostly the better AI. And the slower pace too. Was way too spammy before." `[his words, nomindwing/MATCH.md]`
- **No bolted-on minigames** that break the main loop (Dave the Diver "minus the minigames"). `[his list]`
- **No optimisation homework** past the point of insight (Zachtronics "only to a certain extent"). `[his list]`
- **Nothing like GTA, Counter-Strike, Roblox or DotA,** and no competitive twitch play. `[his list]`
- **Finished, not gray boxes.** "No rough prototype please, make it the full presentation." `[his words, hold/design/10-the-underbrush.md]` Polish bar 4 of 5. `[answered, game-design skill]`

## What reads as new to him

- "Suggestion 1 was too run of the mill for me" (Echo Raid: fly a ship at a fortress, with your earlier runs replaying as ghosts). `[his words, 2026-12-02]` A twist on a familiar shell isn't enough; the core thing you do should be one he hasn't done before. `[inferred]`
- "I didn't understand the suggestion 2 description" (Five Seconds). `[his words, 2026-12-02]` A pitch says plainly what you do with your hands and what you see happen. `[inferred]`
- "Something seems to be driving you towards very self-contained 'indie gem' ideas. Maybe try something a little more simulation-y or connected to my existing game ideas?" `[his words, 2026-12-02]` Pitch simulations with room to grow over months, and build on his own ideas where they fit. The five-minute demo is the first slice, not the whole game. `[inferred]`
- His own ideas worth building on (repositories):
  - the signature model in his astronomy game proposal, where power draw, heat and emissions make you detectable (webapi-game/astronomy)
  - the evolving terrarium (builder)
  - the EVE-like space game for agents, with factions, mining and motherships (cligame)
  - the tick-based persistent world (gridtickmultiplayer)
  - the creature-anatomy kingdom sim (RockCollector)
  - the Naibihpma world shared by Hold, Marshworks and Monster Workshop
  "Yes, a terrarium game is more like what I like making." `[his words, 2026-12-02]`
  Of run 3's pitches he picked the two built on his own ideas and passed on the one dressed only in an album. `[his pick, 2026-12-02]`
  Don't take over a project he's running himself (Creature Fitter above all); a new game can share its world or build on a dormant idea. `[inferred]`
- Quiet Survey, built on his astronomy proposal: "Looked like a very trivial movement game to me. I suppose you could gamify it to a point where it might be fun but that's not really the type of game I'm interested in making." `[his words, 2026-12-02]` Steering one ship around patrols isn't the kind of game he wants, even on top of one of his own models. `[inferred]`
- "I just flanked through everything." `[his words, 2026-12-02]` He finds the dominant plan in minutes. A gate's fixed plan has to be the best simple plan, not one the builder picked (H1 below). `[inferred]`
- "I failed one mission but it wasn't clear why." `[his words, 2026-12-02]` A failure is a mechanic too, and it shows its cause where it happens. `[inferred]`
- Selection: "I'm pretty happy with the DOS look. But I could hardly see any gameplay. The only thing was getting them to high ground on one level. Other than that it was just shine the light and that's it." `[his words, 2026-12-04]` A sim he only nudges has to fall apart when left alone, and the one lever has to be used for something besides "keep it on them". His play log shows he parks a control the moment parking works. `[inferred]`
- Asked how to change Selection, he chose "layout, then watch" (lay out the tank from a budget each season, then watch the season run) over more tuning of the live lamp. `[answered 2026-12-04]`
- The DOS look keeps landing: "As always, I'm pretty happy with the DOS look." `[his words, 2026-12-04]`
- His own ideas lean odd and specific: hide-and-seek across a galaxy, a train war fought over household objects as terrain, a terrarium where creatures evolve, a space game for AI agents to play. `[inferred from his repositories]`

## How to show him things

- "i don't really check the hub, i'd rather see things as claude messages vs the hub" `[his words, 2026-12-04]`
- "Honestly I would have hoped the builder would have caught the lack-of-gameplay issue itself with the work we've been doing to try to build game design skill." `[his words, 2026-12-04]`

These are in the game-design skill ("How Henry wants to be shown things"). In short:
- one-line pitches, near and far, no design document unless he asks
- quiet until there is something to play
- a guided first minute inside the game
- a verdict in about five minutes
- neutral, no selling
- keep, change or drop, plus notes

## Hypotheses to test

Each one is settled by his verdicts, or by asking him in one line on the hub.

- **H1.** He masters systems fast (Screeps "mastered", Zachtronics only so far). A kept game needs new situations to arrive faster than he solves them. `[inferred]`
- **H2.** A fitting or building screen is fun for him by itself, before anything runs. `[inferred]`
- **H3.** A new demo still gets a five-minute verdict, though his sessions are now 15 to 30 minutes. `[inferred]`
- **H4.** Phone play wants touch-first, short sessions; desktop play can be deeper. `[inferred]`
