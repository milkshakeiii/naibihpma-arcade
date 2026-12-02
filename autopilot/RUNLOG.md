# Run log

One entry per autopilot run, newest at the bottom: the date, the lane, the reading taken where Henry couldn't be asked, what was done, and what the next run should pick up. Keep entries short; roll entries older than a month into one summary line each.

---

**2026-12-02, run 1 (set-up and pitch lane), by hand in a chat with Henry.**
- Set up the autopilot: `TASTE.md` and `VERDICTS.md` from his list, his answers of 2026-12-01 and the design notes in the repo; the state files; the gates; the hub; the unattended mode of the game-design skill.
- Pitch lane: eight seeds, four concept pages, checks, and an outside review. The review sank three of the four and proposed Echo Raid, which passed the checks. Pitched Echo Raid and a revised Five Seconds. Notes in `concepts/2026-12-02-run1-*.md`.
- Published the hub: https://claude.ai/artifact/T2C4uVZ4kZpLkqYh7vfqi9 (slug in `hub/ARTIFACT`), with a store for picks, verdicts and answers.
- Next: if he picks one, build lane. If not, the next run adds one pitch (three open is the target), then the learn lane.

**2026-12-02, run 2 (pitch lane), in the same chat.**
- Henry passed on both pitches: "Suggestion 1 was too run of the mill for me and I didn't understand the suggestion 2 description." Recorded in `VERDICTS.md`, and a "what reads as new to him" section in `TASTE.md`.
- New pitch run drawing on his repositories too: eight seeds, four pages, checks, and an outside review that sank all four as written. Pitched Boss Rush (the review's proposal) and a revised Low Tide. Notes in `concepts/2026-12-02-run2-*.md`.
- Next: if he picks one, build lane. If not, add one pitch, aiming at a core action he hasn't played and a plain one-sentence line.

**2026-12-02, run 3 (pitch lane), in the same chat.**
- Henry passed on Boss Rush and Low Tide: "Something seems to be driving you towards very self-contained 'indie gem' ideas. Maybe try something a little more simulation-y or connected to my existing game ideas?" Recorded; `TASTE.md` lists his ideas worth building on; check 6 now treats the first demo as a slice of a simulation that grows.
- Read his public repositories for ideas. Four simulation concepts; the outside review kept two with fixes and proposed a third. Pitched Quiet Survey, Selection and Tomorrow's Grid. Notes in `concepts/2026-12-02-run3-*.md`.
- Next: build whichever he picks. Three pitches are open, so with no pick the next run takes the learn lane, not the pitch lane.
- He picked Quiet Survey and Selection in the chat ("No 1 and 2 look good"). Next run: build lane, Quiet Survey first; the run after: Selection.


**2026-12-02, run 4 (build lane: Quiet Survey), the first scheduled run, in the cloud.**
- Took in: nothing new since run 3. The hub's picks, verdicts and answers are empty, and there are no comments on pull request #1. `INGESTED` is unchanged.
- Set-up: `add_repo` wasn't among this session's tools, but the checkout was already cloned with push access, so the run went ahead on it.
- Built Quiet Survey as one JavaScript page (`quiet-survey/`). It has four shifts of rescue and delivery jobs. Your ring shows how far you can be heard: it swells on a burn or ping and cools after. Hunters go to where they heard you and ping there. Planets and the star cut hearing, and you can see the cut in every ring. The guided first minute holds the world still until the first ping, and that ping is always heard.
- Gates: `gates.py` passes 25 of 25 over 1,100 bot games. Later shifts: the adapting bot wins 0.73 of games, the fixed plan 0.38. Taking a lever away costs 15 to 24 points of win rate.
  - Getting there changed the design: patrolling hunters can now be heard from 100 px; your pings are heard at 150 px, and you hear theirs at 260 px; creep burns are quiet. Planets got bigger, because shadows made no difference until then.
  - `shadow` passes at the bar exactly: its choice shift is 0.10.
- Fresh players: two. The first got afterglow, search and deadlines and only half got shadows; the second explained shadows from the cut rings. Fixed after the first: hunter markers that read as noise, the charted counter (now "+*" where something is charted), a beacon dot that looked like the wreck, Space skipping the retry, the panel edges, and tap wording on phones.
- Readings taken without asking: input is mouse plus keys on a desktop and taps on a phone, with every key also a button. Being caught still lets him move on to the next shift, so a five-minute look isn't blocked.
- Published: https://claude.ai/artifact/MLWdfiG14XpiXs8EYcCeq4 (stage `ready`). The hub is republished.
- Weak spots for his verdict to settle: cruise legs of 15 to 25 seconds of watching; small 9x9 ships; the good bot wins only half of LONG HAUL.
- Next: build Selection (the build lane). Quiet Survey waits for his verdict.
- Later the same day, in the chat: Henry dropped Quiet Survey ("I just flanked through everything", "a very trivial movement game"). Recorded in `VERDICTS.md` and `TASTE.md`. The solved gate now tries every simple plan, and its tests and README are updated; on the new check, Quiet Survey's traces fail. He confirmed Selection ("more like what I like making"). Next: build Selection, with a `fixed-<plan>` bot for every simple plan.
