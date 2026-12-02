# Creature Fitter: points draft 2 (from self-play)

Henry's all-frog team won every playtest battle. Henry: "Do the repricing" (2026-12-01). This is Claude's draft for Henry's review, and the playtest page uses it now. The first draft, priced by hand, is [`points-draft.md`](points-draft.md).

## How it was priced

The tools are in [`../web/tools/reprice/`](../web/tools/reprice/). There were two passes.

**1. What things add (`reprice2.py`, `price.py`).** 12000 battles between random legal teams under the draft 1 prices, on random maps.

- A regression weighs what the starting creatures fielded:
  - health and regen;
  - dodge and damage reduction, scaled by the health they protect;
  - damage per second by kind, and early spell burst;
  - damage times health, speed, mana and auras;
  - each species, the points paid for waiting creatures, and the team's heat.
- Each item-size's price is what it adds to random fits with room for it, taken where it helps most (the upper quartile).
- The scale keeps the overall price level, and S ≤ M ≤ L.
- The weights called 79% of battles right from team contents alone.

**2. Countering the meta (`meta.js`).** Random teams almost never stack one strong kit, so pass 1 could not see your frogs. Each of 8 iterations:
- plays the strongest single-fit teams (one fit, as many as the budget buys, all at heat 0) against each other. These are the example fits, the bolt kits, and the best of 120 random fits.
- raises the prices of the items in any build that wins over 65%, and lowers them a little in builds under 25%;
- rescales so the budget keeps its meaning.

Species prices are unchanged: the model can't value a hull's slots, mind and body. Learning, Training and Discipline keep their prices because they only make room.

## What things are worth (pass 1, in points)

| Thing | Points | ± |
|---|---|---|
| 100 max HP | 4.6 | 1.6 |
| 1 HP regen a second | -1.0 | 1.4 |
| 100 footprint-adjusted dodge, per 100 HP it protects | 19.7 | 1.4 |
| 10 physical DR, per 100 HP | 11.3 | 0.8 |
| 10 elemental DR, per 100 HP | 10.3 | 1.7 |
| 10 melee damage a second | 9.4 | 1.0 |
| 10 ranged weapon damage a second | 52.7 | 1.6 |
| 10 sustained spell damage a second (bolts, chain) | -23.5 | 3.4 |
| 10 area spell damage a second | 11.5 | 2.1 |
| 100 spell damage in the first ten seconds | 55.5 | 2.7 |
| damage x health (10 dps x 100 HP), the Lanchester term | 13.2 | 0.6 |
| a hold or mana flood | 35.6 | 2.3 |
| 1 tile a second of speed | 6.9 | 3.8 |
| 100 max mana | 13.1 | 0.9 |
| an aura (per 1% regen) | 13.8 | 1.2 |
| 10 heat a second | -16.3 | 2.1 |
| 10 heat a second x 100 waiting points | 16.5 | 0.6 |
| 100 points paid for waiting creatures | 4.7 | 1.9 |

The weights overlap: sustained spell damage, burst and damage × health move together. So read a single weight with care; the item prices are what they add up to.

Pass 2 then moved the items in the strongest builds further.

## The thermometer

> **Since this draft:** Henry chose faster heat, bigger discounts and accelerating returns (see [`design.md`](design.md)). The discount is now 90% at heat 1000, heat counts 1.5x, and it comes in up to another 1.5x faster as the thermometer fills. The heat items' prices were set before that change, so they may now be cheap for what they do.

Points paid for waiting creatures bought about 0.11 of their price in value, so waiting was overpriced. The maximum discount moved from 0.6 to 0.8 (at heat 1000).

This mostly reflects random teams, whose heat makers are random too. A team built around heat (the Kiln, the Furnace) gets far more from its waiting creatures. The flat price can't tell those apart.

## Species

| Species | Draft 1 | Draft 2 |
|---|---|---|
| Newt | 20 | 20 |
| Toad | 30 | 30 |
| Axolotl | 35 | 35 |
| Salamander | 50 | 50 |
| Frog | 55 | 55 |
| Olm | 60 | 60 |
| Caecilian | 80 | 80 |

## Items

Points per size, draft 1 → draft 2. Items at 1 or 2 points added almost nothing in the simulations.

