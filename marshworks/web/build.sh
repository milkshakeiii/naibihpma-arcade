#!/bin/sh
# Build Marshworks to WebAssembly into www/. The soundtrack is The Enchanted Forest of Naibihpma
# (tracks 26 to 31 of Many Worlds), as for Naibihpma Hold:
#   ./build.sh                        the game; music copied from ../../hold/web/www/assets/music if there
#   ./build.sh path/to/remasters.zip  extract the album from the zip with ffmpeg
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/marshworks_web.wasm www/
mkdir -p www/assets/music
if [ -n "$1" ]; then
  python3 -I - "$1" www/assets/music <<'PY'
import subprocess, sys, zipfile
src, out = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(src) as z:
    for k, num in enumerate(range(26, 32), start=1):
        name = next(n for n in z.namelist() if f" - {num} " in n)
        dest = f"{out}/forest-{k}.m4a"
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
elif [ -d ../../hold/web/www/assets/music ] && [ ! -f www/assets/music/forest-1.m4a ]; then
  cp ../../hold/web/www/assets/music/forest-*.m4a www/assets/music/ 2>/dev/null || true
fi
ls -l www/marshworks_web.wasm
