# A long, varied event script: clicks everywhere (edges and off the field too), the tower,
# the buttons, wheel, keys, every feedback path with awkward text, pauses and long waits.
import random, sys
rng = random.Random(int(sys.argv[1]))
L = []
def check(): L.append('check')
tower = [160, 184]
for seed in [11, 1, 0, 0xFFFFFFFF, 0xA5A5, 123456789, rng.getrandbits(32), rng.getrandbits(32)]:
    L.append(f'seed {seed}'); tower = [160, 184]
    check()
    for step in range(260):
        r = rng.random()
        if r < 0.22:
            x = rng.choice([rng.randint(-40, 680), rng.randint(0, 20), rng.randint(620, 660)])
            y = rng.choice([rng.randint(-40, 400), rng.randint(0, 25), rng.randint(340, 380)])
            L += [f'move {x} {y}', f'down 0 {x} {y}', f'up 0 {x} {y}']
            tower = [min(max(x, 11), 628), min(max(y, 16), 353)]
        elif r < 0.32:
            x, y = tower[0] + rng.randint(-11, 10), tower[1] + rng.randint(-16, 6)
            L += [f'move {x} {y}', f'down 0 {x} {y}', f'up 0 {x} {y}']
        elif r < 0.40:
            x, y = tower[0] + rng.randint(-12, 12), tower[1] + rng.randint(-18, 8)
            L.append(f'move {x} {y}')
        elif r < 0.46:
            L.append(f'wheel {rng.choice([-3, -1, 0, 1, 2])}')
        elif r < 0.52:
            L.append(f'char {ord(rng.choice("qQ x"))}')
        elif r < 0.55:
            bx = rng.choice([598, 618]); L += [f'move {bx+rng.randint(-1,18)} {4+rng.randint(-1,18)}', f'down {rng.choice([0,0,2])} {bx+5} 9']
        elif r < 0.58:
            L.append(f'key {rng.choice([9, 16, 3, 1, 17])} {rng.randint(0,1)}')
        elif r < 0.64:
            # a feedback round
            L.append('key 16 0'); check()
            path = rng.random()
            if path < 0.3:
                L.append(f'char {ord(rng.choice("kcdKCD"))}')
            elif path < 0.5:
                i = rng.randint(0, 4); bx = 150 + 8 + i * 66
                L.append(f'down 0 {bx + rng.randint(0,59)} {150 + 28 + rng.randint(0,19)}')
            else:
                L.append(f'char {ord("n")}'); check()
                text = rng.choice(['slow "disc"', 'back\\slash', 'ünïcode × ok', 'tab\there', 'x' * 320, 'Quick note: 12% (a/b) = ?', ''])
                for c in text: L.append(f'char {ord(c)}')
                L.append('frames 3'); check()
                for _ in range(rng.randint(0, 3)): L.append('key 4 0')
                L.append(rng.choice(['key 2 0', 'key 2 0', 'key 3 0']))
                if rng.random() < 0.3: L.append('key 3 0')
            check()
        elif r < 0.66:
            L.append('pause')
        frames = rng.choice([0, 1, 1, 2, 3, 5, 8, 13, 30, 60, 160])
        if frames: L.append(f'frames {frames}')
        if rng.random() < 0.5: check()
    L.append('frames 200'); check()
open(sys.argv[2], 'w').write('\n'.join(L) + '\n')
print(len(L), 'lines,', L.count('check'), 'checks')
