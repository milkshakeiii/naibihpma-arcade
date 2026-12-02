# Creature Fitter: game data

The first set (see `design.md`, *In progress*): amphibians from Naibihpma first. Like `design.md`, this holds only Henry's decisions, with a question mark where he left one.

## Species

Slot counts are always written held / worn / internal.

Species are listed in increasing point cost.

| Species | Footprint | Slots (held / worn / internal) | Mind | Body | Passive |
|---|---|---|---|---|---|
| Newt | the smallest | 2 / 2 / 2 | 75? | 75? | Dodge from items in its internal slots is 25% stronger. |
| Toad | 2x2 | 2 / 3 / 3 | 50 | 150 | Gains mana equal to 10% of HP lost; +20% HP regen from effects that increase HP regen. |
| Axolotl | 1x1 | 4 / 1 / 2 | 110 | 40 | Regeneration: heals HP equal to 25% of the mana it spends. A small magic user. |
| Salamander | 2x2 | 4 / 4 / 4 | 150 | 150 | +30% fire damage; reduces fire damage taken by 5. |
| Frog | 1x1 | 4 / 2 / 3 | 80 | 160 | Leap: moves over other creatures instead of being blocked by them, and its movement never provokes attacks of opportunity. An advanced small fighter. |
| Olm | 1x1 | 1 / 4 / 6 | 200 | 60 | Can wear spell held items in its worn slots. |
| Giant caecilian | 3x3 | 0 / 8 / 8 | 200 | 200 | Can wear weapons in its worn slots; +30% max HP and mana from internal slots. |

**To watch:** the frog's leap (never provoking attacks of opportunity is a pretty big deal); kept for now, watched for balance and for how well the AI can use it.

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
| Direct damage spells: cold, fire, lightning (S/M/L) | Held | ? | ? | ? |
| Splashy spells: acid, fire (M/L only, no S) | Held | ? | ? | ? |

The numbers will need balancing.
