# Naibihpma Hold, document 08: counters and causes

Draft 3, 2026-11-29. Written from Henry's notes after playing the new prices. Every claim about how the game works now was checked against the code in `hold/src`, or measured with the scripted Elders. A fresh reviewer checked draft 1 against the code, corrected several of its claims, and found what really decides fights.

**Built so far:**
- **On Henry's go-ahead ("go ahead with just the omissions"):** the parts of section 1 that restore RockCollector, and condition protection from section 2. That's natural weapons, only the Hold learning, skill bonuses by kind, practice for the weapon used, and protection from items and conditions. `hold/README.md` ("RockCollector's combat, restored") has what they did.
- **Then, on "they should have a mix and need countering" and "together":**
  - each foe strikes one of the three ways and is strong in one defence
  - CAN'T HURT IT
  - Gorf's forces from section 4: heron flights, turtle columns, and wisp processions that haunt
  - declarations that name the force and what beats it

  `hold/README.md` ("Foes that need countering, and Gorf's forces") has the table and what the decisions test found.

Sections 3 (answers that use things up), 5 (habits) and 6 (the marks) are not built, and still wait for his review.

**Draft 3 follows Henry's direction:** "just add my RockCollector system, not a different one that is similar to it". Draft 2 invented natures and kinds of blow, a table like Warcraft III's. That's gone. Counters now come from RockCollector's own combat, as `GAME_RULES.md` describes it and Testario uses it: three kinds of strike against three defences, skill bonuses by kind of creature, and conditions. Where the Hold strayed from RockCollector, it goes back.

**What Henry said.**
- Fern beds give "too much dew for too little effort, such that I quickly got to a position where I had more dew than I could spend. Possibly it's just a matter of the game still not being challenging enough."
- "I'm also still not noticing why my creatures succeed, it still feels like build city -> win."
- "Possibly we need enemies that require specific counters."

**The aim.** Each of Gorf's forces is beaten by something particular. The Hold has to have it, and keep it fed, when the force comes. The player sees which answer a force needs before the fight, sees it working during the fight, and is told afterwards what decided it. Answers use things up, so spare dew turns into fighting power instead of a pile.

## Where the game stands

All figures are from the steady Elder's games of the first scenario at the current prices.

### RockCollector's combat, and where the Hold strayed

RockCollector has three kinds of strike (`GAME_RULES.md`, section 13). Each is a d20 plus the attacker's skill against 10 plus one of the target's defences:

| Strike | Rolls against | Fails as |
|---|---|---|
| Melee weapon (axe, sword, spear, shovel) | Defence | blocked |
| Ranged weapon (slingshot, catapult) | Dodge | dodged |
| Without a weapon (Fireball, Energy Beam, Bite) | Resistance | resisted |

What makes one creature hard for another is its defences: its attributes, the skill bonuses its kind gets, its armour, its practice, and its conditions. Testario's Ghoul, for example, gets +10 to Defence, Resistance and Dodge.

The Hold ported this, but strayed in four places:
1. **Enemies don't fight with weapons.** Testario's skeletons and ghouls swing axes, so their blows roll against Defence. The Hold gave herons, turtles, crows and snakes beaks, jaws, pecks and bites as weaponless abilities, so every enemy blow rolls against Resistance.
2. **Enemies learn.** In RockCollector only the player's side gains experience (section 14), and skills grow as experience is gained. In the Hold, enemies gain practice whenever they block, up to level 6, though the code's comment says they shouldn't.
3. **A turtle's toughness is one "shell" number** added to all three defences, instead of RockCollector's skill bonuses by kind.
4. **Lairs give experience differently.** RockCollector gives experience for every blow on a building, at its demolition difficulty. Document 07 changed that to 1 experience a blow, plus a lump when the lair falls, because random play was winning.

### What that does to fights

**Armour does nothing.** The Shell Forge's chanfron, peytral and croupière give Defence and Dodge, which no enemy blow tests. In RockCollector, these are what the Clargelings wear against axes.

