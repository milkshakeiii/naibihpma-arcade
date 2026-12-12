# Run 14 concept pages (2026-12-12)

Pitch lane: one pitch open (Tomorrow's Grid), so this run adds two. Selection is at `ready`, waiting on his verdict.

Where to aim, from his words and picks: simulations with room to grow, built on his own ideas (he picked the two built on his ideas in run 3, and "a terrarium game is more like what I like making"); not a movement game (Quiet Survey); a lever he can't park (Selection's lamp); "layout, then watch" was his own choice for Selection. To vary from Selection, the seeds below avoid a second population-in-a-tank and lean on two of his other ideas: the train war over household objects, and his bot-programming repositories (Screeps, Battlecode, theaigames, the space game for agents).

Seeds:
1. His train war over household objects as terrain: toy railways across a bedroom floor, two sides fighting for the forts. **A.**
2. His bot repositories (Screeps "mastered", Battlecode, theaigames) and his space game for agents: you write the few rules a drone swarm lives by, against a rival swarm that rewrites its own. **B.**
3. His hide-and-seek across a galaxy, from the seeker's side: place listening buoys, read the flashes, close the net. **C.**
4. From Intergalactic Fishing and Dave the Diver: a fishing town on an alien sea whose shoals really breed and move. **D.**
5. From Savage's smart units: a commander who places flags while squads interpret them. Dropped: too near No Mind Wing and Hold's indirect command.
6. From *Virtual History*: write a village's laws and watch a century. Dropped: the same shape as Selection (lay out, then watch a population), pitched while Selection waits on his verdict.
7. From Noita and Dig Dug: a drill through a falling-sand crust. Dropped: a near-copy of Comet Core.
8. From the Inventor Museum track: restore a hall of perpetual-motion machines. Dropped: a Zachtronics puzzle shell, past "only to a certain extent".

---

## A. Toy Line

**Player's sentence:** "I'm a kid laying a tin railway across the bedroom floor (up a ramp of books, under the bed, round the cat) so my trains get my toy soldiers to the block forts before my sister's railway does."

**The simulation:**
- **The floor** is the map, top-down: floorboards, a rug (trains slow on it), a stack of books (a plateau; ramps cost two pieces), the dark under the bed (trains vanish and reappear), a sleeping cat.
- **Forts** (block castles) and **toy towns** (cargo: soldiers, blocks, marbles). A fort flies the flag of whoever has delivered more soldiers to it.
- **Two railways:** yours (blue tin) and your sister's (red), an AI that lays track by the same rules and goes for the forts you're not holding.
- **Trains run themselves** on the track, loading at towns and unloading at forts. Where two lines cross, a crossing piece lets both through, but two trains on it at once crash: tin cars scatter and the cargo spills.
- **The cat** wakes each evening and walks a path across the floor, knocking off any piece in its way. Its path shows as paw prints before the evening runs.

**Main action and trade-off.**
- **Before each evening:** a box of a few pieces (straights, curves, a switch, a ramp, a crossing). Lay them, self-paced.
- **During the evening** (about a minute, pausable): flip switches by clicking them, to send a train to the fort that needs it or to hold it back from a crossing.
- **The trade-off:** a short line to a near fort is safe and slow to matter; a line through the middle reaches more forts but crosses hers, and crossings are where trains die.

**How it grows:** more rooms (the kitchen table, with a cliff edge; the bath, with water), new cars (crane, tanker, a mail car that only scores at towns), sisters and brothers with different habits, a campaign through the house.

**Pace and pressure.** Laying track is self-paced. The evening runs in real time with pause; the switches are hands-on. Pressure comes from her trains and the cat.

**World.** *The Marvelous Electrical World of Tomorrow*: a 1950s tin train set on Maple Street, a bedroom lamp's warm light, a toy-store "railway of tomorrow".

**First 60 seconds.**
- 0 s: the floor, your station (a shoebox with a blue roof), one block fort across the boards, a box of six pieces in the corner. Goal: "GET YOUR SOLDIERS TO THE FORTS". Controls: "CLICK: LAY A PIECE · R: TURN IT · ENTER: RUN THE EVENING".
- 0 to 20 s: a ghost line from station to fort, six pieces long. You lay them; each clicks into the last.
- 20 to 35 s: ENTER. The lamp dims to evening. Your train loads three soldiers, chugs over, they hop off, and the fort's flag goes blue.
- 35 to 60 s: next box. Red track appears from the far wall, heading for a second fort, and its line crosses the gap you'd need. A switch piece is in your box. That evening a red train and yours meet at the crossing: tin cars scatter.

**Rules before the first fun:** pieces join into track and trains follow it; soldiers delivered hold a fort; two trains on a crossing crash. Three.

**Closest favourites:** Factorio (rail networks), Islanders (placing pieces on a small map), Majesty and SimCity 2000 (watching your build run), Dig Dug for its toy-box look. His own: the train war over household objects.

---

