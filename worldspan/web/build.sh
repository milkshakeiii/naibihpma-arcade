#!/bin/sh
# Build Worldspan to WebAssembly into www/. Optionally make the soundtrack:
#   ./build.sh                       the game only (it runs silently)
#   ./build.sh path/to/remasters.zip  plus www/assets/music/<faction>-<n>.m4a: each faction's
#                                     album, from Henry Solberg's Many Worlds, in album order
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/worldspan_web.wasm www/
if [ -n "$1" ]; then
  mkdir -p www/assets/music
  python3 -I - "$1" www/assets/music <<'PY'
import subprocess, sys, zipfile
src, out = sys.argv[1], sys.argv[2]
# The collection's track numbers for each faction's album.
albums = {"electric": range(1, 7), "forms": range(7, 13), "carto": range(13, 20),
          "chron": range(20, 26), "marsh": range(26, 32), "rad": range(32, 38), "lost": range(38, 44)}
with zipfile.ZipFile(src) as z:
    for key, nums in albums.items():
        for k, num in enumerate(nums, start=1):
            name = next(n for n in z.namelist() if f" - {num:02d} " in n)
            dest = f"{out}/{key}-{k}.m4a"
            ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-i", "pipe:0", "-c:a", "aac", "-b:a", "160k", dest],
                                  stdin=subprocess.PIPE)
            with z.open(name) as f:
                while chunk := f.read(1 << 20):
                    ff.stdin.write(chunk)
            ff.stdin.close()
            if ff.wait() != 0:
                sys.exit(f"ffmpeg failed on {name}")
            print(dest, "<-", name.split(" - ")[-1])
PY
fi
ls -l www/worldspan_web.wasm
