# Creature Fitter: design

Only Henry's decisions go here, in his words where possible, with the date. Claude's questions sit under *Open questions* until Henry answers them; nothing Claude suggests is a decision.

Smaller particulars (like the exact list of elements) get decided implicitly when the game data is built, not by questions here.

## Decided

**2026-12-01**
- A creature builder, or "creature fitter".
- Building a creature looks like fitting out an EVE Online ship.
- Fixed "hulls" with special characteristics, like EVE ships.
- An auto battler plus a campaign mode.
- A hull is a species.
- The species are a mixture from across the seven worlds.
- Besides its slot counts, mind and body, a species defines a **grid footprint** and a single special **passive ability**.
- A creature's health and mana come from what's fitted in its slots. Speed: each species has a base speed, and items boost it (changed 2026-12-01; speed was first slots-only).
- Any slot item can go on any species that has the right slot and the mind and body to fit it.
- What goes in held, worn and internal slots takes partial inspiration from EVE's high, mid and low slots; the rest comes with the data design.
- Henry hopes to design an analog to EVE's small, medium and large ships and modules: fitting a large item on a medium creature is possible but hard, and so on; small creatures are able to evade, but if they do get hit with a big blast they're in trouble.
- There's no explicit size class ("this is a small creature"): a creature just has its size, which is pretty much its footprint, and, if small, lowish mind and body scores. The rest is a data question.
- A creature's world matters in play, but as part of the game data, not as an extra external bonus.
- Probably everything (every species and slot item) is unlocked for PvP.
- It runs on both phones and desktops.
- Look: probably the repo's DOS rules, with the higher resolution.
- Slots are **held**, **worn** and **internal**, corresponding to EVE's high, medium and low slots.
- **Mind** and **body** correspond to EVE's CPU and powergrid (mind to CPU, body to powergrid).
- A fit that goes over its mind or body isn't allowed, as in EVE.
- Battles are team against team, for team synergies like Warhammer or some RTSs.
- A team is 5 to 15 creatures, depending on whether you go wide or tall.
- A team can field the same fit more than once.
- A team is limited by a **points budget**, spent on a combination of your creatures' strength and where you place them on your **thermometer**.
- One action creatures can take during a battle is to increase their team's **heat**. When the thermometer reaches the place where you put a creature, that creature shows up.
- A lower spot on the thermometer (the creature shows up sooner) costs more points than a higher one.
- A creature's cost is the cost of its species plus a cost per slot item, discounted by how far up the thermometer it is.
- Fitting a creature looks like EVE's fitting window.
- A battle starts with each team's **starting creatures**: the ones placed at the bottom of the thermometer.
- A team wins by destroying the opponent's **summoning stone**. The stone is just a target with health.
- Some abilities will raise heat in other ways than the heat action.
- Heat only rises during a battle.
- The thermometer runs from 0 to 1000; how much things raise heat comes with the data.
- A team built around the thermometer should be able to reach 75% of it (750) in 75% of its games (Henry, after the first playtest, 2026-12-01).
- Against an all-at-heat-0 rush, Henry chose "faster heat, bigger discounts, and possibly accelerating returns for filling up your thermometer" (2026-12-01). In the data:
  - all heat from creatures and items counts 1.5x;
  - heat comes in up to another 1.5x faster as the thermometer fills;
  - the discount reaches 90% at heat 1000.
  With these, thermometer teams (the Kiln, the Furnace) beat single-fit rushes 63% of the time, and the Kiln reaches 750 in 99% of its battles.
  Asked whether "accelerating returns" meant heat coming in faster or the team getting stronger, Henry answered: "I meant heat coming in faster (or the discount getting larger)" (2026-12-02). Heat coming in faster is what's built.
