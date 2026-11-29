# Worldspan art: format and sprite list

The game loads every sprite from the `.txt` files in this folder at compile time. A sprite is a grid of characters, one character per pixel. Each character maps to a palette index in `palette.txt`.

## File format

```
faction forms          <- first line: which faction's colours A..L mean (omit in common.txt)
# comments start with #
sprite gamma 8x12      <- name, then width x height in pixels
........
...oo...
...
end
```

Rows must be exactly `width` characters, and there must be exactly `height` rows.

## Characters

| Char | Index | Use |
|---|---|---|
| `.` | 0 | transparent |
| `o` | 1 | ink: the 1 px dark outline every foreground sprite needs |
| `A B C` | faction ramp 1: dark, mid, light | the faction's main material |
| `D E F` | faction ramp 2 | second material |
| `G H I` | faction ramp 3 | third material / glow |
| `J K L` | faction ramp 4 | accent |
| `p q r` | team colour dark, mid, light | **every piece needs a few of these** (a pennant, a band, a lamp). The game remaps them to blue for player 1 and red for player 2. |
| `w` | 19 | near-white |
| `W` | 30 | pure white (sparingly: glints) |
| `y` | 20 | yellow |
| `g h j` | rock ramp (9, 10, 11) | stone |
| `s` | 7 | starlight |
| `n l` | Well gold (13, 14) | Light itself |
| `v` | 116 | venom green |
| `u` | 117 | heat |
| `b` | 118 | beam white-blue |
| `c` | 119 | charted cyan |
| `m` | 120 | bewitched violet |
| `d` | 121 | dark grey (unpowered) |
| `e` | 122 | sprout green |

The faction ramps (from `palette.txt`):
- **forms:** ice white, violet, stained glass (rose, rose, blue), gold thread
- **electric:** brass, amber lamp light, steel teal, brick
- **marsh:** moss, bark, toadstool magenta glow, pond cyan
- **carto:** hull white, survey blue, regolith grey, signal orange
- **chron:** stone and earth, fire, gold and silk, space teal-white
- **rad:** ultraviolet, solar orange-yellow, nebula pink, gravity and antimatter green
- **lost:** carpet maroon, cabinet wood, screen green, clock cream

## Style rules (AGENTS.md)

- Early-1990s DOS/VGA. Each material has 3 shades plus the ink outline. No anti-aliasing: every pixel is one solid palette colour.
- **Crisp 1 px ink (`o`) hull** around every foreground sprite.
- **Grounded:** the sprite's bottom row (`row = h - 1`) must contain pixels. Nothing floats above empty rows.
- Light comes from the top-left: lighter on the top and left edges, darker on the bottom and right.
- The game is viewed top-down with a slight tilt, like NetStorm. A piece's **footprint** is the bottom square of its sprite, and tall pieces rise above it.
- **Sizes:**
  - **1-tile piece:** `8x12`. The bottom 8x8 is its tile.
    - A *low* piece (small guns, posts, utility) keeps to roughly the bottom 8 to 9 rows.
    - A *tall* piece (walls, big guns, sources) uses the full 12.
  - **2x2 piece** (Sources, tier-3 guns, Museum, Relay): `16x20`. The bottom 16x16 is its footprint.
  - **Core:** `24x30`. The bottom 24x24 is its footprint.
- **Facing:** facing arrows are drawn by the game, so draw directional guns (Line, Cone) pointing **up** (north) and keep them readable.
- **Readability over detail:** each piece has to read at 1x on a dark starfield next to its neighbours. Give each piece a distinct silhouette within its faction.
- Each faction looks like its album's world (see `../design/01-core-and-factions.md`, the faction's "World" paragraph).

## Sprite list

Names must match exactly. All are `8x12` unless noted.

