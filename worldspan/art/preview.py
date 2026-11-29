"""Check a Worldspan sprite file and render it as a 4x contact sheet.

    python3 -I art/preview.py art/forms.txt out.png [scale]

Checks: row widths, row counts, unknown characters, a grounded bottom row, and that each piece
sprite has team-colour pixels. The sheet puts every sprite on a dark starfield tile, in file
order, left to right; the list of names is printed in the same order.
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FACTION_BASE = {"forms": 32, "electric": 44, "marsh": 56, "carto": 68,
                "chron": 80, "rad": 92, "lost": 104}
SHARED = {'.': 0, 'o': 1, 'w': 19, 'W': 30, 'y': 20, 'p': 24, 'q': 25, 'r': 26,
          'g': 9, 'h': 10, 'j': 11, 's': 7, 'n': 13, 'l': 14, 'v': 116, 'u': 117,
          'b': 118, 'c': 119, 'm': 120, 'd': 121, 'e': 122}
NO_TEAM_OK = ("emblem", "icon_", "st_", "btn_", "pointer", "well", "moonlet", "rogue_", "express_")
NO_GROUND = ("emblem", "icon_", "st_", "btn_", "pointer", "moonlet", "rogue_", "express_")


def palette():
    pal = {}
    with open(os.path.join(HERE, "palette.txt")) as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                i, hx, _ = line.split(None, 2)
                v = int(hx, 16) & 0xFCFCFC
                pal[int(i)] = ((v >> 16) & 255, (v >> 8) & 255, v & 255)
    return pal


def parse(path):
    key = dict(SHARED)
    sprites, errors = [], []
    with open(path) as f:
        lines = [l.rstrip("\n") for l in f]
    i = 0
    while i < len(lines):
        line = lines[i].strip()
        i += 1
        if not line or line.startswith("#"):
            continue
        if line.startswith("faction "):
            base = FACTION_BASE[line.split()[1]]
            for k, ch in enumerate("ABCDEFGHIJKL"):
                key[ch] = base + k
            continue
        if line.startswith("sprite "):
            _, name, size = line.split()
            w, h = (int(v) for v in size.split("x"))
            rows = []
            while i < len(lines) and lines[i].strip() != "end":
                rows.append(lines[i].strip())
                i += 1
            i += 1
            if len(rows) != h:
                errors.append(f"{name}: {len(rows)} rows, expected {h}")
            for r, row in enumerate(rows):
                if len(row) != w:
                    errors.append(f"{name}: row {r} is {len(row)} wide, expected {w}")
                for ch in row:
                    if ch not in key:
                        errors.append(f"{name}: unknown character {ch!r} in row {r}")
            px = [[key.get(ch, 0) for ch in row.ljust(w, ".")[:w]] for row in rows[:h]]
            while len(px) < h:
                px.append([0] * w)
            if not name.startswith(NO_GROUND) and not any(px[h - 1]):
                errors.append(f"{name}: bottom row is empty (sprites must be grounded)")
            if not name.startswith(NO_TEAM_OK) and not any(c in (24, 25, 26) for r in px for c in r):
                errors.append(f"{name}: no team-colour pixels (p q r)")
            sprites.append((name, w, h, px))
            continue
        errors.append(f"line {i}: unexpected {line!r}")
    return sprites, errors


def main():
    path, out = sys.argv[1], sys.argv[2]
    scale = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    pal = palette()
    sprites, errors = parse(path)
    for e in errors:
        print("ERROR", e)
    cell = max([max(w, h) for _, w, h, _ in sprites] + [8]) + 4
    cols = 8
    rows = (len(sprites) + cols - 1) // cols
    W, H = cols * cell, max(rows, 1) * cell
    img = [[pal[3] if (x // 4 + y // 4) % 2 else pal[4] for x in range(W)] for y in range(H)]
    for k, (name, w, h, px) in enumerate(sprites):
        ox, oy = (k % cols) * cell + 2, (k // cols) * cell + 2 + (cell - 4 - h)
        for y in range(h):
            for x in range(w):
                if px[y][x]:
                    img[oy + y][ox + x] = pal[px[y][x]]
    ppm = out + ".ppm"
    with open(ppm, "wb") as f:
        f.write(b"P6 %d %d 255\n" % (W * scale, H * scale))
        for row in img:
            line = b"".join(bytes(c) * scale for c in row)
            for _ in range(scale):
                f.write(line)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", ppm, out], check=True)
    os.remove(ppm)
    print("sprites, left to right, top to bottom:", " ".join(n for n, *_ in sprites))
    print(f"{len(sprites)} sprites, {len(errors)} errors -> {out}")


if __name__ == "__main__":
    main()
