# Creature Fitter: point costs (DRAFT for Henry's review)

> Superseded by [points draft 2](points-draft-2.md), repriced from self-play after the first playtest.

Nothing here is decided: these are Claude's drafted numbers for Henry to change or take. Once taken, they move into `data.md`.

## The budget and the thermometer

- **Team budget: 850 points.** Checked against example teams below: fifteen light creatures spread up the thermometer cost about 830, five heavy ones about 700 (with room for a sixth).
- **Thermometer discount: linear, up to 60% off.** A creature placed at heat *h* costs its full price × (1 − 0.6 × *h* / 1000), rounded. Starting creatures (heat 0) pay full price.

| Heat | 0 | 250 | 500 | 750 | 1000 |
|---|---|---|---|---|---|
| Price | 100% | 85% | 70% | 55% | 40% |

- **Summoning stone: 1,500 health** (suggested alongside, since the beta needs a number). About 25 seconds of five attackers' focused weapon damage once its defenders are gone.

## Species

Costs follow the order Henry gave them in, which tracks slot count, mind plus body, and passive strength.

| Species | Points | Slots | Mind + body |
|---|---|---|---|
| Newt | 20 | 2 / 2 / 2 | 150 |
| Toad | 30 | 2 / 3 / 3 | 200 |
| Axolotl | 35 | 4 / 1 / 2 | 150 |
| Salamander | 50 | 4 / 4 / 4 | 300 |
| Frog | 55 | 4 / 2 / 3 | 240 |
| Olm | 60 | 1 / 4 / 6 | 260 |
| Giant caecilian | 80 | 0 / 8 / 8 | 400 |

## Slot items

Roughly: points follow what an item adds, so each size step costs about twice the one below it; items that are only good against one element (wards) are cheaper; fancy items cost about twice their basic version; items that make heat or disable cost a premium.

| Item | Slot | Points (S / M / L) |
|---|---|---|
| Heart | internal | 6 / 14 / 26 |
| Spirit | internal | 6 / 14 / 26 |
| Learning | internal | 6 |
| Training | internal | 6 |
| Short sword | held | 8 |
| Longsword | held | 14 |
| Greatsword | held | 22 |
| Bolt (Frost, Fire, Shock) | held | 8 / 16 / 30 |
| Acid Splash, Fireball | held | – / 20 / 36 |
| Armor | worn | 6 / 13 / 24 |
| Ward (each element) | worn | 4 / 8 / 14 |
| Cloak | worn | 6 / 12 / 20 |
| Eyes | internal | 5 / 10 / 17 |
| Muscle | internal | 5 / 10 / 17 |
| Focus | internal | 5 / 10 / 17 |
| Reflexes | internal | 6 / 12 / 20 |
| Water Amulet | worn | 8 / 16 / 28 |
| Poison Glands | worn | 5 / 10 / 17 |
| Slingshot | held | 6 / 12 / – |
| Grips | worn | 6 / 12 / 20 |
| Spear | held | 8 / 14 / 24 |
| Bow and arrow (held + worn) | held+worn | 12 / 22 / 36 |
| Feet | worn | 4 / 8 / 13 |
| Fire Amulet | worn | – / 20 / – |
| Summoner's Staff | held | 8 / 16 / 28 |
| Fervor | internal | 6 / – / 18 |
| Summoning Stance (two held) | held x2 | 8 / 16 / 28 |
| Energy Ballista | held | – / – / 34 |
| Shield | held | 7 / 14 / 24 |
| Thick Skin | worn | – / 12 / – |
| Bravery | internal | 5 / 10 / 16 |
| Hunter's Eyes | internal | 10 / 20 / 34 |
| Berserker Muscle | internal | 10 / 20 / 34 |
| Arcane Focus | internal | 10 / 20 / 34 |
| Quicksilver Reflexes | internal | 12 / 24 / 40 |
| Great Heart | internal | 12 / 28 / 52 |
| Deep Spirit | internal | 12 / 28 / 52 |
| Discipline | internal | 12 |
| Shadow Cloak | worn | 12 / 24 / 40 |
| Rapier | held | 16 |
| Glaive | held | 44 |
| Hold | held | – / 24 / 40 |
| Mana Flood | held | – / 18 / 32 |
| Chain Lightning | held | – / – / 40 |

## Example creatures (every fit checked for slots, mind and body)

| Creature | Points | Fit (held · worn · internal) |
|---|---|---|
| Light newt skirmisher (Newt) | 56 | short sword, small slingshot · small cloak, small feet · small reflexes, small heart |
| Toad summoner (Toad) | 109 | medium summoning stance (both held) · medium armor, small water amulet, small feet · large heart, small fervor, learning |
| Axolotl caster (Axolotl) | 85 | medium and small bolts, small summoner's staff · small cloak · small spirit, learning |
| Salamander fire mage (Salamander) | 135 | medium fireball, small fire bolt, small shield · small fire ward, small cloak, small armor, small feet · small spirit, medium heart, small focus, small eyes |
| Frog duelist (Frog) | 140 | rapier, short sword, small shield · medium grips, small feet · medium berserker muscle, medium reflexes, small heart |
| Olm mana flooder (Olm) | 160 | large mana flood · medium hold (worn, by its passive), small cloak, small feet · small spirit, small deep spirit, small eyes, small bravery, learning |
| Giant caecilian wall (Giant caecilian) | 210 | greatsword (worn, by its passive), medium armor, thick skin, medium ward, small cloak, medium water amulet · large heart, medium bravery, small spirit, small eyes, training |

**Wide: 15 creatures, 830 of 850**

| Creature | Heat | Full price | Placed price |
|---|---|---|---|
| Light newt skirmisher | 0 | 56 | 56 |
| Light newt skirmisher | 0 | 56 | 56 |
| Light newt skirmisher | 0 | 56 | 56 |
| Light newt skirmisher | 0 | 56 | 56 |
| Axolotl caster | 0 | 85 | 85 |
| Light newt skirmisher | 150 | 56 | 51 |
| Light newt skirmisher | 150 | 56 | 51 |
| Light newt skirmisher | 150 | 56 | 51 |
| Light newt skirmisher | 300 | 56 | 46 |
| Light newt skirmisher | 300 | 56 | 46 |
| Light newt skirmisher | 300 | 56 | 46 |
| Frog duelist | 500 | 140 | 98 |
| Light newt skirmisher | 600 | 56 | 36 |
| Light newt skirmisher | 600 | 56 | 36 |
| Toad summoner | 750 | 109 | 60 |

**Tall: 5 creatures, 703 of 850**

| Creature | Heat | Full price | Placed price |
|---|---|---|---|
| Giant caecilian wall | 0 | 210 | 210 |
| Salamander fire mage | 0 | 135 | 135 |
| Olm mana flooder | 0 | 160 | 160 |
| Toad summoner | 200 | 109 | 96 |
| Frog duelist | 450 | 140 | 102 |

## Found while drafting

- **Fitting is tight, especially for casters.** Four of the first example fits were over their mind or body. A spirit costs as much mind as a spell of the same size, so a caster can't carry a medium spirit and two medium spells: the axolotl, salamander and olm all needed a small spirit, and the axolotl and olm needed Learning (+30 mind) to fit at all. Worth deciding whether that's the intended tension or the spirit's mind cost should come down.
- **The giant caecilian runs out of body before slots.** With 16 slots and 200 body, it fills about 11 slots before body runs out (it took Training to fit a large heart and a greatsword).