**forms.txt** (`faction forms`)
- `core` 24x30: a slow-turning crystal
- `alpha` 16x20: Source, a single point of light on a plinth
- `epsilon`: tiny needle (low)
- `beta`: a diagonal mirror drawn as `/` (tall). The game mirrors it for `\`.
- `delta`: a stained-glass pane post (low)
- `gamma`: Line gun (tall)
- `zeta` 16x20: convergence beam (tall)
- `emblem` 12x12: faction emblem (no hull needed)

**electric.txt** (`faction electric`)
- `core` 24x30: a street corner with a World's Fair pavilion
- `junction` 16x20: transformer junction
- `streetlamp` (low)
- `pylon`: shuttle cable pylon (tall)
- `tesla` (tall)
- `museum` 16x20: glass dome
- `starbridge` 16x20: orbital tether tower
- `depot` 16x20: rail depot
- `express_h` 8x8 and `express_v` 8x8: the train seen running east-west and north-south
- `emblem` 12x12

**marsh.txt** (`faction marsh`)
- `core` 24x30: a still pond under the stars, ringed with reeds and toadstools
- `leystone` 16x20: an ancient standing stone with glowing runes
- `dewcup` (low): Twen's dew cup, a leaf cup
- `spitter` (low): a spitting toad
- `bastion` (tall): a bark wall
- `bastion_root` (low): its stump while it regrows
- `starpond` (low): a small pond with star reflections
- `loom` (tall): Daot's loom
- `croak` 16x20: Gorf's croak, a huge bullfrog
- For each of `leystone dewcup spitter bastion starpond loom croak`: a `<name>_young` sprite of the same size, the same piece freshly planted and smaller
- `emblem` 12x12

**carto.txt** (`faction carto`)
- `core` 24x30: a fragment of the survey ship
- `beacon` 16x20
- `dish` (tall): survey dish
- `probe` (low): probe needle
- `moonlet` 6x6: a small moon rock that orbits a tower (grounded rule doesn't apply)
- `vesta` (tall): regolith block
- `launcher` (tall): 'Oumuamua launcher
- `rogue_a` 8x8 and `rogue_b` 8x8: a tumbling elongated rogue body in two frames
- `array` 16x20: long baseline array
- `emblem` 12x12

**chron.txt** (`faction chron`). There are five Ages, 0 to 4: Prehistory, Stone Age, Golden Age, Space Age, Posthistory.
- `core_0`..`core_4` 24x30: a cave hearth, a stone hall, a golden court, a launch complex, a pale rendered archive
- `hearth_0`..`hearth_4` 16x20: fire pit, forge, observatory, launch pad, archive
- `sling_0`..`sling_4` (low): sling, catapult, bombard, rocket battery, rendered strike emitter
- `watch_0`..`watch_4` (tall): spear post, archer tower, musket bastion, flak array, light lattice
- `palisade_0`..`palisade_4` (tall): stakes, stone wall, castle wall, blast shield, firewall
- `standard_1`..`standard_4` (low): banner, silk screen post, force fence post, render boundary post
- `great_2`..`great_4` 16x20: lighthouse, orbital laser, recursion
- `emblem` 12x12

**rad.txt** (`faction rad`)
- `core` 24x30: a small banked-down sun
- `solar` 16x20
- `ultraviolet`, `gravitational`, `nebular` (low to mid): glowing radiant bodies, each in its own colour
- `maser` (tall): microwave maser
- `antimatter` 16x20: a containment pod
- `emblem` 12x12

**lost.txt** (`faction lost`)
- `core` 24x30: a closed-off arcade, its doors shut, cabinets glowing inside
- `door` 16x20: a door standing on its own
- `cabinet_1`, `cabinet_2`, `cabinet_3` (low to mid): arcade cabinets with 1, 2 and 3 coloured stripes
- `hours` (tall): a wall clock on a post
- `lost` (low): a fog machine or misted doorway
- `longhall` (tall): a long corridor gun
- `nextgame` 16x20: an insert-coin cabinet
- `emblem` 12x12

**common.txt** (no faction line: no `A`..`L`)
- `tap` (low): a Tap on a Light Well
- `relay` 16x20: Relay
- `well` 8x8: a Light Well on an islet, golden light welling up
- **Shape icons, 7x7:** `icon_ring`, `icon_cone`, `icon_line`, `icon_lob`, `icon_field`, `icon_aura`, `icon_drift`
- **Stat icons, 7x7:**
  - `icon_hp` (heart)
  - `icon_light` (a Light drop or spark, gold)
  - `icon_dmg` (a burst)
  - `icon_range` (a span arrow)
  - `icon_time` (a small clock)
  - `icon_tier` (a pip)
- **Status icons, 5x5:**
  - `st_dark` (lamp out)
  - `st_venom`
  - `st_bewitched`
  - `st_charted` (grid)
  - `st_growing` (sprout)
  - `st_hidden` (dotted eye)
  - `st_level` (star)
- **Buttons, 12x12** (icon only; the frame is drawn by the game):
  - `btn_end` (end turn: a play triangle)
  - `btn_replay`
  - `btn_slow`
  - `btn_fast`
  - `btn_rotate`
  - `btn_salvage` (recycle)
  - `btn_menu`
  - `btn_feedback` (speech bubble)
  - `btn_age` (a sunrise, for the Chronicle's advance)
- `pointer` 8x11: the mouse pointer, an arrow with its tip at the top-left pixel (0,0), white with an ink outline

## Checking your work

```
python3 -I art/preview.py art/forms.txt /tmp/forms.png
```

This checks every sprite (sizes, unknown characters, grounded bottom row) and writes a 4x sheet you can look at.
