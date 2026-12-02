# Creature Fitter: game data

The first set (see `design.md`, *In progress*): amphibians from Naibihpma first. Like `design.md`, this holds only Henry's decisions, with a question mark where he left one.

## Species

Slot counts are always written held / worn / internal.

Species are listed in increasing point cost.

| Species | Footprint | Slots (held / worn / internal) | Mind | Body | Base speed (tiles/s) | Passive |
|---|---|---|---|---|---|---|
| Newt | the smallest | 2 / 2 / 2 | 75? | 75? | 1.5 | Dodge from items in its internal slots is 25% stronger. |
| Toad | 2x2 | 2 / 3 / 3 | 50 | 150 | 1.0 | Gains mana equal to 10% of HP lost; +20% HP regen from effects that increase HP regen. |
| Axolotl | 1x1 | 4 / 1 / 2 | 110 | 40 | 1.0 | Regeneration: heals HP equal to 25% of the mana it spends. A small magic user. |
| Salamander | 2x2 | 4 / 4 / 4 | 150 | 150 | 1.2 | +30% fire damage; reduces fire damage taken by 5. |
| Frog | 1x1 | 4 / 2 / 3 | 80 | 160 | 1.6 | Leap: moves over other creatures instead of being blocked by them, and its movement never provokes attacks of opportunity. An advanced small fighter. |
| Olm | 1x1 | 1 / 4 / 6 | 200 | 60 | 0.8 | Can wear spell held items in its worn slots. |
| Giant caecilian | 3x3 | 0 / 8 / 8 | 200 | 200 | 0.6 | Can wear weapons in its worn slots; +30% max HP and mana from internal slots. |

**To watch:** DR from different items adds up: a large Armor, large Shield and Thick Skin take 28 off every piercing hit, immune to spears, bows and the short sword.

**To watch:** the frog's leap (never provoking attacks of opportunity is a pretty big deal); kept for now, watched for balance and for how well the AI can use it.

**From the first playtest (2026-12-01):** Henry's fix for slow casters was to "reduce mana costs and/or start with 25% mana". Both are in: creatures arrive with 25% of their mana, and every spell's and staff's mana cost is cut to 60% (the old costs are noted in the tables). Casters roughly doubled their damage per point.

**Heat (2026-12-01):** all heat from creatures and items counts 1.5x what the tables say. It comes in up to another 1.5x faster as the thermometer fills: heatMult and heatAccel in `web/data.js`.

**To watch:** the giant caecilian wall's DR (11 slashing, 12 piercing, 17 bludgeoning) makes it immune to the newt's short sword and slingshot. It was the best value per point in the playtest.

## Slot items

Some items come in small, medium and large sizes (S/M/L), listed as S/M/L values; the rest have one size.