| Item | S | M | L | One size |
|---|---|---|---|---|
| Heart | 6 → **14** | 14 → **61** | 26 → **82** |  |
| Spirit | 6 → **3** | 14 → **51** | 26 → **51** |  |
| Learning |  |  |  | 6 |
| Training |  |  |  | 6 |
| Eyes | 5 → **1** | 10 → **2** | 17 → **3** |  |
| Muscle | 5 → **3** | 10 → **4** | 17 → **5** |  |
| Focus | 5 → **1** | 10 → **1** | 17 → **1** |  |
| Reflexes | 6 → **3** | 12 → **5** | 20 → **8** |  |
| Bravery | 5 | 10 → **5** | 16 → **8** |  |
| Fervor | 6 → **1** |  | 18 → **1** |  |
| Hunter | 10 → **3** | 20 → **4** | 34 → **5** |  |
| Berserker Muscle | 10 → **5** | 20 → **8** | 34 → **8** |  |
| Arcane Focus | 10 → **14** | 20 → **14** | 34 → **14** |  |
| Quicksilver Reflexes | 12 → **5** | 24 → **5** | 40 → **9** |  |
| Great Heart | 12 → **11** | 28 → **73** | 52 → **73** |  |
| Deep Spirit | 12 → **9** | 28 → **65** | 52 → **77** |  |
| Discipline |  |  |  | 12 |
| Armor | 6 → **14** | 13 → **20** | 24 → **29** |  |
| Frost Ward | 4 → **2** | 8 → **4** | 14 → **5** |  |
| Fire Ward | 4 → **2** | 8 → **4** | 14 → **5** |  |
| Shock Ward | 4 → **5** | 8 → **5** | 14 → **5** |  |
| Acid Ward | 4 → **2** | 8 → **4** | 14 → **5** |  |
| Poison Ward | 4 → **2** | 8 → **4** | 14 → **5** |  |
| Thick Skin |  | 12 |  |  |
| Cloak | 6 → **2** | 12 → **7** | 20 → **7** |  |
| Shadow Cloak | 12 → **4** | 24 → **5** | 40 → **11** |  |
| Grips | 6 → **3** | 12 → **4** | 20 → **9** |  |
| Feet | 4 → **1** | 8 → **1** | 13 → **2** |  |
| Poison Glands | 5 | 10 → **23** | 17 → **23** |  |
| Water Amulet | 8 → **6** | 16 → **10** | 28 → **12** |  |
| Fire Amulet |  | 20 → **5** |  |  |
| Short Sword |  |  |  | 8 → **15** |
| Longsword |  |  |  | 14 → **20** |
| Greatsword |  |  |  | 22 → **20** |
| Spear | 8 → **18** | 14 → **20** | 24 → **20** |  |
| Slingshot | 6 → **21** | 12 → **33** |  |  |
| Bow and Arrow | 12 → **34** | 22 → **45** | 36 → **95** |  |
| Rapier |  |  |  | 16 → **24** |
| Glaive |  |  |  | 44 → **22** |
| Shield | 7 → **5** | 14 → **7** | 24 → **8** |  |
| Frost Bolt | 8 → **29** | 16 → **48** | 30 → **48** |  |
| Fire Bolt | 8 → **40** | 16 → **42** | 30 → **42** |  |
| Shock Bolt | 8 → **24** | 16 → **54** | 30 → **54** |  |
| Acid Splash |  | 20 → **7** | 36 → **8** |  |
| Fireball |  | 20 → **7** | 36 → **13** |  |
| Hold |  | 24 → **9** | 40 → **9** |  |
| Mana Flood |  | 18 → **8** | 32 → **8** |  |
| Chain Lightning |  |  | 40 → **18** |  |
| Energy Ballista |  |  | 34 → **12** |  |
| Summoner | 8 → **6** | 16 → **7** | 28 → **9** |  |
| Summoning Stance | 8 → **10** | 16 → **19** | 28 → **43** |  |

## Checks

Single-fit teams (one fit, as many as the budget buys, all at heat 0), playing each other:

| | Best | Worst |
|---|---|---|
| Draft 1 | bolt frog 100%, Henry's frog 83%, archer 74% | spear frog 19%, duelist 17%, flooder 9% |
| Draft 2 | archer 76%, skirmisher 70%, Henry's frog 67% | caster 28%, flooder 19% |

Henry's frog fit (Greatsword, medium Shock Bolt, medium Heart, medium Spirit, Learning) goes from 127 points to 247. The bolt-only version goes from 105 to 227.

**Open at the time, and not a price question (since answered by the faster-heat rule):** anything that starts entirely at heat 0 beat the example teams.
- Henry's frogs: the 3 that now fit the budget still beat every example team.
- Single-fit rushes win 64–83% against them.
- The example teams put most of their points on the thermometer. In the simulations, points paid for waiting creatures bought about a tenth of their price in value. Battles against a rush are over before the heat arrives.

The maximum discount went from 0.6 to 0.8, which makes the thermometer teams (the Kiln, the Furnace) strong against the other example teams. It doesn't help against a rush.

## Limits

- Random teams aren't good teams. The prices say what things add to an average fit, not to the best one.
- The model adds creatures up. It can't see a combination that is worth more than its parts (a heat engine with a high thermometer, a flooder with a burst caster) beyond the few products it has (damage × health, heat × waiting points).
- The solver plays both sides, so anything it plays badly comes out underpriced. That likely includes speed (Feet), Fervor and accuracy.
- Pass 2 only saw single-fit teams. Mixed teams can still find a combination it missed.
