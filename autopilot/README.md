# Autopilot

**Shut down on 2026-12-14.** Henry: "let's shut down this arcade autopilot experiment". The scheduled task "Arcade autopilot" is turned off, and no runs follow. What's below describes how it worked.

An AI that designs, builds and tests small games for Henry to play, so that he plays games he didn't design. It runs as a scheduled task, one run a night, and does one job per run. Henry's side is Claude's messages: each run notifies him with what it has for him, and he answers in that session. "i don't really check the hub, i'd rather see things as claude messages vs the hub" (2026-12-04). The hub page stays as a store for picks and verdicts and an index of games.

It runs in the cloud as the scheduled task "Arcade autopilot", nightly at 2:44 AM Eastern, on the branch `autopilot`, with one pull request ("Autopilot") kept open. If a run can't reach the hub's store, Henry can leave picks and verdicts as comments on that pull request instead.

The procedure is the unattended mode of the game-design skill: [`.claude/skills/game-design/references/autopilot.md`](../.claude/skills/game-design/references/autopilot.md).

## Files

| File | What it holds | Who changes it |
|---|---|---|
| `TASTE.md` | What Henry wants and what makes him stop playing, each line with its source | Runs, only from his words or verdicts |
| `VERDICTS.md` | Every verdict he gives, with his words and the lesson drawn | Runs, append-only |
| `QUEUE.md` | One row per game and its stage; the hub is built from it | Runs |
| `INBOX.md` | Questions for him, each with the assumption used meanwhile | Runs |
| `RUNLOG.md` | One entry per run | Runs |
| `concepts/` | Concept pages and check notes behind each pitch | Runs |
| `gates/` | The five deal-breaker gates over bot traces, and their tests | Runs, when a gate needs to change |
| `hub/` | The hub page (`page.html`), its build script and test, and `ARTIFACT` (the hub's slug) | Runs |
| `kit/` | `store.js`, which a demo page inlines to save feedback and its play log | Runs |
| `INGESTED` | The time of the newest pick, verdict or note already taken in | Runs |

## The hub

`hub/build.py` builds `hub/index.html` from `QUEUE.md` and `INBOX.md`. It's published as a private Claude artifact that keeps a small store:
- `picks/<pitch id>`: `{pick, at}` when Henry presses BUILD THIS
- `verdicts/<auto id>`: `{game, kind: keep | change | drop | note, text, at}`
- `answers/<question id>`: `{text, at}`

Each game is its own artifact with a store too. Its in-game feedback bar writes `feedback/<id>`, and its play log writes `plays/<id>`. Runs read all of them with the artifact store tools (`db_list`), and also read any `feedback.jsonl` a local demo server wrote, and comments on the autopilot's pull requests.

## Rules every run keeps

- Never touch `creature-fitter/`. Henry designs that one himself.
- Never commit music. A demo without music is fine.
- Never mark a game ready until `gates/gates.py` exits 0 on its traces and a fresh player has explained it back.
- Work on a dated branch and open a pull request. Never push to `master` and never force-push.