- An arriving creature appears next to its team's summoning stone by default.
- A creature only has the heat action if it has a slot that gives it; the same goes for all active abilities.
- When a battle begins, you see your opponent's species and thermometer, then you choose the map shape.
- The map shapes to choose from: open field, 2 lanes, 3 lanes, S shape, rooms, dense spotted, light spotted, single choke point, a lake or circle you have to walk around, C shape, Manhattan blocks, mostly open with a few 4x1 walls for cover, and arena.
- For now, battles are asynchronous: the live player chooses the map shape every time, and the other team is a cached team.
- Each time a team is played against live, it plays offline. The leaderboard shows attacking and defending scores both, and a team's overall success depends on both.
- In battle, creatures are run by a clever general gameplay solver algorithm, which Claude is to come up with.
- In v1, the live player just watches the battle.
- A time limit should only happen rarely: ideally the game is balanced so battles end normally. Maybe, in a long stalemate, the thermometer happens again, faster, and damage starts getting scaled up, heating everything up to guaranteed breaking, before the time limit's remaining-strength tiebreaker.
- Campaign mode's design is deferred.
- Creatures have a **health** pool and a **mana** pool.
- They can gain D&D-style **DR** (damage reduction): like D&D's, certain damage types get past it (DR 5/fire, say).
- Damage types: the traditional elemental ones, plus piercing, bludgeoning and slashing. D&D's elements (fire, cold, lightning, acid) to start with. Poison is its own damage type too (from the poison glands).
- They can be **spellified** by enemies who pump them full of 2x their max mana. A spellified creature is effectively dead.
  - For now, spellifying takes twice the creature's max mana or 40, whichever is higher (so a creature with no mana pool isn't spellified by any mana at all). Hopefully spellifying gets developed further later; otherwise it will be cut.
- Mana is spent mostly on activated abilities.
- Mana is more like a traditional mana pool: by default it fills linearly, more slowly than EVE's capacitor (and unlike the capacitor's curve). It was first to start empty.
  - After the first playtest (casters got their first spell off about 12 s after arriving, in battles of about 77 s): "We could just reduce mana costs and/or start with 25% mana" (2026-12-01). The playtest now starts creatures at 25% mana, and mana costs get tuned in the data.
- Health doesn't regenerate by default, but things that give max HP often also give health regeneration.

## In progress

**The first game data.** Maybe start with the amphibians: 7 species? Approximately 6 to 24 slots per species? About 50 slot items?

The data itself goes in [`data.md`](data.md), starting with the newt.

**The attack formula.** Small creatures need something so they aren't just worse. Henry's idea: something like your dodge score multiplied by how small your footprint is.

- Dodge is a chance to avoid the whole hit: an attack hits or misses.
- An attack brings an **accuracy** score against dodge, from the slot item that makes it.
- Chance to hit = accuracy / (accuracy + footprint-adjusted dodge). ("Sounds about right.")
- Footprint-adjusted dodge = dodge / footprint area, to try first (a 1x1 keeps all its dodge, a 2x2 a quarter).
- Against area attacks, dodge reduces the damage partially rather than deciding hit or miss ("I think").
- Area damage taken = damage × accuracy / (accuracy + adjusted dodge): the same formula.
- An area attack hits each creature in it once, however many of its tiles it covers.
- Walls, at first, are solid: they block everything but are otherwise inert.
- Battlefield size: start with a wide range of sizes and whittle it down. Starting zones are placed logically on each map.
- Time is faux-real-time, via finely grained ticks.
- Whether an attack costs mana or runs on a cooldown is a data question (per item).
- Movement works like D&D's, maybe even down to attacks of opportunity, because otherwise there's a lot of weird dancing.
- Creatures block each other.
- Reach is possible.
- Creatures don't block line of sight.
- Area attacks hit allies too.
- Dead creatures leave corpses, which only matter if we make items that care.
- Stacking: unless otherwise noted, two modules of the same type stack, but severe diminishing returns kick in after that.

## Open questions

Asked one at a time (Henry, 2026-12-01). The basics are settled; next is the data design.

- Before a beta: the points pass (species and item point costs, the team budget, the thermometer discount) and the summoning stone's health. Claude's draft is in [`points-draft.md`](points-draft.md). Henry: "Let's try out a play test and then decide." The playtest page is in [`../web/`](../web/README.md). Henry wanted all three parts before deciding, and all three are built (2026-12-01): watching battles, building your own fits and teams, and the nb-pixel creatures. Henry's all-frog team then won every battle. Henry: "Do the repricing." Claude's simulation draft is [`points-draft-2.md`](points-draft-2.md), for review, and the playtest uses it.
- After the repricing, a team that started entirely at heat 0 still beat teams that waited on the thermometer: battles against a rush ended before the heat arrived. Henry's answer is the faster-heat rule above.
