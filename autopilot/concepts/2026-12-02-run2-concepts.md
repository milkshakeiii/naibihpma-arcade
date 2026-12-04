# Run 2 concept pages (2026-12-02)

Asked for in the chat after run 1. His words: "Suggestion 1 was too run of the mill for me and I didn't understand the suggestion 2 description." Aim: a core action he hasn't done before, described plainly. Sources this time include his repositories:
- an EVE-like space game for AI agents (cligame)
- a 32 v 32 Savage homage
- a terrarium where creatures evolve (builder)
- a fantasy kingdom sim with creature anatomy (RockCollector)
- a tabletop train war over household objects
- galactic hide-and-seek
- puzzle games (Elemental Combinations, Short Circuit)
- DraftChess

Seeds (one line each):
1. From Majesty and Roller Coaster Tycoon (watching minds you don't control react to what you built): you're a haunted forest scaring travellers as close to fleeing as you dare. **A.**
2. From his reinforcement-learning and creature repos: a creature that really learns from your rewards, then faces a cave alone. **B.**
3. From Savage (smart units) and Guns of Icarus (ship emergencies): you're a ship's computer that can only work doors, lights and vents. **C.**
4. From Timberborn's water and Noita's sand: build sand walls on a moon's beach, then watch the tide test them. **D.**
5. From Virtual History: three edits to a simulated civilisation, then watch centuries. Dropped: too hard to read why history went one way.
6. From galactic hide-and-seek: dropped as his own design.
7. From Cogmind: a ship made of what you shoot off enemies. Dropped: overlaps No Mind Wing and Creature Fitter.
8. From The Witness: an alien language decoded from pictures. Dropped: mostly reading.

---

## A. Haunt

**Player's sentence:** "I'm the haunted forest, and I want each traveller to reach the far side as frightened as possible without turning back."

**Main action and trade-off.**
- **Before each walk:** a moonlit path runs left to right with five hollows along it. You place scares from a small hand into the hollows: a snapping branch, a will-o'-wisp, a distant howl, a gust that blows out torches, falling leaves.
- **Then the traveller walks** and you watch. His nerve shows in his body: upright, hunched, shaking, and then bolting back the way he came. If he bolts, you lose him and his fear.
- **The score:** the more frightened he is when he reaches the far side, the more fear you harvest, which buys new scares.
- **The trade-off** is pushing him further against losing him.
- **Scares combine:** darkness makes lights more frightening, and a howl primes the next sound.
- **Travellers learn:** a scare he has already met tonight works half as well. He shrugs, and his "!" becomes "...".
- **Each night brings a different traveller:** a knight with a torch, a merchant whose dog barks at wisps, a deaf monk, a child who's brave until it's dark.

**Pace and pressure.** Placing is self-paced; each walk takes about 30 seconds to watch.

**World.** *The Enchanted Forest of Naibihpma*, loosely: a dark forest of soft greens and moon-blue, eyes in the hollows.

**First 60 seconds.**
- 0 s: the path, a knight with a torch at the left edge, three hollows, two scares in hand (branch, wisp). Goal: "SCARE HIM. DON'T LOSE HIM." Controls on screen: "DRAG A SCARE TO A HOLLOW · SPACE: LET HIM WALK".
- 0 to 10 s: a ghost hand drags the branch into the first hollow. The player places the wisp, and presses space.
- 10 to 30 s: he walks. The branch snaps: he jumps and hunches. The wisp: he shakes. He reaches the far side shaking, and a big pile of fear floats up.
- 30 to 60 s: the next night, the same knight. The branch snaps and he shrugs. A gust is in hand now: it blows out his torch before the wisp, and the wisp nearly makes him bolt.

**Rules before the first fun:** drag scares into hollows; he gets scared and shows it; if he bolts, you lose him. Three. Learning and combinations arrive at 30 seconds.

**Closest favourites:** Majesty (heroes with minds of their own), Roller Coaster Tycoon (designing thrills for guests and watching them react), Dwarf Fortress (small stories from systems).

---

## B. Raised

**Player's sentence:** "I'm raising a small creature that really learns from what I reward and scold, and then I send it into a cave alone with only what I taught it."

**Main action and trade-off.**
- **The yard (training):** the creature wanders a small yard and does things: sniffs, eats, pokes, flees. Click it right after it does something to give a treat; right-click to scold. It also learns from what happens to it, such as pain from thorns.
- **What it learns** shows over its head: a small picture of what it's about to do and why ("red berry → eat"). A panel of its habits shows which ones are strong and which are weak.
- **The expedition:** you send it into a cave and watch it go alone, with food, hazards and an exit. It lives or dies by its habits.
- **The trade-off:** habits generalise. Teaching it to go for things that glow helps with glowberries and kills it at the glowing spores. So what you teach, and in what order, is the game.
- **Each cave asks for something different:** spores, sleeping beasts that wake to noise, a river.

**Pace and pressure.** Training has no clock and no way to fail. An expedition takes about 40 seconds to watch.

**World.** *Stellar Cartography*, loosely: a small alien creature on a rogue planet's surface station, and caves of crystal and spores below.

**First 60 seconds.**
- 0 s: the yard, the creature, a red berry. Goal: "TEACH IT TO REACH THE EXIT". Controls on screen: "CLICK IT: TREAT · RIGHT-CLICK: SCOLD · SPACE: SEND IT".
- 0 to 15 s: it sniffs the berry and eats it. A ghost hand clicks it: a treat. "Berry → eat" appears over its head and grows bold.
- 15 to 30 s: it pokes a thorn bush and yelps. "Thorns → back away" appears without being taught.
- 30 to 55 s: SEND IT. A short cave: it eats two berries, backs away from a thorn tunnel, finds the long way round, and reaches the exit.
- 55 to 60 s: the next cave shows glowing spores beside glowberries.

**Rules before the first fun:** treat and scold; it learns, shown over its head; send it, and it acts alone. Three.

**Closest favourites:** Siralim Ultimate (creatures), Savage (units that act for themselves), Dwarf Fortress (creatures with minds). Far in form: training by reward isn't on his list, though his reinforcement-learning repository is.

---

## C. Ship's Computer

**Player's sentence:** "I'm the computer of a ship whose crew think for themselves; I can't give them orders, only open doors, switch lights and vent air, and I have to get them through a fire spreading across the decks."

**Main action and trade-off.**
- **The ship:** a side-view cutaway of eight rooms.
- **The crew act on their own:** they go about their jobs, walk toward light, avoid dark rooms, and run from fire they can see.
- **Your controls:** each door (open or shut), each room's light, and each room's vent.
- **How fire behaves:** it spreads through open doors into rooms with air. A shut door holds it back for a while. Venting a room puts out its fire at once, and kills anyone still in it.
- **The trade-off:** every tool that stops the fire also gets in the crew's way.
- **Each scenario is a different emergency:** fire, a hull breach that pulls air out, a boarding creature that hunts by sound.

**Pace and pressure.** It runs in real time, and space pauses it at any moment. You can act while paused, so you never have to think against a clock.

**World.** *Lost Wing*, loosely: a cut-off ship alone in the dark. Gunmetal decks, amber lights, orange fire.

**First 60 seconds.**
- 0 s: four rooms, one crewman in the galley, a fire starting next door. Goal: "GET THE CREW TO THE PODS". Controls: "CLICK DOORS, LIGHTS, VENTS · SPACE: PAUSE".
- 0 to 10 s: he backs away from the fire into a dark corridor and stops. A ghost hand switches on the light at the pod bay; he walks toward it.
- 10 to 25 s: the fire creeps toward the corridor. Shut the door behind him, and the fire presses against it.
- 25 to 40 s: he reaches the pods. Vent the burning room: the fire goes out with a rush of air.
- 40 to 60 s: the next deck has two crew, one of them right beside the fire. Venting now would kill him; light his way out first.

**Rules before the first fun:** crew walk toward light; doors hold fire back; vents put fire out and kill anyone inside. Three.

**Closest favourites:** Savage (smart units, suggestions), Guns of Icarus (ship emergencies), Dwarf Fortress (systems that make stories).

---

## D. Low Tide

**Player's sentence:** "Between tides I build sand walls on a moon's beach to protect my lander, then I watch the tide come in and see which of my walls hold."

**Main action and trade-off.**
- **Building:** a top-down beach, the lander in the middle, the sea at the edges. Drag to pile sand, right-drag to dig.
- **Sand is limited:** you get it only by digging, and a hole near the lander fills with water when the tide comes.
- **The tide:** press space and it comes in. The water is simulated: it flows, finds gaps and eats loose sand. Packed sand (piled twice) holds longer.
- **The moon** shows where the next tide comes from: a swell from the west, then a tide along a channel from the north, then a cross-current.
- **The trade-off:** a wall that holds one tide is in the wrong place for the next. Dig channels to send water around, or build walls to block it, with sand you have to take from somewhere.

**Pace and pressure.** Building has no clock: the tide waits until you let it in. Each tide takes about 20 seconds to watch.

**World.** *Stellar Cartography*, loosely: a lander on a moon's grey beach, under a huge ringed planet, with a slow silver sea.

**First 60 seconds.**
- 0 s: the lander, the sea to the east, the moon low in the east. Goal: "KEEP THE LANDER DRY". Controls on screen: "DRAG: PILE · RIGHT-DRAG: DIG · SPACE: LET THE TIDE IN".
- 0 to 15 s: a ghost hand drags a short wall east of the lander. The player extends it, and presses space.
- 15 to 35 s: the tide rolls in, chews the wall's thin end and stops a hand's width from the lander. "TIDE 1: DRY".
- 35 to 60 s: the moon is now in the north. The next tide will come down the dry channel north of the lander, and the east wall is useless. The player digs sand from the east wall to build a dam across the channel.

**Rules before the first fun:** pile and dig; water flows and eats sand; the moon shows where the tide comes from. Three.

**Closest favourites:** Timberborn (water you build against), Islanders (calm placing), Noita (simulated material). Far in form.

---

# After the outside review

A fresh reviewer read the brief (now including his reaction to run 1 and his repositories) and pages A to D. It said none was ready as written:
- **A, Haunt:** "put scares in order weakest to strongest, don't repeat one" wins; the bolt point is a hidden number. **Dropped.**
- **B, Raised:** waiting for the creature to do something to click; the learning is hidden or obviously scripted (and he writes RL code); it sits near his own projects. **Dropped.**
- **C, Ship's Computer:** FTL's door panel turned into a whole game, so "run of the mill" is a real risk; fixed emergencies are solved once. **Not pitched** (its fix would also take away the pause, which his limits keep).
- **D, Low Tide:** the freshest, but a ring of packed sand is never wrong; "pile twice" is invisible; the moon rule is arbitrary. **Revised below (D2).**
- **Its proposal, Boss Rush reversed:** taken up below (E).

## D2. Low Tide, revised

**Player's sentence:** "You keep a lander dry on a moon's beach: between tides you pile sand walls and dig channels, then watch the water come in and find the gaps."

**What changed:**
- **The ring can't win.** Sand comes only from digging, and the beach around the lander is rock, so a full ring costs more sand than any tide gives you. You have to choose where to block and where to let water pass.
- **Where the tide comes from is visible, not a rule:** while you build, the sea is already creeping in on the sides it will come from. Later tides come from two sides at once.
- **Packed sand looks different:** darker and ridged.
- **The beach carries over:** what held stays; what washed away is gone, and the water reshapes the beach. Each tide is repair and change on a beach that's different from the last, never rebuilding from nothing.

## E. Boss Rush (reversed)

**Player's sentence:** "You're the boss at the end of a space shooter: each key fires a different bullet pattern, and you try to corner a computer pilot who dodges like a good player and stops falling for patterns it has seen."

**Main action and trade-off.**
- **You are a huge ship** across the top of the screen. Each of five keys fires a pattern: a sweep, a ring, an aimed burst, a wall with a gap, a slow homing mine.
- **The pilot,** a small ship below, dodges by looking a second ahead, and chips at your core when you leave it an opening.
- **Heat:** patterns use up a heat bar, so you can't fill the screen. The game is herding: a sweep pushes the pilot left, then the wall's gap closes on it.
- **Pilots learn:** each one gets better at a pattern it has seen (it flinches less, and reads it sooner), so repeating a trap stops working.
- **Pilots differ:** one darts; one is shielded on one side; one hugs the bottom.

**Pace and pressure.** Real-time direct control: you are the boss, your hands on the keys. Patterns are slow and chunky enough for 15 FPS.

**World.** *Lost Wing*, loosely, from the other side: you're the fortress, and the lone fighter is the lost wing's last pilot.

**First 60 seconds.**
- 0 s: your ship across the top, a pilot below. Keys on screen: "1 SWEEP · 2 RING · SPACE: AIMED BURST". The heat bar. Goal: "CATCH THE PILOT".
- 0 to 10 s: you fire a ring, and it slips through a gap.
- 10 to 25 s: a sweep from the right pushes it left, and an aimed burst into the corner catches it. It explodes; the next pilot launches.
- 25 to 45 s: you try the same trick, and it flinches early and slips out. Its icon shows that it knows the sweep.
- 45 to 60 s: the wall with a gap arrives as a new key.

**Rules before the first fun:** keys fire patterns; patterns cost heat; pilots learn what they've seen. Three.

**Closest favourites:** Tyrian 2000 turned around, chess (cornering a piece), Rift Wizard (combining patterns).