**Some heroes become almost unhittable.** Resistance comes from Wisdom, and axolotls are wise:
- Herons hit axolotls 6% of the time, and toads 50%.
- Turtles' jaws hit axolotls 9 to 12% of the time, and toads 74%.
- The Chorus Toad took 10,206 heron beaks in ten games and was hit by 6% of them.

**Blocking feeds them.** RockCollector gives experience for a block, at the attack roll that was blocked. So an axolotl that blocks almost every beak climbs fast. In the three games where a hero passed level 20, blocks gave it 28,000 to 46,000 experience; lairs gave under 2,000. The top hero's level by seed was 15, 12, 41, 13, 14, 11, 49, 35, 9 and 13.

**Enemies harden.** Turtles that live long end with Resistance practice up to 11, which is why lightning on turtles falls from 31% to 13%.

**What a hero strikes with barely matters:**

| Attacker and weapon | Against | Hits, at levels 1 to 3 | At 4 to 6 | At 7 and up |
|---|---|---|---|---|
| Toad, slingshot | heron | 53% | 48% | 51% |
| Axolotl, pond light | heron | 56% | 63% | 65% |
| Toad, slingshot | snapping turtle | 24% | 30% | 50% |
| Axolotl, lightning | snapping turtle | 31% | 15% | 13% |
| Bullfrog, venomwood shovel | snapping turtle | | | 55% |

Herons' Dodge is barely higher than their Defence, so a toad's sling does about as well as its spear. Toads shoot from range almost all the time. Weapon practice goes to the first weapon in the hero's gear, whatever weapon it used, so a toad's spear never learns.

**So "build city, then win" is this:** an axolotl, or the Chorus Toad, resists its way to near-invulnerability and walls the fights. Nothing on screen says so. A shot is drawn the same whether it hits or misses, and no panel shows a creature's defences.

### What threatens the Hold

- **Every assault is herons,** from the nearest nest (`launch_assault`).
- **Turtles never leave the Hollow,** and Gorf pulls every turtle back to himself whenever he senses danger, every 1,200 ticks.
- **Wisps hardly matter.** They drain 1 dew every 300 ticks from ripe ferns and buildings near Gorf's Stones: 1 to 154 dew in a whole game. Heroes leave them out when deciding whether to defend.
- **The map is the same on every seed.** Gorf's Stones rise as the Hold reaches 10, 13 and 16 buildings, 20 to 30 squares from the newest one.
- **No spell does damage.**

### Dew

Two fern beds bring in about as much as the Hall's four ferns: 23 to 38 dew a minute, for 60 dew. A slow Elder, acting once a minute, has a median of 753 free dew at 30 minutes. Beds alone aren't the problem. Weakening them without changing anything else leaves the steady Elder winning 0 to 2 games in 10, because nothing else is worth buying and nothing it buys gets used up.

## 1. RockCollector's combat, put back

- **Enemies strike with natural weapons,** as Testario's skeletons swing axes. A heron's beak, a turtle's jaws, a crow's peck and a snake's bite become weapons in each creature's outfit, with the same dice as now. Their blows are melee strikes, so they roll against Defence, and armour protects. Gorf's croak and spells stay weaponless, against Resistance.
- **Only the Hold learns.** Enemies gain no experience and no practice, as in RockCollector. A foe's level and skills are what it hatched with.
- **Each kind's toughness is a skill bonus,** as the Ghoul's is. The single "shell" number goes. A turtle gets RockCollector's +10 to Defence, Dodge and Resistance, the Ghoul's numbers, before tuning.
- **Blocking still teaches,** as RockCollector has it. With enemy blows against Defence, the heroes who block are the ones in good armour with high Constitution, the toads and bullfrogs. That's what armour is for. The wise axolotls no longer block everything, because beaks don't test their Wisdom.
- **Practice goes to the weapon actually used,** so a toad that spears herons grows into a spearman.
- **Lair experience goes back to RockCollector's rule,** experience for every blow at the lair's demolition difficulty, if the decisions test allows it. Open choice 4.

