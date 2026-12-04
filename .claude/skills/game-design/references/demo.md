# Building a demo Henry can judge

## The bar

He set polish at 4 out of 5: placeholder graphics don't let him judge, and the last gray box was rejected partly for having no immersion. That makes demos more expensive, so build fewer and finish them.

A demo has:
- **His real track as the soundtrack** when the build has his music (on his desktop, from the zip), from the first second of play. Failure never cuts or restarts it, and nothing in play depends on hearing it. A demo without music is fine (Henry, 2026-12-01); autopilot runs in the cloud build without it.
- **Pixel art in the repo's style** (`AGENTS.md`): 400×300, indexed palette at 6-bit precision, crisp 1-pixel dark outlines on foreground sprites against darker, recessed backgrounds, and no alpha blending. The art carries the album's world.
- **Sound effects:** a few quiet synthesized effects, with timbres that suit the album's world.
- **A guided first minute** inside the game, with the core idea showing up in that minute.
- **About five minutes of play,** then an end card.
- **Feedback keys** that save his verdict and notes to a file you can read.
- **Input as he asked:** keyboard-only on 2026-11-26. Show the keys on screen.

## Reuse the stack

Two stacks are proven here. Autopilot runs use the JavaScript one (`references/autopilot.md`, "Building in a run"): `worldspan/web-js/` is one self-contained page that plays on a desktop and a phone and is published as a Claude artifact, with `autopilot/kit/store.js` for feedback and the play log. The Rust and WebAssembly stack below needs the wasm target and, for music, the album zip on Henry's desktop.

Naibihpma Hold (`hold/`) has already solved the platform. Copy from it:

| File | What it gives you |
|---|---|
| `hold/src/fb.rs` | The indexed framebuffer: rectangles, Bresenham lines, outlined shapes, a 5×7 font, and `present()`, which expands to exact N×N blocks with scanlines on the bottom row. |
| `hold/src/art.rs` | The palette at `& 0xFC` precision, sky remapping for night and weather, and sprites authored as text grids or painted in code. |
| `hold/web/src/lib.rs` | WebAssembly exports with no glue library. |
| `hold/web/www/main.js` | Integer scaling on black, the hardware cursor, latched input with held keys, a steady 15 FPS clock, the album as the soundtrack in order, pausing when the tab is hidden, WebAudio effects, and posting feedback. |
| `hold/web/build.sh` | Builds the wasm, and extracts the album's tracks from the zip to AAC with ffmpeg. |
| `hold/src/bin/play.rs` | Replays a script of clicks, keys and waits and writes the screen, for fresh-player tests when no browser can show the page. |

Put each demo in its own top-level folder with the same layout. The existing `.gitignore` already keeps `**/assets/music/` and audio files out of git. Add the demo's `web/www/*.wasm` to it as well. Never commit music.

To serve a demo and collect feedback, use `scripts/demo_server.py` in place of `python -m http.server`:

```bash
python3 -I .claude/skills/game-design/scripts/demo_server.py --dir <demo>/web/www --port 8765 --feedback <demo>/feedback.jsonl
```

Add a matching entry to `.claude/launch.json` so the browser pane can start it.

## Pixel art at polish 4

- Draw sprites as text grids in code, one character per palette index, the way `art.rs` does. That makes them easy for you to edit and review.
- Give each material a short ramp of three or four shades, plus the dark outline. Keep backgrounds darker and lower in contrast than anything the player can touch.
- Use few sprites, each drawn well: the player's thing, two or three kinds of world object, and one landmark that says where you are.
- Animate at 2 to 4 frames on the 15 FPS tick, with no smoothing.
- Look at it at real pixels. Browser screenshots arrive scaled down, so add a small `snap` binary that runs a scripted scene headlessly and writes the framebuffer at 3x as a PPM. Convert it with `ffmpeg -i x.ppm x.png` and read the PNG. `hold/src/bin/snap.rs` is an example. Fix what reads badly before Henry sees it.

## Checks the build needs

