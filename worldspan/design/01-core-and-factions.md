# Worldspan, document 01: core mechanics and the seven factions

Draft 2, 2026-11-29. A fresh reviewer read draft 1. This draft fixes what it found:
- towers can no longer shoot bridges;
- two "to the map's edge" weapons now have limits;
- Marsh turtling no longer pays;
- the Chronicle's comeback rules are cut from three to one;
- the Radiants' Heat rule is replaced;
- the default pace is now simultaneous turns;
- four claimed interactions are corrected, because the rules couldn't produce them.

**Henry's review, the same day:**
- simultaneous turns, "better than gameplay becoming twitchy";
- the guesses for Lost Wing and Background Music Radiation are fine;
- destroying the Core is the win;
- 6 to 7 pieces a faction is good for a start.

Working title. A PvP tower-building strategy game inspired by *NetStorm: Islands at War* (1997), with one faction for each album of *Many Worlds*. Only the core rules and the factions are here. The first minute, the demo slice and the art come in later documents, after Henry has reviewed this one.

Every number is a first draft for a simulation to tune. "Tile" is one 8x8 square of the logical screen.

## The world

The seven worlds of *Many Worlds* have broken apart. Their pieces drift in a dark, starry gulf called the Between. (The collection's cover shows a train on a starry viaduct passing all seven worlds.) Each player holds a home island torn from one world. Between the homes float islets of debris from all seven worlds, and on some of them Light Wells rise.

A player wins by spanning the gulf with viaducts, building towers along them, and destroying the enemy's Core.

**The player's sentence:** "I'm the keeper of a broken world, throwing bridges across the void to take the Light Wells and bring my towers within reach of my rival's Core."

## What comes from NetStorm, and what changes

From NetStorm's manual and fan guides. NetStorm is built on three spatial limits that overlap:
- bridges decide where you can build and how supplies reach you;
- energy fields decide where things can be born;
- firing geometry decides what can hit what.

Money matters less than any of those. Worldspan keeps all three.

| NetStorm | Worldspan |
|---|---|
| Random bridge pieces in a rack. New pieces arrive cracked and harden if you wait. | Kept. The rack refills more slowly, so laying fast is a choice rather than a twitch race. |
| A bridge not connected to anything crumbles. | Kept and made bigger: cut a limb off from the Core and its bridges start to crumble. Whatever stands on them falls unless you reconnect in time. |
| The build stream runs visibly from the Workshop to the new unit. | Kept, and income travels the same way: Light moves along your viaducts as visible pulses. |
| Generators' fields overlap to unlock higher-level units. | Kept as tiers. A tier-3 piece needs three of your Sources overlapping. |
| "The stronger a weapon is, the less versatile it is." A Thunder Cannon fires down one fixed line, and a cheap Disc Thrower in its blind spot kills it. | Kept as the first design rule for every faction. |
| A tower shoots the closest target and stays locked on it, even if the target can't be hurt, so blockers soak fire. | Kept. |
| Exploding units damage their neighbours and set off chain explosions. | Kept. |
| Salvaging your own unit cracks the enemy bridges next to it. | Kept. |
| Two Outposts started on the same island cancel each other out. | Kept, wider. Any two pieces placed on the same tile in the same planning turn cancel each other. |
| Guns shoot units. Bridges break only from explosions, Dust Devils and similar. | Kept. Towers never target bridges. Bridges break only from explosions, salvage, crumbling and the few pieces built to break them. |
| Real time, with a racing, twitchy bridge game. | **Changed** by default to simultaneous turns: both players plan with the clock stopped, then watch five seconds of fighting. Real time is the same rules with the clock always running (question 2). |
| The win comes from capturing the priest with walking transports and sacrificing him. | **Changed.** There are no walking units. You win by destroying the Core. |
| Golems carry crystals. | **Changed.** Light flows along the viaducts. You cut supply by cutting bridges or killing Taps. |
| Knowledge comes only from sacrificing priests, and it carries across games. | **Changed.** Each faction has a fixed roster, and tiers come from where you build. |
| Late games stall once every geyser runs dry. | **Changed.** New Wells keep rising, always on the contested middle islets. |
| Three Furies plus Sun, and you can mix them. | **Changed.** Seven factions, one per album. You pick one before the match. |

## Core rules

### 1. The Core

- Your Core sits on your home island: 3x3 tiles, 5000 HP.
- It acts as a Source (rule 4), the place where income is collected, and the start of every build stream.
- It never moves and doesn't shoot.
- If it's destroyed, you lose.

**Why the Core and not a priest:** capturing a priest needs a transport to walk out and carry him back, and you asked for no walking units. The Core keeps NetStorm's priority order. You siege the outer works first, and the Core falls last.

### 2. Span: viaducts from a rack of random pieces

Your **span** is your home island, plus every bridge tile and islet that's connected to it through your own pieces.

**The rack:**
- You hold a rack of 4 bridge pieces. Each piece is a random shape of 2 to 5 tiles: straights, L's, T's, S's and spurs.
- Bridges are free.
- After each fight round, one empty slot refills with a new random piece.
- A new piece arrives **cracked** (120 HP) and hardens after four fight rounds in the rack (400 HP). The rack shows each piece's progress.
- A cracked piece you lay stays cracked.
- So laying quickly gets you weak bridges, and waiting gets you strong ones.
- **Towers never shoot bridges.** A bridge tile loses HP only from explosions next to it (rule 6), salvage, crumbling, and the few pieces built to break bridges: Gorf's Croak, 'Oumuamua, and the Gravitational aura.

**Placing a piece:**
- Rotate it, then place it touching your span.
- It can't overlap anything.
- To join an islet, the bridge's end must meet the islet's edge exactly.

**Crumbling:**
- A piece that isn't connected to your Core crumbles one tile every 3 seconds, starting from the tile farthest from the break.
- Reconnect it before the crumbling reaches you, and it stops.

**Enemy bridges:**
- You can't build onto an enemy's span.
- You can lay pieces right next to it to block it in, as in NetStorm's "wrapping".

### 3. Light: Wells, Taps and pulses

**Wells:**
- Light Wells sit on islets. Each holds 3000 Light.
- Every 3 minutes a new Well rises on one of the middle islets, which pulls play toward the centre.

**Taps:**
- A **Tap** (300 Light, 600 HP) built on a Well sends a pulse of 100 Light every 5 seconds.
- The pulse travels along your span, at 5 tiles a second, to your nearest Core or Relay.
- You can see every pulse moving. If you cut the path, the pulses stop where the cut is and wait there.

**Relays** (600 Light, 1500 HP) are NetStorm's Outposts:
- A Relay claims a neutral islet: only you can build on it.
- It collects pulses.
- Build streams can start from it.

**Spending:**
- Spending Light sends a **build stream** from your nearest Core or Relay along your span to the build site, at the same 5 tiles a second.
- A piece comes alive when the stream reaches it.
- If the stream's path is cut, the stream waits where it is.

Draft 1 also had a kill reward. It's cut: it snowballed, and it added one more thing flying across the screen.

### 4. Sources and tiers

**Sources:**
- Each faction has a **Source** building. Your Core counts as one too.
- Each Source gives off a field with a radius of 10 tiles.
- You can only build inside a field.

**Tiers:**
- A tier-1 piece needs the field of one Source.
- A tier-2 piece needs two of your fields overlapping where it stands.
- A tier-3 piece needs three.
- To bring heavy guns forward, then, you plant Sources along the viaduct. NetStorm called this a "power line".

**Fields count only when a piece is placed.** Killing a Source doesn't switch off the towers it helped place. They keep firing. Tomorrow Electric is the one exception (below).

### 5. Towers and geometry

**Where towers stand:**
- A tower stands on an island tile, or floats on its own rock touching a bridge tile.
- As long as that tile stands, the tower is held up.

**How towers attack:**
- Every attack has one of seven shapes, and each shape has its own icon (see the table below).
- Walls, mirrors and utility pieces don't attack.
- The player never picks a target directly. A tower shoots the **nearest enemy piece it can see and reach**, and stays locked on it until that piece is gone or out of sight.
  - Bridges are never targets.
  - Shots hurt only enemies.
- **You choose targets by where you build.** To kill a Survey Dish first, place your gun so that the Dish is the nearest thing it can reach. The ghost preview (see "Feedback without text") shows what that will be before you place it.
- All the skill is in where you put a tower and which way it faces.

**Reach and the map:**
- No gun reaches farther than 40 tiles.
- Home Cores sit at least 70 tiles apart.
- So nothing can hit a Core from a home island. Every siege has to cross the gap.

**Height and line of fire:**
- Pieces are **low** or **tall**.
  - Low: bridges, Taps, barrier posts, small guns.
  - Tall: big guns, walls, Sources, the Core.
- Ring, Cone and Line shots stop at the first tall piece in their path, friend or enemy.
- Lobs fly over everything.
- Field and Aura effects ignore height.

| Shape | Icon | Reach | Typical use |
|---|---|---|---|
| Ring | circle | 360°, short | cheap, versatile, weak |
| Cone | wedge | 60° in a facing you set, medium | the mainline gun |
| Line | arrow | one cardinal direction you set, long | heavy siege; anything outside its line is in a blind spot |
| Lob | arch | 360°, at least 4 tiles away, medium | goes over walls; slow; small splash |
| Field | two posts | between two posts in a straight line, up to 12 tiles apart | a wall or a trap |
| Aura | glow | every enemy piece within a radius, all the time, without aiming | short reach; hits everything near it at once |
| Drift | tumbling rock | a slow body sent down one cardinal line | breaks bridges along a lane; it can be shot down |

**How the cheap guns get forward.**
- The way in is NetStorm's leapfrog. Short guns are versatile, and long guns are narrow.
- A Line gun placed just outside the enemy's Ring and Cone reach can hit them, and they can't hit back.
- A wall in front of your guns soaks the enemy's fire, because their towers lock onto the nearest piece.
- Each step of the viaduct is covered by the step behind it.

### 6. Destruction

**Falling:**
- When a bridge tile is destroyed, anything held up only by that tile falls into the Between and is lost.
- When a limb is cut off and crumbles, its towers go with it, one by one, as the crumbling reaches each tile.

**Explosions:**
- A destroyed tower explodes. It deals 25% of its own maximum HP to every piece in the 8 tiles around it.
- The blast also cracks hardened bridge tiles nearby, and breaks cracked ones.
- Tight clusters therefore die together, the way they did in NetStorm.

**Salvaging:** a controlled detonation of your own piece.
- It refunds 25% of the piece's cost.
- Its blast hits only bridges, enemy and friendly alike. You can use it to break into an enemy's span.

**Cutting:** you cut an enemy span by killing a tower that stands next to a narrow neck. Its explosion breaks the cracked tiles and cracks the hardened ones, and the bridge-breaking pieces do the rest.

**Repair:** a piece that is connected to your Core and hasn't been hit for 10 seconds repairs 2% of its HP a second.

### 7. Sight: seen or unseen

- Every piece is either seen or unseen by the enemy. Towers can only target pieces they see.
- You see 8 tiles around each of your pieces, and farther around some of them.
- The Between outside your sight is dark, but islets and Wells always show.
- Some faction pieces change who sees what:
  - Nebular clouds and the Lost Wing's hidden pieces are unseen from more than 6 tiles away.
  - Ultraviolet and Streetlamps see through both.
  - The Cartographers' charting is a mark placed on seen pieces.

### 8. Pace: planning turns, then fighting

The default is **simultaneous turns**. Both players see the whole state, with the clock stopped.

**Planning:**
- Each player places pieces, sets facings and salvages.
- Each player sees their own plan as ghosts. They don't see the rival's plan.
- Against a bot, planning has no time limit. In PvP, the round starts when both players press ready; the players can agree a planning limit if they want one.

**Fighting:**
- All the plans appear at once, and the world runs for five seconds, as a short clip of real time.
- Streams flow, guns fire, bridges crack and crumble, and pieces fall.
- **Towers fire at their own rates.** Your actions don't trigger shots. In one round:
  - a needle that fires every 0.5 seconds fires about 10 times;
  - a Line gun that fires every 3 seconds fires once or twice.
- Reload time carries over from round to round, so slow guns and fast guns stay different.
- Every round can be replayed, or watched at half speed, before you plan the next one. You can see which shot broke which bridge.
- Five seconds is a first guess, for the simulation to test against 3 and 8 seconds.
- Every number in this document is in game seconds, and game time passes only while fighting. So "four fight rounds" is 20 game seconds.

**Clashes:** if both players planned something on the same tile, both pieces cancel, and both get their Light back. Reading where the rival will reach next is part of the game.

**Why turns are the default:**
- The only verbs are placing, facing and salvaging. Each is a decision that wants thought, not hand speed.
- Five seconds of fighting is short enough to see exactly which placement caused what.
- Real-time play uses the same rules with the clock always running (question 2).

**Match length:** about 120 to 200 rounds. The target is 20 to 30 minutes, 1 v 1. Up to four players also work, in 2 v 2 or free-for-all.

**Pressure comes from:**
- the rival;
- Wells running dry;
- new Wells rising in the middle, where both players have to reach.

Nothing in the game runs on the music, and nothing ends because a track ends.

### Decisions that decide the game

**Which way heavy guns face.** A Line gun is the strongest piece each faction has, and it's blind to everything outside its one line. Point it wrong, and a cheap gun brought in on a spur, where nothing else covers, kills it.

**Speed against strength.**
- A cracked bridge laid now reaches a Well sooner.
- But one explosion nearby, or one croak from the Marsh, breaks it, and everything beyond the break crumbles.

**Packing against spreading.**
- Packed towers cover each other.
- But chain explosions and Tesla arcs punish packing.
- Auras punish anything that comes near.

**Where to cut.** One break in the right place makes the whole limb beyond it crumble.
- You make the break by placing a gun whose nearest target stands next to the enemy's neck, or by sending a bridge-breaker down that lane.
- Players will learn to read an enemy's span for its single points of failure, and to give their own spans loops.

**What to commit to in a turn.** Light spent on a piece is gone if the rival's plan cancels it on the same tile, or kills it before its stream arrives.

**Plans that lose:**
- A wall of hardened bridges and big guns that all face the same way, flanked by a cheap gun on a spur.
- A long single-line viaduct to a far Well, cut at its neck.
- Turtling on the home island while the rival holds every middle Well. No faction has income that doesn't need the open Between.

**Where you see each result:**
- Pulses stop at the cut.
- Cracks spread tile by tile along the dying limb.
- Towers fall into the void with a long whistle.
- A dead gun's blind cone is drawn on the ground when you hover it.

## The seven factions

Each faction has a world, the same shared rules, and one **signature rule** that bends a shared rule. Every roster has:
- a Source;
- a cheap all-round gun (5 of the 7 are near-copies with different numbers, which is on purpose: everyone needs one);
- a heavy one-direction gun;
- something to block or trap;
- the pieces that make the signature work.

The rosters run 6 to 7 pieces. The worlds come from the album titles and track titles, Henry's descriptions on henryscifimusic.com and Bandcamp, and the catalog's thematic reads. **Background Music Radiation** and **Lost Wing** have the least to go on (see the questions at the end).

Costs are in Light. HP is hit points. Range is in tiles. Damage is per hit, and the interval between hits follows a slash.

---

### 1. The Forms — *Abstract Objects*

**World.** Platonic solids in a drumless cathedral of light.
- White and pale violet geometry.
- Stained-glass panes.
- Thin threads of light between pieces.
- The home island is a slow-turning crystal.

**Signature: Alignment.**
- Two Forms in the same row, column or diagonal, within 8 tiles of each other with nothing tall between them, are **aligned**. A thread of light joins them.
- Each Form gets +25% damage for each Form aligned with it, up to +75%.
- So the Forms want to build a lattice, and every thread can be read off the screen.

**Roster.**

| Piece | Tier | Shape | HP | Range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Alpha | Source | — | 700 | — | — | 400 | A single point of light; its field is a perfect circle. |
| Epsilon | 1 | Ring, low | 250 | 7 | 6 / 0.5 s | 150 | A tiny needle. Cheap enough to sow along rows to make alignments. |
| Beta | 1 | mirror, tall | 900 | — | — | 350 | A diagonal mirror, set as / or \ when placed. Any Line or Cone shot that reaches it, yours or the enemy's, turns 90° and flies on. A gun aims along that bent path, so a Line gun never targets a Beta. Ring guns and Lobs can hit it. |
| Delta | 2 | Field | 800 per post | 12 span | — | 600 | Two posts and a stained-glass pane. The pane stops enemy shots and lets yours through. One post can hold two panes, so Deltas can enclose a polygon. |
| Gamma | 2 | Line, tall | 900 | 26 | alternating: wave 15 / particle 60, 2.5 s | 1000 | Wave shots pass through tall pieces; particle shots stop at the first one. Walls only half work against it. |
| Zeta | 3 | Line, tall | 700 | 30 | 40 × (aligned Forms + 1) / 6 s | 1600 | A convergence beam that pierces the first 4 pieces along its line. Fragile. |

**Details.**
- Beta mirrors bend your own Gamma and Zeta beams around corners and walls. You can line up a shot down a row the enemy thinks is safe.
- A mirror cuts both ways:
  - set well, it bends an enemy Line gun's path out into empty void, and that gun has nothing to fire at;
  - set badly, it bends the beam onto your own pieces.
- These are spatial puzzles you discover as you play, close to *The Witness*.
- A Delta polygon that is fully closed glows. Inside it, your Epsilons repair twice as fast.

**Strong at:** long, piercing lines that bend; walls that let only their own fire through.
**Weak to:**
- Lobs, which ignore mirrors and panes.
- Chain damage: Tesla arcs and Auras hit the dense rows they need.
- Their HP is low.

---

### 2. Tomorrow Electric — *The Marvelous Electrical World of Tomorrow*

**World.** An optimistic retro-futurist city.
- Brass pylons.
- Amber streetlamps.
- Glass domes.
- Rails humming along the viaducts.
- The home island is a small-town street corner with a World's Fair pavilion behind it.

**Signature: the Grid.**
- Their pieces need power **all the time**, not only when placed. A powered piece must stand inside a Junction's field.
- A piece outside every Junction field goes **dark**: its lamps go out and it stops.
- In exchange, their guns give the most damage for their cost, and their viaducts are rails that carry pulses and streams at twice the speed.

**Roster.**

| Piece | Tier | Shape | HP | Range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Transformer Junction | Source | — | 1000 | field 10 | — | 500 | Powers everything in its field. If a Junction dies, every piece powered only by it goes dark at once, and the lights go out across the district. |
| Streetlamp | 1 | Ring, low | 350 | 7 | 10 / 0.8 s | 150 | A cheap zapper that also lights fog out to 12 tiles. |
| Shuttle Pylon | 1 | pair, tall | 500 each | up to 10 apart | — | 500 a pair | A cable line across open void. It counts as span for pulses and streams, though nothing can be built off it. Stringing the cable takes four fight rounds, with both pylons standing in the open. A little shuttle car rides it once it's strung. Destroy either pylon and the line is cut. |
| Tesla Coil | 2 | Ring, tall | 700 | 9 | 25, then jumps to up to 3 more enemy pieces within 2 tiles / 2 s | 700 | Punishes packed clusters. |
| Inventor Museum | 2 | utility, tall | 1200 | 10 | — | 800 | The first time each kind of enemy tier-1 or tier-2 tower is destroyed in its range, the design goes on display, and you can build a brass copy of that tower. |
| Starbridge | 3 | Line, tall | 1100 | 34 | 70 / 3 s | 1400 | An orbital tether that lights a beam down one line. The most damage per second of any Line gun. Only the Cartographers' Array reaches farther. |
| Transoceanic Depot | 3 | utility, tall | 1500 | — | — | 1500 | Runs the Express (below). |

**The Express.**
- The Depot sends a train looping along your rails between the Depot and your farthest Relay.
- Pulses that ride it travel at 3× speed.
- As it passes an enemy piece within 3 tiles, it fires a short Ring burst (20 damage).
- If a tile under it breaks, the train derails and explodes there, damaging everything in 2 tiles.
- It's the one moving piece in the faction, and it never leaves the rails.

**Details.**
- Shuttle lines let them leap gaps that would take three bridge pieces, without waiting for the rack. But a pylon is a tall target, a single point of failure in the open, and the cable is helpless while it's being strung.
- A brass copy of a Marsh Spitter Toad or a Chronicle catapult gives this line-heavy faction its only Lob.
- A Museum display has to be earned by fighting near it.

**Strong at:** the best damage per Light; fast logistics; the longest Line.
**Weak to:**
- Losing a Junction, which blacks out a whole district.
- Daot's Bewitch and Lost Wing's clocks, which slow or turn their guns.

---

### 3. The Marsh — *The Enchanted Forest of Naibihpma*

**World.** Daot's enchanted amphibian forest.
- Fern bridges and lily-pad viaducts.
- Toadstools glowing in the underbrush.
- Ancient ley stones.
- The home island is a still pond under the stars.
- Gorf's croak is their siege weapon. Twen, the newt, gathers dew.

**Signature: Growth.**
- Marsh pieces are planted, not built. A new piece comes alive at 40% strength and grows to full strength over 60 seconds, its sprite growing in three steps.
- Their bridge pieces harden in 10 seconds instead of 20.
- A broken Marsh bridge doesn't crumble. It goes **dormant**: it stays put for 45 seconds, waiting to be reconnected, before it withers.

So an old Marsh grove is fearsome, and a fresh one is easy to kill. Losses cost them more than they cost anyone else.

**Roster.**

| Piece | Tier | Shape | HP (full) | Range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Ley Stone | Source | — | 2500 | — | — | 450 | Ancient and very tough. Two Ley Stones within 12 tiles draw a ley line between them, and anything planted on that line grows twice as fast. |
| Twen's Dew Cup | 1 | utility, low | 300 | — | — | 250 | Gathers 30 Light every 10 seconds from the mist, with no Well, and sends pulses like a Tap. Mist gathers only out in the open Between, so a Cup has to stand on a bridge tile at least 15 tiles from your Core. Cups within 4 tiles of each other share the same mist, and each gathers half. |
| Spitter Toad | 1 | Lob, low | 450 | 4–16 | 15 + venom / 3 s | 400 | Venom deals 4 a second for 8 seconds, and stops the target from repairing while it lasts. |
| Bark Bastion | 1 | wall, tall | 1600 | — | — | 300 | When it's destroyed, its root regrows it in 30 seconds, as long as the tile holding it up still stands. |
| Star Pond | 2 | Aura, low | 700 | 6 | — | 700 | Heals your pieces in range by 1% of their HP a second. Enemy Lobs that land in it are swallowed. |
| Daot's Loom | 2 | utility, tall | 800 | 10 | — | 900 | Every 30 seconds it Bewitches the nearest enemy tower for 10 seconds. For that time the tower treats its own side as the enemy and fires at the nearest of its own pieces. |
| Gorf's Croak | 3 | Aura pulse | 1200 | 12 | — | 1300 | Every 20 seconds a deep croak rolls out in a ring. It cracks every hardened enemy bridge tile in range, and breaks every cracked one. It doesn't hurt towers. |

**Details.**
- Dew Cups give the Marsh a reason to grow long, thin viaducts out into the void. Those are exactly the limbs a rival wants to cut.
- Gorf's Croak is the Marsh's way into a fort. It doesn't destroy towers. It destroys what holds them up.
- To set it up, the Marsh plants a Croak, waits for the ring, then lets the falling do the work.
- A Bewitched Tesla Coil arcs through its own packed lines.
- A Bewitched Radiant Aura burns its own neighbours.
- A Bark Bastion destroyed by a Radiant Microwave Maser doesn't regrow.

**Strong at:** attrition, venom, regrowth, and breaking bridges.
**Weak to:**
- An early rush, while everything is still growing.
- Ultraviolet, which stops growth, and the Maser, which stops Bastions regrowing.

---

### 4. The Cartographers — *Stellar Cartography*

**World.** A survey expedition charting distant stars.
- Dish arrays.
- Grid overlays.
- Tumbling rogue bodies from beyond any star.
- The home island is a piece of the survey ship. A fragment of Vesta's grey regolith serves as their wall.

**Signature: Charting.**
- Cartographer guns out-range most others, but they fire only at **charted** pieces.
- A piece is charted while one of your Survey Dishes sees it, and for 20 seconds after.
- Charted enemies show a faint grid over their sprite, for both players, so each knows what's marked.
- Uncharted enemy pieces can only be hit by the Probe Needle.

**Roster.**

| Piece | Tier | Shape | HP | Range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Beacon | Source | — | 800 | — | — | 400 | Also sees 12 tiles. |
| Survey Dish | 1 | utility, tall | 500 | sees 24 | — | 350 | Charts what it sees. Charted pieces take +25% damage from Cartographer guns. |
| Probe Needle | 1 | Ring, low | 300 | 7 | 9 / 0.7 s | 150 | Doesn't need charting. Their only close defence. |
| Moonlet | 1 | orbiting rock | 900 | orbit radius 2 | — | 400 | Circles one of your tall pieces once every 8 seconds, in the direction you choose. It blocks Line and Cone shots while it's in the way. A shield you can watch move. |
| Vesta Block | 2 | wall, tall | 2800 | pull 3 | — | 600 | Dense regolith. Enemy Lobs landing within 3 tiles are pulled onto it. |
| 'Oumuamua Launcher | 2 | Drift | 900 | 30 | 300 to each piece it strikes | 1000 | Every 45 seconds it launches a tumbling rogue body down one cardinal line, at 1 tile a second. The body has 600 HP, and enemy towers can shoot it. Each bridge tile or piece it strikes takes 300 damage and costs the body 200 HP, so it stops after three strikes or 30 tiles. |
| Long Baseline Array | 3 | Line, tall | 900 | 40 | 90 / 4 s | 1600 | The longest reach in the game, at charted targets only. |

**Details.**
- A rogue body is slow and easy to see, and enemy towers lock onto it whenever it's the nearest target.
- So a launch does one of two things. Either it breaks three tiles of a lane, perhaps the neck of a limb, or it pulls the enemy's fire off your Array for a few seconds while they shoot it down.
- Kill a Survey Dish and the guns behind it go quiet 20 seconds later. Players will learn to place their guns so a Dish is the nearest thing they can reach.
- A Moonlet around an Array gives it a moving shield. Where its orbit puts the rock decides which enemy guns it blocks, and when.

**Strong at:** range, sight, and lanes the enemy can see coming but can't stop.
**Weak to:**
- Close fighting.
- Losing Dishes.
- Nebular clouds and Lost Wing's fog, which stop charting.

---

### 5. The Chronicle — *Virtual History*

**World.** The Cartographer's playful run through Earth's history, both as it was lived and as a simulation.
- Hearth fires and bone tools become stone forts.
- Stone forts become Silk Road observatories, then launch gantries.
- Each Age repaints everything they own.
- Partly after *Age of Mythology*, which Henry names as an inspiration for the album.

**Signature: Ages.**
- The Chronicle's tiers come from **Ages**, not from overlapping fields. Their Sources still decide where they can build.
- They advance Ages at the Core: Prehistory, Stone Age, Golden Age, Space Age, Posthistory. Each advance costs 800, 1400, 2000 and 2600 Light, and takes 30 seconds, shown as a sunrise over the home island.
- **Every** Chronicle piece already built transforms at once into its next form, with new stats.
- Their early game is the weakest in the game, and their late game the broadest.
- Ages free them from overlapping fields, but their Hearth fields are small, 6 tiles in Prehistory. So they still plant Hearths along every viaduct.
- The Great Work is the one exception: it always needs two Hearth fields overlapping.

**A Myth.** This is their one way back from losses.
- When a Chronicle piece is destroyed, it leaves a Myth stone on its tile.
- You can replant on a Myth stone at half cost.

**Roster.** Each line shows one piece through the Ages.

| Piece | Shape | Prehistory → Stone → Golden → Space → Posthistory | Notes |
|---|---|---|---|
| Hearth | Source | fire pit → forge → observatory → launch pad → archive | Its field grows from 6 to 11 across the Ages. |
| Sling Pit | Lob | sling (range 4–10, 10 dmg) → catapult (4–14, 25) → bombard (4–18, 40) → rocket battery (4–22, 55) → rendered strike (4–24, 65, lands at once) | The backbone of the faction. Cost 300. |
| Watch Fire | Ring | spear post → archer tower → musket bastion → flak array → light lattice | Cost 200. Range 6 → 9. |
| Palisade | wall | stakes (600) → stone wall (1500) → castle wall (2200) → blast shield (2800) → firewall (3000) | Cost 250. |
| Standard | Field | none until Stone Age → banner line → silk screen → force fence → render boundary | Stops enemy shots between posts. Cost 500. |
| Great Work | Line, from Golden Age | lighthouse beam (range 26, 50 dmg) → orbital laser (32, 70) → recursion (36, 85, also hits the next piece in line) | Cost 1300. |

**Posthistory (the fifth Age).**
- The Hearth becomes an Archive.
- New Chronicle pieces are **rendered** in place: they appear at once, with no build stream. History no longer has to travel.
- The rival can't starve a Posthistory front by cutting its supply road. They have to cut the land itself out from under it.

**Details.**
- An advance is a gamble on time. 30 seconds of sunrise with nothing new to build, then everything changes at once.
- The rival can see the sunrise, and knows to strike now.
- Myth stones gather where the fighting was hardest, so the old battle lines are the cheapest ground to retake.
- A Museum copy of a Chronicle piece is frozen in the Age it was copied in.

**Strong at:** an unmatched late game, and coming back from losses.
**Weak to:**
- Rushes before the Stone Age.
- Being forced to rebuild instead of advance.

---

### 6. The Radiants — *Background Music Radiation*

**World.** "Background music radiating from the cosmos", which Henry calls fantasy and sci-fi music "that glows".
- Glowing bodies of pure radiation.
- One colour per kind: ultraviolet, gravitational, antimatter, solar, nebular and microwave, one for each track.
- The home island is a small sun, banked down.

**Signature: Glow.**
- Almost every Radiant weapon is an **Aura** that hurts every enemy piece in its radius at once, all the time, with no aiming and no line of fire.
- Walls and mirrors don't stop an aura, and closest-target lock means nothing to one.
- Auras of different kinds add together on a target. Two of the same kind don't.
- The price is reach: their auras are short, so the Radiants have to bring their viaducts right up to the enemy.
- The one exception is the Microwave maser, a narrow beam.

**Roster.**

| Piece | Tier | Shape | HP | Radius / range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Solar | Source | Aura pulse | 900 | 6 | 40 flare every 30 s | 450 | Its field is also a slow flare. |
| Ultraviolet | 1 | Aura | 500 | 5 | 5 / s | 250 | Sees everything in range, including Lost Wing's hidden pieces and pieces inside Nebular clouds. Stops Marsh pieces in range from growing. |
| Gravitational | 2 | Aura | 900 | 7 | — | 700 | Bends enemy Lobs and drifting bodies in range onto itself. Enemy bridge tiles in range lose 2 HP a second to tidal stress. |
| Nebular | 2 | Aura | 700 | 6 | — | 650 | Your pieces inside the cloud are unseen from more than 6 tiles away. |
| Microwave Maser | 2 | Line, tall | 800 | 22 | 2 / s, rising by 2 / s for every 5 s on the same target, up to 16 / s | 1000 | Their heavy gun. Weak against a fresh target, deadly once it's cooking one. A Bark Bastion destroyed by it doesn't regrow. |
| Antimatter | 3 | one-shot | 600 | 10 | annihilates | 1500 | Glows brighter as it charges, over 40 seconds, so the enemy sees it coming. Then it destroys the nearest enemy tower in range outright, and destroys itself. On a Core it deals 1500. |

**Details.**
- A Gravitational piece in front of the Radiants' own line catches Toads' venom, Chronicle rockets and 'Oumuamua bodies.
- A Nebular cloud lets Radiants creep close to Cartographer and Electric long guns, which can't see them from afar.
- The Maser's cooking rewards keeping one target in its line. A wall that keeps getting replaced resets it every time, so stacking cheap walls is the answer to it.
- Antimatter is their answer to a fortified heavy gun. Its glow warns the defender to cut the land out from under it before it goes off.

**Strong at:** ruling the ground they stand on; knocking out regrowth, lobs and long guns.
**Weak to:**
- Range: anyone who stops them crossing the gap.
- Cut bridges, since they have to stand close.

---

### 7. The Lost Wing — *Lost Wing*

**World. This is a guess. Please replace it with your own description.**
- The only sources are the six track titles: "Level 1", "Level 2", "Becoming Lost", "The Hours" (twice), and "Next Game, Until".
- I read these as a forgotten wing of a building where you get lost in games for hours.
- In that reading: dim carpeted corridors, glowing cabinets, wall clocks, doors that weren't there before. The home island is a closed-off arcade.

**Signature: Getting lost.**
- Lost Wing pieces are **hidden**: unseen by the enemy from more than 6 tiles away, unless they fired in the last 5 seconds.
- Hidden guns can't be hit from afar between shots, and the pieces that never fire (Doors, clocks, Next Game) can't be seen from afar at all.
- Their bridge pieces are corridors, and they can **turn a placed corridor piece** 90° in place, once every 30 seconds.
- A turned piece is cracked afterward.
- That lets them reconnect a cut limb, close a gap in front of an enemy push, or swing a spur into a new position.

**Roster.**

| Piece | Tier | Shape | HP | Range | Damage | Cost | What it does |
|---|---|---|---|---|---|---|---|
| Door | Source | — | 800 | — | — | 400 | A door standing on its own. Its field reaches 10 tiles. |
| Level Cabinet | 1 | Ring, low | 350 | 7 → 9 → 11 | 8 → 14 → 22 / 0.8 s | 200 | Starts at Level 1. Every 400 damage it deals raises it one Level, up to Level 3. Each Level adds one more coloured stripe and shows a short "level up" icon. |
| Wrong Turn | 1 | decoy wall, tall | 1200 | — | — | 250 | A cheap wall that is never hidden. The enemy player sees it as a Long Hall, with a fake facing. It fools the player, not the towers: they bring answers to a threat that isn't there, and the real Long Hall stays unseen. |
| The Hours | 2 | Aura | 800 | 8 | — | 700 | A wall clock. Enemy towers in range fire at half speed, and enemy build streams and pulses inside it move at half speed. |
| Becoming Lost | 2 | Aura | 600 | 10 | — | 600 | A fog. Enemy pieces inside it see nothing beyond 2 tiles, and a Survey Dish can't chart anything inside it. Marks already placed fade on their usual 20-second timer. |
| Long Hall | 2 | Line, tall | 900 | 24 | 45 / 3 s | 1000 | Also levels up, like a Cabinet. It ends at Level 3 with a range of 30. |
| Next Game | 3 | utility, tall | 1000 | 8 | — | 1300 | Holds 3 credits, and refills one credit for 300 Light. When one of your pieces in range is destroyed, it spends a credit and brings the piece back 5 seconds later, at full HP and at the Level it had. |

**Details.**
- Their towers grow stronger by fighting, so a Lost Wing protects its veterans. Next Game brings them back at the Level they'd earned.
- That's their one way back from losses, and it differs from the Chronicle's: it keeps a piece's experience, not its cost.
- Turning a corridor piece in place is the only way in the game to reshape a placed bridge.
- Against Gorf's Croak it's a risk, because every turn leaves a piece cracked.
- Hidden pieces and Wrong Turns make their fort hard to read. The rival only learns its true shape by pushing into it, or by bringing Ultraviolet or Streetlamps.

**Strong at:** misdirection; veterans; reshaping their span.
**Weak to:**
- Ultraviolet and Streetlamps, which reveal them.
- Brute range: they have the weakest siege in the game.

---

## Who troubles whom

Each faction has at least two others it fears and two it preys on. This is a starting hypothesis for bots to test.

| Faction | Troubled by | Troubles |
|---|---|---|
| Forms | Marsh (lobs over mirrors), Electric (Tesla through dense rows) | Cartographers (mirrors bend Array lines), Chronicle (beams pierce walls) |
| Electric | Lost Wing (clocks), Marsh (Bewitch), anyone who hunts Junctions | Forms, Radiants (out-range them) |
| Marsh | Radiants (Ultraviolet stops growth), Cartographers (range beats slow growth) | Electric, Lost Wing (Croak breaks turned corridors) |
| Cartographers | Radiants (Nebular), Lost Wing (fog), Forms (mirrors) | Marsh (range beats slow growth), Chronicle in early Ages |
| Chronicle | Cartographers and Electric before the Golden Age | Forms, Radiants (lobs and walls past the Golden Age) |
| Radiants | Electric and Forms (range) | Marsh, Lost Wing, Cartographers |
| Lost Wing | Radiants (Ultraviolet), Marsh (Croak) | Electric, Cartographers |

## Interactions between factions

A few more of the moments these rules should produce. Each follows from the rules above, and the first simulation should test each one.

**Mirrors and lines:**
- A Forms Beta mirror, standing in an Electric Starbridge's line, bends the beam's path out into empty void. The Starbridge then has nothing it can reach, and goes quiet. The Electric player answers with a Streetlamp or a brass-copy Lob, either of which can hit the mirror.
- A Beta set the wrong way bends that same beam onto the Forms' own row.

**Cuts and falls:**
- A Marsh Croak cracks the rails under the Express, and the next croak breaks them. If the train is crossing that tile, it derails and blows up the Electric guns standing nearby.
- A Cartographer rogue body crosses a Radiant Gravitational field and is pulled onto it. The cheapest way to stop a launch is to stand a gravity well in its lane.
- An Electric Tesla Coil kills a Marsh Spitter Toad standing at the neck of a long Dew Cup viaduct. The Toad's explosion breaks the cracked tiles around it, and the whole limb of Cups goes dormant. The Marsh has 45 seconds to reconnect it.

**Turned towers:**
- A Bewitched Tesla Coil treats its own side as the enemy for 10 seconds, so it arcs through its own packed Electric district.
- An Electric Museum shows a captured Spitter Toad, and the brass copy lobs venom back at the Marsh.

**Sight and fog:**
- An Electric player who reads a Lost Wing Wrong Turn as a Long Hall builds a mirror-less flank to dodge it. The real Long Hall, unseen until it fires, is facing that flank.
- Ultraviolet shows a Wrong Turn for what it is, before the player commits to an answer.
- Lost Wing's Becoming Lost fog stops new charting inside it. The Cartographers' Arrays fall silent 20 seconds later, when the old marks fade.

**Slowed things:**
- A Lost Wing clock slows the Chronicle's build streams in its range.
- Once the Chronicle reaches Posthistory, its new pieces are rendered in place, and the clock no longer slows them. A Lost Wing player watching that sunrise knows the clocks are about to stop mattering.

## Feedback without text (for the build)

You asked for less writing on screen and more icons and clear feedback. These rules shape every faction, so they go here.

**Pieces:**
- A piece shows its state with icons over its sprite, never with words:
  - health as pips
  - dark (unpowered)
  - venom
  - bewitched
  - charted
  - level stripes
  - growing (a sprout)
  - hidden (a dotted outline, shown only to the owner)
- Hovering a tower draws its reach on the ground: its ring, cone or line, and the blind area outside it.
- Placing a tower shows, before you click, a faint line from the ghost to every enemy piece it would hit first.

**Flow and damage:**
- Light moves as pulses you can follow along the viaducts. When a path is cut, pulses gather at the cut.
- Cracks spread visibly across a dying limb, and each falling piece drops away with a short fall-whistle.

**Edges of the screen and the rack:**
- Every alarm is an icon pinned to the edge of the screen, pointing at what caused it: a sunrise, an Antimatter charge, a limb crumbling, a Well rising.
- The rack shows each piece's crack state as a filling bar.

**Rendering:** 640x360 logical pixels, up from the repository's 400x300.
- That's 80 by 45 tiles of 8 pixels, enough to see a front line and its supports at once.
- 640x360 scales to exact integer multiples of common screens: 3× is 1920x1080 and 4× is 2560x1440.
- Everything else in `AGENTS.md` stays: indexed palette, integer pixels, 15 FPS ticks, the hardware pointer and scanlines.

## Henry's answers (2026-11-29)

1. **Lost Wing and Background Music Radiation:** the guessed worlds stand.
2. **Pace:** simultaneous turns, as described in rule 8. Real-time play isn't planned.
3. **Win:** destroy the Core.
4. **Roster size:** 6 to 7 pieces a faction is good for a start.
