#!/bin/sh
# Check the JavaScript port against the Rust build: the same long event scripts (clicks, keys,
# wheel, feedback, pauses, eight seeds each) replayed on both, comparing every checkpoint's frame,
# scaled presentations (1x, 2x, 3x), cursor, sounds, feedback notes and state line.
set -e
cd "$(dirname "$0")"
python3 -I ../build.py > /dev/null
cargo build --release --quiet
mkdir -p out
status=0
for s in 1 2 3; do
  python3 -I gen_script.py $s out/script$s.txt > /dev/null
  ./target/release/worldspan-parity out/script$s.txt > out/rust$s.txt
  node replay.js out/script$s.txt > out/js$s.txt
  if cmp -s out/rust$s.txt out/js$s.txt; then
    echo "script $s: $(wc -l < out/rust$s.txt) checkpoints identical"
  else
    echo "script $s: DIFFERS (see out/rust$s.txt and out/js$s.txt)"; status=1
  fi
done
exit $status