## B. Standing Orders

**Player's sentence:** "I write the handful of rules my mining drones live by, then watch them work an asteroid against a rival swarm that reads my rules and rewrites one of its own each round to beat them."

**The simulation:**
- **An asteroid** near Vesta, one screen: ore seams, two bases, dust that hides drones beyond two tiles, a slow day and night.
- **Drones:** miners, haulers and guards. Each kind runs a stack of up to four rule cards, top first: "IF [condition] THEN [action]".
  - Conditions: cargo full, enemy near, seam empty, ally hurt, night, base attacked.
  - Actions: mine nearest, mine richest, go home, flee, fight, follow a miner, guard base.
- **The rival swarm** runs the same card system, and its cards are visible. After each round it changes one card to answer whatever of yours earned most (your miners never flee, so it fields raiders; your guards hug the base, so it mines the far seams).
- **Each drone shows the card it's running** as a small icon over it, so you see which rule fired.

**Main action and trade-off.**
- **Between rounds,** self-paced: reorder, swap or add cards, and spend ore on drones.
- **A round** runs about a minute, pausable, and you watch. You can't touch a drone.
- **The trade-off:** guards against miners, safety against yield, greedy far seams against close thin ones. A rule that wins one round is the one the rival goes after.

**How it grows:** new drone kinds and cards, several asteroids and a belt, rivals with their own styles, a persistent belt that keeps running your rules overnight (his tick-based world), and swarms written by other people or other AIs (his space game for agents).

**Pace and pressure.** Self-paced between rounds; rounds pause. Pressure comes from the rival's changes.

**World.** *Stellar Cartography*, at its end: a dusty rock near Vesta, dim sun, the glow of drill heads.

**First 60 seconds.**
- 0 s: the asteroid, your base, three miners, one seam. Your miners' card stack: "IF CARGO FULL → GO HOME" over "MINE NEAREST". Goal: "MORE ORE THAN THEM IN FIVE ROUNDS". Controls: "DRAG CARDS · ENTER: RUN".
- 0 to 20 s: ENTER. Miners drill, fill, fly home; each shows its card icon as it switches. The ore count climbs.
- 20 to 40 s: round 2. Red drones arrive at your seam; theirs show "IF ENEMY NEAR → FIGHT". Two of your miners pop.
- 40 to 60 s: the card box offers "IF ENEMY NEAR → FLEE". You put it on top. Round 3: your miners scatter home when red comes, and survive. Their card changes too: now they mine your seam while you're gone.

**Rules before the first fun:** drones run their cards top first; you edit cards between rounds; the rival edits its cards to beat yours. Three.