After this, a hero's strength is its kind, its gear, its practice and its level, and the panel shows all four.

## 2. What beats each foe

With RockCollector's three strikes, a foe is beaten through its weakest defence. Each kind's skill bonuses set which defence that is. Draft numbers, to be tuned:

| Foe | Defence (spears, shovels, smashes) | Dodge (slings) | Resistance (light) | So it's beaten by |
|---|---|---|---|---|
| Heron | low | +6: quick | middling | spears, shovels, light |
| Crow | low | +6, and its Dexterity | low | light, or spears when it lands |
| Snapping turtle | +10 | +10 | +10, the Ghoul's | conditions first, then many hard blows |
| Wisp | +10: weapons pass through | +10 | low | light |
| Snake | middling | middling | middling | anything, quickly |

**Conditions are how a hard foe gets opened up,** all from RockCollector's Tribling data:
- **Blinded** (the axolotls' pond light, RockCollector's Blinding Blast) costs a point of Defence and a point of Dodge per stack, up to 10 stacks. So pond light opens a turtle's shell and a heron's quickness to the toads.
- **Poisoned** (venomwood and venomiron weapons) costs a point of Constitution per stack, and two points of Constitution are a point of Defence.
- **Altered** (the Olm) and **Bolstered** (the Old Song) raise the Hold's attackers.

**Condition protection,** RockCollector's other half of conditions, comes in:
- A creature's protection against a condition is 10 + its level + its protecting attribute + protection from items and conditions (`GAME_RULES.md`, section 13). The Hold has the first three but not the last.
- The snakes' immunity to newt poison becomes protection against Poisoned.
- The venomiron chanfron and star pearl can protect against Gorf's croak in the same way.

**Heroes know what they can hurt.** Before taking a reward, a hero compares its best strike with the target's matching defence. If it would hit only on a natural 20, it passes and says so. The reward panel counts them, beside WANTS MORE and TOO WEAK: "4 CAN'T HURT IT". That's how the player learns they need light, or poison, or blinding, before the turtles come.

## 3. Answers that use things up

As ammunition feeds turrets in Factorio, the answers to Gorf's forces burn what the Hold makes. A force is then beaten by having the answer and keeping it fed, and spare dew is what keeps it fed.

- **Light burns the Star Pond's dew.** Each lightning or pond-light strike takes 1 dew from the Star Pond's stock. The Pond's stock level and transport routes keep it filled. When it runs dry, the light goes out: "THE STAR POND IS DRY. XOLO'S LIGHT WENT OUT." That's news.
- **Venom is a coating with doses.** A venom weapon holds 6 doses, and each poisoning hit spends one. The Cauldron recoats it for a spotted cap and 5 dew, using RockCollector's "consumed" state for items. The hero's panel shows the doses left.
- **Plates dent.** A plate cracks after 30 blocked blows, and the hero buys another at the Shell Forge.
- **Xolotl's Bolt,** a new Ancient Magic from the Hall, is the fallback for any force. It's RockCollector's Fireball, from the Testanians: a weaponless strike for 1d12 on everything in a 3-square circle, against Resistance. Here it's the lightning of Xolotl, from the Hold's folklore. It costs 60 dew and recharges in half a day, so a Hold with no orb for a Star Pond or Spawning Pool can still meet any force, at a price.

**Where an answer comes from:**