| Item | Slot | Body cost | Mind cost | Effect |
|---|---|---|---|---|
| Heart | Internal | 25 / 50 / 85 | | +45 / 125 / 225 max HP; +0 / 1 / 2 HP regen per second |
| Spirit | Internal | | 25 / 50 / 85 | +30 / 80 / 150 max mana; +1 / 2 / 4 mana regen per second (the heart's counterpart for mana: less maximum, more regen) |
| Learning | Internal | 10 | | +30 mind |
| Training | Internal | | 10 | +30 body |
| Short sword | Held | 15 | 5 | Attack: 10 piercing every 1 s; accuracy 100; reach 1 |
| Longsword | Held | 40 | 10 | Attack: 18 slashing every 1.5 s; accuracy 75; reach 1 |
| Greatsword | Held | 80 | 15 | Attack: 40 slashing every 2.5 s; accuracy 50; reach 1 |
| Frost Bolt, Fire Bolt, Shock Bolt (S/M/L) | Held | 0 / 5 / 10 | 20 / 45 / 80 | Direct spell, one target, hit or miss: 25 / 55 / 120 damage (cold, fire, lightning respectively); 6 / 12 / 24 mana per cast (was 10 / 20 / 40); cooldown 2 / 3 / 4 s; accuracy 120 / 100 / 80; range 6 / 7 / 8 |
| Acid Splash, Fireball (M/L only) | Held | 5 / 10 | 55 / 95 | Splashy spell, area (hits allies too; dodge reduces it partially): 35 / 75 damage (acid, fire respectively); 18 / 36 mana per cast (was 30 / 60); area 3x3 / 5x5; cooldown 4 / 6 s; accuracy 90 / 70; range 6 / 7 |
| Armor (S/M/L) | Worn | 15 / 35 / 70 | | Physical DR 3 / 6 / 10 (elemental damage gets past it); L also costs 25% of dodge |
| Frost, Fire, Shock, Acid, Poison Ward (S/M/L) | Worn | | 10 / 25 / 45 | DR 4 / 8 / 14 against its element (cold, fire, lightning, acid, poison respectively) |
| Shield (S/M/L) | Held | 15 / 35 / 65 | | DR 4 / 7 / 12 against slashing and piercing (bypassed by bludgeoning; elemental and poison get past) |
| Thick Skin (M only) | Worn | 30 | | DR 6 against piercing and bludgeoning (bypassed by slashing) |
| Bravery (S/M/L) | Internal | | 10 / 25 / 45 | DR 3 / 5 / 8 against slashing and bludgeoning (bypassed by piercing) |
| Hunter's Eyes (S/M/L) | Internal | | 10 / 20 / 35 | Fancy: Eyes' +15 / 25 / 40% accuracy, plus +5 / 9 / 15% weapon damage |
| Berserker Muscle (S/M/L) | Internal | 10 / 20 / 35 | | Fancy: Muscle's +10 / 18 / 30% weapon damage, plus 5 / 9 / 15% faster weapon attacks |
| Arcane Focus (S/M/L) | Internal | | 10 / 20 / 35 | Fancy: Focus's +10 / 18 / 30% spell damage, plus +1 / 1 / 2 mana regen per second |
| Quicksilver Reflexes (S/M/L) | Internal | 10 / 25 / 45 | | Fancy: Reflexes' +30 / 60 / 100 dodge, plus +0.05 / 0.1 / 0.15 speed |
| Great Heart (S/M/L) | Internal | 25 / 50 / 85 | | Fancy: Heart's +45 / 125 / 225 max HP and +0 / 1 / 2 HP regen per second, plus +15 / 40 / 75 max mana |
| Deep Spirit (S/M/L) | Internal | | 25 / 50 / 85 | Fancy: Spirit's +30 / 80 / 150 max mana and +1 / 2 / 4 mana regen per second, plus +20 / 60 / 110 max HP |
| Discipline | Internal | 10 | | Fancy: Learning's +30 mind, plus +15 body |
| Shadow Cloak (S/M/L) | Worn | | 10 / 20 / 35 | Fancy: Cloak's +20 / 40 / 70 dodge, plus +0.05 / 0.1 / 0.15 speed |
| Rapier | Held | 15 | 5 | Fancy weapon (short sword's fitting): 12 piercing every 0.9 s; accuracy 120; reach 1 |
| Glaive | Held | 80 | 15 | Fancy weapon (greatsword's fitting): 40 slashing every 2.5 s; accuracy 60; reach 2 |
| Hold (M/L) | Held | | 60 / 100 | Fancy spell, the disable: for 24 / 42 mana (was 40 / 70), the target can't move, attack, cast or use abilities for 3 / 5 s; hit or miss; accuracy 90 / 80; range 6 / 7; cooldown 10 / 12 s |
| Mana Flood (M/L) | Held | | 50 / 90 | Fancy spell: for 18 / 36 mana (was 30 / 60), pours 60 / 150 mana into an enemy; accuracy 100 / 90; range 6 / 7; cooldown 6 / 8 s. On an ally it gives half the mana and never pushes past the ally's max, so it can't spellify a friend. |
| Chain Lightning (L only) | Held | 10 | 95 | Fancy spell: for 36 mana (was 60), 80 lightning damage to the target, then jumps to up to two more within 3 tiles for 40 each; accuracy 90; range 7; cooldown 6 s |
| Cloak (S/M/L) | Worn | | 10 / 20 / 35 | +20 / 40 / 70 dodge |
| Eyes (S/M/L) | Internal | | 10 / 20 / 35 | +15 / 25 / 40% accuracy on all attacks |
| Muscle (S/M/L) | Internal | 10 / 20 / 35 | | +10 / 18 / 30% weapon damage |
| Focus (S/M/L) | Internal | | 10 / 20 / 35 | +10 / 18 / 30% spell damage |
| Reflexes (S/M/L) | Internal | 10 / 25 / 45 | | +30 / 60 / 100 dodge (the newt's passive makes it 37 / 75 / 125) |
| Water Amulet (S/M/L) | Worn | | 15 / 30 / 55 | Allied amphibians within 3 / 4 / 5 tiles, the wearer included, regenerate 0.5 / 1 / 1.5% of their own max HP and max mana per second |
| Poison Glands (S/M/L) | Worn | 10 / 20 / 35 | | Every physical hit also deals +3 / 6 / 10 poison damage (poison is its own damage type) |
| Slingshot (S/M only) | Held | 10 / 25 | 5 / 10 | Attack: 6 / 12 bludgeoning every 1.2 / 1.8 s; accuracy 90 / 75; range 5 / 7 |
| Grips (S/M/L) (maybe) | Worn | 10 / 20 / 35 | | Weapon attacks 10 / 18 / 30% faster (attack interval divided by 1 + bonus); the only attack-speed item |
| Spear (S/M/L) | Held | 12 / 35 / 70 | 5 / 10 / 15 | Attack: 9 / 16 / 30 piercing every 1 / 1.4 / 2.2 s; accuracy 105 / 85 / 60; reach 1 / 1 / 2 (the large spear has reach) |
| Bow and arrow (S/M/L) | Held and worn (takes one of each) | 25 / 55 / 100 | 15 / 25 / 35 | Attack: 9 / 16 / 30 piercing every 1.2 / 1.6 / 2.2 s; accuracy 100 / 85 / 70; range 7 / 9 / 11. The giant caecilian (no held slots, can wear weapons) can fit it across two worn slots. |
| Feet (S/M/L) | Worn | 10 / 20 / 35 | | +0.1 / 0.2 / 0.3 speed |
| Fire Amulet (M only) | Worn | 25 | 60 | Each melee attack within 3 tiles of the wearer, by either side, hit or miss, adds 1 heat to the wearer's team |
| Summoner's Staff (S/M/L) | Held | | 15 / 35 / 65 | Action: spend 6 / 12 / 24 mana (was 10 / 20 / 40) to add 15 / 35 / 80 heat; every 2 / 3 / 4 s |
| Fervor (S/L only) | Internal | | 15 / 45 | Adds heat equal to 10 / 25% of the damage it takes (after DR) |
| Summoning Stance (S/M/L) | Held, takes two held slots | | 15 / 35 / 60 | In the stance: loses 0.5 / 1 / 2 HP and adds 4 / 9 / 20 heat per second; can't move, attack or cast. Entering or leaving it is the creature's action. |
| Energy Ballista (L only) | Held | 20 | 90 | Magic spell: 60 piercing damage for 30 mana (was 50); every 5 s; accuracy 110; range 18 |

**Fancy** items are strictly better than their basic versions (same slot and fitting cost, a second stat) and cost more points, about twice the basic version until the points pass.

So far a lot of these are basic items rather than amphibian items, and that's fine; a lot of them will end up general (hence plain names like "Feet").

The numbers will need balancing.