**Closest favourites:** his Screeps, Battlecode and theaigames repositories; Savage ("all you have to give them is suggestions"); chess (reading the opponent's move); Factorio (watching your system run). Zachtronics, kept short: four cards a drone.

---

## C. Seeker

**Player's sentence:** "I'm hunting a smuggler hiding in a star cluster: each night I park my few listening buoys and one cutter, then watch his engine flashes and refuelling stops to guess where he'll run before he reaches the gate."

**The simulation:**
- **A cluster** of about twenty stars joined by lanes, some with fuel stations, one gate.
- **The smuggler** is an AI that must refuel every three jumps, and burns light up only inside a buoy's range. He sees your buoys, avoids watched lanes, and learns your habits across nights.
- **You:** three buoys to place each day, and a cutter that moves two lanes. You catch him by ending on his star.

**Main action and trade-off:** watch where he is likely to be, or block where he must go. Leaving a lane open on purpose is bait.

**How it grows:** several smugglers, informants, bigger clusters, his signature model (your own cutter's burns are heard).

**World.** *Stellar Cartography*.

**First 60 seconds.** A star map, a last-seen flash, three buoys to drag. Night runs: one flash at a station two jumps off. Move the cutter; the next night he jumps past a dark lane.

**Rules before the first fun:** buoys see burns in range; he must refuel; the cutter catches by sharing a star. Three.

**Closest favourites:** EVE (hunting), chess. His own: hide-and-seek across a galaxy.

---

## D. Shoal Town

**Player's sentence:** "I run a fishing town's boats on an alien sea where the shoals breed, school and move with the water's warmth; each season I say where every boat nets, then watch the catch come in and the stock answer, while rival towns fish the same shoals."

**The simulation:** shoals as populations that breed and migrate with temperature; boats that net where told; rival towns that fish too; prices at the dock.

**Main action and trade-off:** fish hard now or leave stock to breed; take the far shoals the rivals don't reach.

**World.** *Stellar Cartography*'s distant moons, loosely; Intergalactic Fishing's calm.

**First 60 seconds.** A sea map, two boats, three shoals drawn as clouds. Send both to the big shoal; it shrinks; next season it's smaller.

**Rules before the first fun:** boats net where sent; shoals breed from what's left; rivals fish too. Three.

**Closest favourites:** Intergalactic Fishing, Dave the Diver (the fishing, minus the minigames), Timberborn (a resource that renews).

---

# After the outside review

A fresh reviewer read the brief (his words, his list, his ideas, the games he has) and pages A to D, without the checks.
- **On the set:** A, B and D all work as "set it up, then watch about a minute", like Selection, which he hasn't judged yet. If that loop fails him there, all three go down with it.
- **A, Toy Line:** "Tomorrow's Grid with toys": lay lines by day, flip switches in the evening, the same shape as the pitch already open. The trade-off has an obvious answer (don't cross her line). The cat warns you ahead, so it makes no stories. Growth is new rooms and cars, content as the core. **Dropped:** it would sit beside Tomorrow's Grid as its twin. His train-war idea stays free for a better fit.
- **B, Standing Orders:** the strongest of the four. The card icon over each drone answers "not noticing why my creatures succeed", and the adapting rival answers "steady shouldn't do very well". After a month, though: a small card space gets solved by one sturdy stack, and adding cards turns it into homework. Growing it toward "swarms by other AIs" walks into his space game for agents. **Revised as B2.**
- **C, Seeker:** cops and robbers on a graph, solvable; "shine the light" again. Agreed, dropped.
- **D, Shoal Town:** "fish half" is the steady heuristic; the line runs three clauses. Agreed, dropped.
- **Its proposal, Free Port:** taken up as E, with a fix for the parked lever.

## B2. Standing Orders, revised
- **Each asteroid is a new rock and a new rival.** Rocks differ (dust that hides drones, seams that run out and new ones that crack open mid-round, a night that falls faster), and each rival swarm has its own style (raiders, a turtle that walls its seams, a swarm of cheap miners). A stack that wins one asteroid is the wrong one for the next.
- **The rival still rewrites one card after each round,** aimed at whichever of your cards earned most, and its change shows on its stack.
- **The card set stays small** (about a dozen cards, four slots a drone); the decision is order and mix, not more cards.
- **Growth stays with rocks and rivals,** never with swarms written by other AIs, which is his space game's idea.

## E. Free Port

**Player's sentence:** "I run the only station in a lawless asteroid belt; two dozen captains mine, haul, borrow and sometimes turn pirate on their own, and I steer them only through what my station buys, what it charges, and who it lets dock."

**The simulation:**
- **Captains,** each with a ship, cargo, credit, debt, nerve and a memory of how the station treated them. Each picks its job (mine, haul, or raid) by what pays now. A small thought icon over each ship (ore, coins, a skull, a frown at you) shows why it does what it does.
- **The belt:** rocks of ore and ice, a slow drift of pirate risk toward wherever cargo moves.
- **Convoys** come by on their own schedule wanting one good (ice this time, ore the next), shown on the map a few days ahead as a dot on the edge. They pay well for stock you have on hand.
- **The station:** credits, a store of each good, a docking ring that holds a few ships.

**Main action and trade-off.**
- Three levers, at any time: what you pay for each good, the docking fee, and who may dock (click a ship to turn it away or let it back).
- High ore prices bring miners; cargo brings pirates; pirates drive off haulers; turning a broke captain away can make a pirate of him. A convoy wanting ice means changing prices days ahead, and the belt takes time to answer.
- **The trade-off:** stock for the next convoy against credits now, and a busy belt against a safe one.

**How it grows:** rival stations, factions formed from captains' alliances, motherships, and a belt that keeps ticking between sessions (his tick-based world).

**Pace and pressure.** Real time with pause; days pass in seconds, and you can stop at any moment to change a lever. Pressure comes from the belt: pirates, convoys, captains who remember.

**World.** No album required; *Stellar Cartography*'s rogue objects, loosely. A DOS-look belt, a ring station, ships drawn as small sprites with icons over them.

**First 60 seconds.**
- 0 s: the station in the middle, eight captains' ships, ore rocks and a ring of ice. Goal: "KEEP THE PORT OPEN. MEET THE CONVOYS." Controls: "CLICK A PRICE: RAISE OR LOWER · CLICK A SHIP: DOCK OR DENY · SPACE: PAUSE".
- 0 to 20 s: raise the ore price. Ore icons pop over three ships; they turn to the rocks, mine, and dock. The ore store fills, credits fall.
- 20 to 40 s: a red dot appears at the edge: a convoy in five days, wanting ice. Nobody mines ice; you raise its price, and two miners switch.
- 40 to 60 s: a skull icon appears over a captain with debt and no cargo. He turns red and goes after a laden hauler; its cargo spills. Deny him the dock, and he leaves; let him in, and he pays his debt but others frown.

**Rules before the first fun:** captains go where the pay is; cargo draws pirates; whoever you turn away remembers. Three.

**Closest favourites:** Majesty (steering by money, not orders), Roller Coaster Tycoon (thought icons over each guest), EVE Online (a belt economy), Dwarf Fortress (characters with memories make stories). His own: the space game's belt, the tick-based world.