| Answer | Comes from | Costs |
|---|---|---|
| Spears | the Toad Hall's stock level; salamanders (Ember Log) make them from fungiwood and cap ingots (Ironcap Cave) | the buildings; then each toad pays 25 dew from its purse, which rewards fill |
| Armour | Shell Forge: plates | 60 dew and 5 cap ingots, then a plate per 30 blocks |
| Big blows | Spawning Pool: bullfrogs and goliath frogs, after the Star Pond | 450 dew, a Clargent Orb, 10 fungiwood, then 50 dew a hatching |
| Poison | the Cauldron, from spotted caps grown at a Fairy Ring | 60 dew and 5 cap ingots, then a cap and 5 dew a recoating |
| Light and blinding | Star Pond: axolotls | 75 dew and a Sun Orb, then a Sun Orb and 50 dew a hatching, then 1 dew a strike |
| Anything, at once | Xolotl's Bolt | 60 dew a cast |

## 4. Gorf's forces

Assaults keep document 07's rules: they're provoked by what you do, declared a day ahead, and grow each time. What changes is that each assault is one **force**, and Gorf names it when he declares.

| Force | Sent from | Comes | Does | Needs |
|---|---|---|---|---|
| **Heron flight** | a heron nest | by day, fast | hunts folk in the open, then breaks the target | spears and armour, or light |
| **Turtle column** | Gorf's Hollow | slowly, 20 ticks a square | breaks the target | blinding and poison, then big blows; or the Bolt |
| **Wisp procession** | a Gorf's Stone | at night only | haunts the target | light, or the Bolt |

- **Which force comes** follows what provoked Gorf:
  - clearing a nest brings herons from another nest
  - a Gorf's Stone rising, as the Hold grows, brings that stone's procession
  - a hero reaching the Hollow's ground brings turtles
  - a bold assault, after two quiet days, is the force the Hold is least ready for

  So the mix and the order depend on how you play, and not every game meets every force.
- **Haunting.** A procession's wisps settle into the target building. While a building is haunted it stops working: no hatching, no crafting, nothing taken in or out, and folk won't enter. Light drives the wisps out. In Starfall wisps take stars, as now.
- **Heroes defend against wisps** if they have a strike that can hurt them. Heroes without one leave them alone and say so: CAN'T HURT IT.
- **A marching column isn't recalled.** Gorf's pull brings back only the turtles guarding the Hollow.
- **A column is slow.** The 116 squares from the Hollow to the Hall take at least two and a half minutes, more through reeds and mud. That's time to hatch a bullfrog, recoat spears or save for the Bolt.

## 5. Habits

Majesty's counters live in what each kind of hero does by itself, so each answer gets a habit:
- **Axolotls hunt wisps among the ferns at night,** without a reward, while the Pond has dew.
- **Toads with spears go looking for herons by day;** toads with only slings stay near the Hold.
- **Axolotls and toads work together.** Pond light blinds, and blinded herons and turtles lose Defence and Dodge, so the toads' spears and slings land. The player can see the one helping the other.
- **Cracked shells feed the Shell Forge.** A dead turtle drops its shell. Folk carry it to the Forge, which makes a plate from it instead of cap ingots.
- **A shell-cracker's pride.** A bullfrog that has killed turtles takes turtle rewards for less, as a bold toad with a grudge already does.
- **Feats for deeds.** RockCollector has feats, permanent skill bonuses, which the Hold never used. A hero earns one by its deeds, and its panel says so: after twelve herons with a spear, "HERON-HUNTER: +1 SPEARS".

## 6. Showing why

**Before the fight:**
- **A foe's panel** shows its three defences as numbers with icons: Defence, Dodge and Resistance. The weakest is marked.
- **A hero's panel** shows its strikes with their skill numbers, its conditions, its venom doses and its feats.
- **A declared assault** names the force, and the defence it's weakest in: "6 SNAPPING TURTLES WILL COME AT THE HALL TOMORROW AT DAWN. SHELLS: BLIND OR POISON THEM FIRST."

**During the fight,** every strike shows how it ended, in RockCollector's own words, with one mark on the target for half a second:
- a hit: the spark, drawn only when the strike lands
- BLOCK, DODGE or RESIST: the word, in grey, with no hit sound

