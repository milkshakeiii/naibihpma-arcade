# Worldspan art: format and sprite list

The game loads every sprite from `sprites.txt` at compile time. A sprite is a grid of characters, one character per pixel. Each character maps to a palette index in `palette.txt`.

## File format

```
# comments start with #
sprite drum 20x20      <- name, then width x height in pixels
......oooooooo......
...
end
```

Rows must be exactly `width` characters, and there must be exactly `height` rows (`cargo test` checks).

## Characters

| Char | Index | Use |
|---|---|---|
| `.` | 0 | transparent |
| `o` | 1 | ink: the 1 px dark outline every foreground sprite needs |
| `a b c d` | 24-27 | stone, dark to light |
| `i j k l` | 28-31 | iron, dark to light |
| `p q r` | 32-34 | team colour, dark to light. Drawn in blue; the game remaps it to red for the other side. |
| `x y z` | 40-42 | the disc's cyan, dark to light |
| `1`-`7` | 16-22 | dirt, dark to light, then dust and light dust |
| `w` | 4 | near-white (icons, the pointer) |
| `W` | 3 | pure white (sparingly: glints) |
| `Y` | 6 | yellow |

## Style rules (AGENTS.md)

- Early-1990s DOS/VGA. Each material has 3 or 4 shades plus the ink outline. No anti-aliasing.
- **Crisp 1 px ink (`o`) hull** around every foreground sprite.
- **Grounded:** the bottom row (`row = h - 1`) must contain pixels.
- Light comes from the top-left: lighter on the top and left edges, darker on the bottom and right.
- The view is top-down with a slight tilt: round things show an elliptical top and a front wall.

## Sprites

- `drum` 20x20: the mortar's stone drum, with the team band and an iron socket on top. Its ground point is (10, 14). The game draws the tube from the socket in the tower's facing.
- `disc0`, `disc1` 11x6: the disc in two spin frames.
- `pointer` 8x11: the mouse pointer (the OS cursor, never drawn into the frame).
- `icon_pause`, `icon_play`, `icon_note` 7x7: button icons.