- **A scripted player for balance.** Before tuning by feel, write a crude bot that plays the way the guided minute teaches, reacting about every ten seconds, and print the state every 30 seconds over several seeds. `hold/src/bot.rs` and `hold/src/bin/probe.rs` are an example. Aim the demo at a few minutes for a person, which is about half that for the bot. When the numbers look wrong, print the deaths or failures one by one: the cause is usually a single behaviour, not the stats.
- **A debug stepper in the page.** The built-in browser pane often runs hidden, and a hidden page gets no animation frames. Behind `#debug`, expose a function that runs n frames and redraws (`window.hdStep(n)` in `hold/web/www/main.js`), so you and the fresh player can let time pass on purpose.
- **Tests for the lesson.** Play the guided minute in a test with mouse input and again with keys only, so a change can't quietly break it.

## Sound

- **Few and quiet.** Keep effects quieter than the music, and use only as many as needed to confirm actions.
- **Timbres that suit the world:** bright square-wave chirps for the retro-futurist city, soft plucks for the forest, dry clicks and sweeps for the star survey. Describe the choice in plain words in the concept page.
- **Not tuned or timed to the track.** You can't hear whether that worked.
- **The soundtrack keeps playing.** When a track ends while the player is still there, start the album's next one. A level never ends because its track did.

## Show, don't tell

Henry, 2026-11-30, about a lesson line that read "THEY WON'T GO. ONLY BUFO'S SPEAR CAN HURT A SHRIKE, AND ONE AGAINST A PACK MEANS DREAD.":

> "no one expects games to spell everything out in words. They just expect to see fear affect their units and then they figure out how to get around it."

He has seen this in every game Claude has designed for him: rules, causes and advice written out as sentences. Players expect self-explanatory feedback and discovery. The fun is in working out why, so a sentence that says why takes the discovery away.

- **Words are for the goal and the controls:** "WIPE OUT THE THREE PACKS", "← → STEER". Not for rules, causes, reasons or advice.
- **Show each rule as something happening.** Fear is units cowering and running, with a fear mark over them. A blow that doesn't land glances off with a mark (BLOCK). A refusal is a shake of the head with a symbol, not a sentence.
- **Let the player work out the counter.** Show the problem plainly, and let them try things. The game confirms what works by working: the band that's big enough stands, and the pack breaks.
- **One consistent signal per effect,** learned once and seen everywhere: the same icon, colour or animation every time. Numbers are fine where the player needs to compare (a count, a health bar), without a sentence around them.
- **The news and panels name things,** with a symbol and the fewest words that identify them ("SHRIKE PACK", "4"). They don't explain them.
- **Check it:** for every sentence of text in the game, ask what the player would see instead. If something visible can carry it, cut the sentence. The fresh-player test passes only if the player explains the rules from what they saw.

## The guided first minute

Write it as a script before you build it: second by second, what appears, what the player does, and how the game shows it worked.

- **From the first second,** the goal and a progress indicator are on screen.
- **One rule at a time,** set up as a situation that shows it: put the player where the rule bites, and let them see it bite. The game waits for the player, and never runs a timer during teaching.
- **Teach by doing.** A ghost or hint shows the action, the player does it, and the game answers visibly and audibly.
- **Words only for the goal and the controls,** short, on screen in the game's font, such as "← → STEER". No sentences explaining rules or causes (see "Show, don't tell").
- **End the minute in real play,** with the core idea happening.

## Feedback keys

A Feedback button (F) pauses the game and opens a small bar in the framebuffer. Don't use Tab for it, because Tab usually selects things. In the bar:
- **K** keep, **C** change, **D** drop
- **N** starts a typed note, which Enter saves
- **Esc** returns to the game

The end card shows the same choices.

The same bar appears on the end card.

Each entry is a POST to `/feedback` with JSON, which `demo_server.py` appends to the feedback file:

```js
fetch('/feedback', { method: 'POST', body: JSON.stringify({
  kind: 'note',              // keep | change | drop | note
  text: 'too slow to start', // typed text, or ''
  song_time: song.currentTime,
  state: w.mw_state_line ? readStateLine() : ''  // a one-line summary the game can provide
}) });
```

Read the file when he says he's done. His notes carry the song time and the game state, so you can see what was happening when he wrote each one.

## Before handing it over

1. The fresh-player test (SKILL.md, step 7) passes: the agent states the goal and the rules correctly.
2. You've watched the first minute yourself in the browser, at real speed, with sound.
3. Nothing beside the demo needs reading. Give Henry one line: how to start it, and the keys.