So the player sees which defence stopped the blow. At most eight marks are on screen at once, as with bubbles. Marks are calm: each rises a pixel a frame and goes, and nothing flashes.

**After the fight,** the result names what decided it:
- "THE IRONCAP CAVE HELD. XOLO BLINDED THEM; THE TOADS SPEARED 5 OF 6."
- "THE HALL FELL. THE TURTLES RESISTED 90% OF STRIKES."
- "THE PROCESSION HAUNTS THE TOAD HALL. NO LIGHT CAME."
- "THE TOAD HALL HELD. THE STAR POND RAN DRY HALFWAY."

The end account gains a line per force: what came, what met it, what worked. A hero's first feat goes to the log, as other firsts do.

## The decisions test

Henry (2026-11-29): "a simple heuristic like 'steady' shouldn't do very well ideally, unless you put a lot of smarts in there. Maybe it's okay for the first couple scenarios, but not future scenarios." So the steady Elder is no longer what the game is tuned to. The test shows two things: that the game can be won by playing well, and that playing well clearly beats a fixed plan.

Elders for the test:
- **A smart Elder,** new. It reads the declared force and prepares its answer before it comes: it hatches axolotls for a procession and stocks slings for a column. It feeds its answers: it sets the Pond's stock level, recoats venom and replaces plates. It casts the Bolt when a force arrives that it has no answer to.
- **The steady Elder,** as now: one fixed build order and the usual rewards. Since it never prepares for the declared force, it's also the counter-blind Elder.
- **Builds everything, feeds nothing:** builds every answer building but never sets a stock level or recoats. It's what a player with spare dew would do today.
- **Idle** and **random**, as now.

**The gates,** on ten seeds of each scenario:
- **The smart Elder** wins most games, in 40 to 60 minutes: the game can be won.
- **The smart Elder clearly beats the steady Elder:** playing well matters. In the first two scenarios the steady Elder may still win often. In later scenarios it should mostly lose.
- **Builds-everything** wins clearly less than the smart Elder.
- **Idle and random** lose.
- **No walls:** no hero blocks, dodges or resists more than three strikes in four over a game. If one does, the numbers are tuned (skill bonuses, armour, enemy levels), not the rules.
- **Dew:** a slow Elder's median free dew at 30 minutes is under 300.
- **Every game ends** by 75 minutes.

**The fresh-player test** asks after each assault: why did it hold, or fall? If the player can't name the answer that worked, or the one that was missing, the signals aren't done.

## Build order

1. **Measure:** the strike log as `probe --matchups`, with where experience comes from and who blocks, dodges or resists how much. It's the baseline.
2. **RockCollector's combat, put back** (section 1), and condition protection. This alone will shift the balance a lot, so retune before going on.
3. **The marks, the defences in the panels,** and CAN'T HURT IT.
4. **Answers that use things up,** and Xolotl's Bolt.
5. **Gorf's forces:** turtle columns, processions and haunting, and Gorf naming the force.
6. **Habits and feats.**
7. **The Elders, and tuning** until the gates pass. Then the fresh-player test.

## Open choices

These are my defaults. Tell me if any should go another way.

1. **How games differ.** By what provokes Gorf, with a bold assault aimed at what you're least ready for (my default). Or a Gorf who always adapts to what you lack. Or lairs placed differently on each seed, which needs a map generator.
2. **Answers that use things up:** light burns Pond dew, venom has doses, plates dent. All three, or only light.
3. **What a procession takes:** haunting (my default), or dew at a much higher rate than wisps drain now.
4. **Lair experience:** back to RockCollector's, every blow at the lair's demolition difficulty, if random play still loses. Or keep document 07's lump.
5. **Orbs still gate the Star Pond and Spawning Pool.** Yes, since the Bolt covers a missing orb.
6. **Fern beds:** left alone until the test measures dew with all this. Or halve their ferns now.
7. **New foes:** none. The five foes get their defences, and turtles and wisps become forces.
