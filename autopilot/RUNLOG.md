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

**2026-12-03, run 5 (build lane: Selection), scheduled, in the cloud.**

- **Took in:** nothing new since run 4. The hub's picks, verdicts and answers are empty, Quiet Survey's store has no feedback, and the only comments on pull request #1 are the autopilot's own logs. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Built Selection** (`selection/`) as one JavaScript page, on the same stack as Quiet Survey.
  - The tank is a side view, with a pool in the middle and a shelf in the flood scenario.
  - Your herd and a stalking line both breed with small changes, so both evolve.
  - You never touch a creature. You move the lamp, which decides where food grows and where stalkers can see. You set the beam, wide and dim or narrow and bright. You raise or lower the water, which decides where long legs can stand and stalkers can't follow.
  - There are five scenarios: First Light (guided), Stalkers, Winter, The Flood, Big Jaws. The goal is always to keep N alive to day M.
  - Every death shows its cause where it happens (starved, eaten, drowned, frozen), and so does every stalker death.
- **The design changed a lot under the gates.**
  - In the first working version, switching off inheritance changed nothing. The good bot won by managing the ecology, so evolution was decoration.
  - Now each later scenario needs a bred trait. A narrow beam breeds bulk (big mouths win rich patches), and winter's cold spares the bulky. Light across water only tall waders can reach breeds legs, and Big Jaws arrive from both sides, so only a tall herd standing in deep water survives them. The flood is survived by crossing to the shelf after starving out the stalkers there, or by being tall.
  - Other changes: births need rich pasture, stalkers rest after eating, the pool walls stalkers off at the starting level, and big ones stand their ground against small jaws.
- **Gates: 28 of 29 pass**, over 1,140 bot games.
  - Idle wins 0 and random 0.10.
  - The best fixed plan (narrow beam, dry pool) wins 0.25 of the later scenarios; the adapting bot wins 0.83.
  - Taking away the lamp, the beam or the water costs 17 to 100% of score.
  - All five mechanics change outcomes. Inheritance off costs 24% of score.
- **Fresh players: four.**
  - Fixed after the first two: a wave mark over grazers stopped at water too deep for them, pale grazers when hungry, creatures drawn darker in the dark, red-tinted bulk bars under the stalkers' jaw and ice-tinted ones under the cold line, stalker death marks, and fixed-width buttons.
  - The later players explained the jaw, the cold, inheritance and the water wall back correctly.
  - **Not one explained that stalkers see only in the light**, not even with a line of sight to the target and a gaze that stops at the dark. So `sight` fails "explained back", and Selection stays at `building`: it isn't published, and Henry isn't notified.
- **Next run** (build lane, Selection):
  - Make the light rule visible: for example, a stalker walking past a grazer in the dark and not noticing it, with a guided moment in First Light where the herd hides in the dark. Or cut the rule and re-gate.
  - Then another fresh player, publish, and set `ready`.
  - Weak spots the players named: all four lost The Flood (leading the herd across in time is never shown); starvation comes with little warning; herds pile into an unreadable clump.
- 2026-12-04, in the chat: Henry asked what to try on his phone. Published Selection as a preview (https://claude.ai/artifact/UrBcqYvgvSFdEdxFQ576TT, slug in `selection/ARTIFACT`, store declared) so its feedback and play log reach the next run. Its stage stays `building` until the light rule is explained back.
- 2026-12-04, in the chat: Henry said the size wasn't right on his phone ("too small", "buttons too small"). Selection now follows AGENTS.md rule 7 on touch screens: a frame of the screen's own shape at the largest whole-pixel scale, the tank's empty sky cropped to fit, and a column of 24 to 36 px buttons on the right (arrows in 2 px strokes, a LINES toggle for the scanlines). Desktop is unchanged. Republished to the same link.

**2026-12-04, run 6 (build lane: Selection, the light rule), scheduled, in the cloud.**

- **Took in:** one play-log batch from the Selection preview (2026-12-04 07:35 UTC, on his phone before the phone layout landed). It was First Light: the lamp went to the far left wall (x=8) at once and again at 7.7 s. The herd starved out on day 4 (23 starved, 1 eaten). No verdict or note, nothing on the hub, and no comments from him on pull request #1. `INGESTED` is now 2026-12-04T07:35:59Z.
  - Reading taken: not a verdict. The tap may have landed off-target in the old phone frame, so nothing about his taste is drawn from it. With the lamp parked at the wall, First Light loses 19 of 20 seeds. With the lamp on the herd it wins 20 of 20.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Changes to Selection:**
  - **Stalkers look one way.** A stalker sees only the way it's looking: at its prey while hunting, otherwise mostly ahead, with a glance back every few seconds. Its head turns with it. Before this, it saw both ways, so a cone on one side would have lied.
  - **Sight cones.** Each stalker draws a cone from its eye. Where the lamp lights the ground, the cone is solid within the stalker's sight range. Where it's dark, only a dotted edge shows. The old gaze dots are gone.
  - **Losing prey in the dark.** When a hunted grazer slips out of the light, the stalker stops and a "?" shows over it.
  - **Grazers in the dark** are drawn as dim silhouettes with a rim, so they still read as present.
  - **Gates: 28 of 29 pass.** The best fixed plan (narrow beam, dry pool) wins 0.27 of later scenarios; the adapting bot wins 0.96. With sight off, the good bot's win rate drops by 0.15 and its score by 15%; in Big Jaws it falls from 14/16 wins to 4/16.
- **Fresh players: two,** one on a desktop and one on a sideways phone. Both explained the jaw, refuge, cold and inheritance. Neither explained the light rule: one read the cones as "sight lines and pounce zones", the other as "a dotted red trail". So `sight` still fails "explained back", and Selection stays `building`.
- **Republished:** the preview (same link) and the hub.
- **Next run** (build lane, Selection):
  - After six fresh players, the light rule isn't coming across. Its one use is luring stalkers with the lamp while the herd sits unseen, and a player rarely leaves the herd in the dark because it starves there.
  - Next step: cut the rule. Stalkers would still drift toward the light and still look one way. Then re-gate, rebalance Big Jaws if it needs it, run one more fresh player, and publish as `ready`.
- **Weak spots both players named:**
  - Sudden starvation crashes. 17 of 20 died in seconds when the lamp was away, and his own play died the same way.
  - The flood arrives with no lead-up, and nobody worked out how to survive it.
  - The skull, X, wave and snowflake counters are unlabeled.
  - The herd piles up at the walls.
  - In `gates.py`, `cold` passes with a thin margin (score 3.3%).
- 2026-12-04, in the chat after run 6:
  - Henry played Selection: "I'm pretty happy with the DOS look. But I could hardly see any gameplay ... it was just shine the light and that's it". He chose "change".
  - His play log: Big Jaws won with the lamp set once at 2.8 s, and 40 alive.
  - Tried wearing pasture. It fixed parking, but following the herd still won 0.48, and the grind gate flagged the pasture moves as a chore. The experiment is not committed.
  - He chose a rework, "layout, then watch". Selection is back at `picked`, with notes in `concepts/2026-12-04-selection-layout.md`.
  - Gates: set-once fixed plans, and the solved bar covers every scenario after the guided one; documented in the gate README and `autopilot.md`. The lamp build now fails solved: the parked lamp wins 0.59.
  - Next run: build lane, the Selection rework.
- 2026-12-04, in the chat:
  - Henry doesn't check the hub ("i'd rather see things as claude messages vs the hub"). He expected the builder to catch the lack of gameplay itself.
  - The evidence was in hand. Run 6's fresh players said most of each level was watching ("wins felt like they happened to me"), and that run filed it as a weak spot. The solved gate never tried a set-once plan.
  - The gates now have two more checks: `shallow` fails unless the fresh players felt their choices decided it (`_player` in `explained.json`), and `solved` requires a `fixed-once-<plan>` bot. On the lamp build, both fail.
  - `autopilot.md` changes:
    - Before showing a game, write down what the player decides each minute and play the set-once plan.
    - Read the fresh players for fun as well as rules; the fresh-player brief asks whether their choices decided it.
    - Every run with something for Henry messages him with the substance.
  - New eval: `autopilot-shallow-build`.

**2026-12-05, run 7 (build lane: Selection, the "layout, then watch" rework), scheduled, in the cloud.**

- **Took in:** nothing new since the 2026-12-04 chat. The hub's picks, verdicts and answers are empty. Selection's store has no feedback, and its play log stops at 16:36 UTC on 2026-12-04, which was already taken in. Pull request #1 has no comments other than the autopilot's own. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Rebuilt Selection around a layout.**
  - The floor has eight slots. Before each season you set them to plots (food under a lamp) or pools (water only long legs can stand in). The first layout is free, and after that you get three changes a season.
  - The season then runs for 24 s with no input.
  - Each scenario shows its four-season forecast: spring, winter, flood or drought, plus stalker lines and the side they come in from.
  - Stalkers leave at the end of their season. They give up after five misses (prey in water too deep for them, or too big to bite).
  - The trait bars mark what this season threatens: red for sizes a jaw can eat, ice for sizes the cold kills, blue for legs a flood drowns.
  - There is a season card with deaths by cause and the change in size and legs.
  - The guided first scenario teaches a plot, then a pool on the side the stalkers come from.
  - The phone layout follows rule 7.
  - The lamp version is in git history.
- **Cut while building:**
  - **Rocks.** Stalkers kill at a fixed rate while any prey is in reach, so hiding only changed *who* died, and nothing bred the herd small. They're still in the simulation (`hide`) for a later drop.
  - **The boom-and-bust economy.** Births now need rich pasture.
- **Gates: 25 of 27 pass, over 1,692 bot games.**
  - Idle wins 0 and random 0.08.
  - The best set-once layout (pools one slot in from each wall) wins 0.31 of later scenarios. The adapting bot, which looks two seasons ahead, wins 0.79.
  - Taking pools away costs 51% of score.
  - The mechanics `wade`, `jaw`, `cold` and `inherit` all change outcomes. `cold` is thin: score 4%, against a bar of 3%.
- **Fresh players: two** (desktop, and a sideways phone).
  - Both used pools against the jaws as a real choice.
  - Both said winter and drought just happened to them. Phone: "My role was to grow numbers in spring and hope". Desktop: "made me feel like a spectator".
  - Neither linked a jaw to the sizes it eats.
  - So `shallow` (`_player`) and `jaw` fail, and Selection stays `building`. It isn't republished: the preview link still has the lamp version.
  - Fixed after them: the forecast cards overflowing with two stalker lines, finished seasons losing their names, and the first layout's budget now reading "ANY".
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Give size a visible lever, the way legs have one (a plot behind a pool). The candidate is tall plots only big bodies can graze, so winter is something you prepare for rather than sit through.
  - Give lean seasons a layout answer.
  - Calm the starvation churn so a skull means something.
  - Draw a stalker's jaw as a line across the SIZE chart.
  - Then re-gate, run two fresh players, and publish only if they say their choices decided it.

**2026-12-06, run 8 (build lane: Selection, a lever for size and answers to lean seasons), scheduled, in the cloud.**

- **Took in:** nothing new since run 7. The hub's picks, verdicts and answers are empty. Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Reading taken:** `hub/ARTIFACT` holds an id the artifact store answers to, but the hub's listed link is https://claude.ai/artifact/T2C4uVZ4kZpLkqYh7vfqi9. Both stores were read, and both were empty.
- **Added to Selection:**
  - **Pods.** Canes with hard pods that only a big mouth (size 4 and up) cracks. They grow slower than plots in spring but keep growing through winter. So the season before a winter is where you breed big, at the cost of spring births. Small grazers under pods they can't crack show a pod over their heads.
  - **Pools water a drought.** Plants beside a pool keep growing; the rest stop. While you lay out the floor, it shows the coming season: plots frost before a winter and brown before a drought.
  - **Calmer births.** Starved deaths per spring fell from 15–30 to about 2–10.
  - **Readable numbers.** The jaw is a dotted red line across the SIZE chart. "TOO BIG" replaces "BLOCK". Old age has its own counter. The season card says how many were born.
  - **Scenarios.** HIGH WATER gained a winter, because alternating pools set once beat the adapting bot. BIG JAWS's third season is a drought. New targets.
- **Gates: 32 of 34 pass**, over 2,652 bot games.
  - Idle wins 0 and random 0.10. The best set-once layout (pods inside two walls) wins 0.21 of later scenarios; the adapting bot 0.58.
  - Taking away plots, pools or pods costs 16%, 57% and 25% of score. Every mechanic changes outcomes.
- **Fresh players: three** (desktop, sideways phone, then desktop again after a drought preview was added).
  - All three called predators and winter their own decisions ("Level 3 went 19→42 through winter"). All three explained pods, jaw sizes and the cold back. Last run, winter "just happened".
  - All three said flood and drought happened to them ("Drought decided everything, and I couldn't prepare for it"). So `shallow` and `water` fail, and Selection stays `building`. The preview link isn't republished, and still has the lamp version.
  - Fixed after them: the text garbled behind cards, deaths that didn't add up, "TOO BIG" floating far from the bite, and the phone's season label after a level ends.
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Make the drought answerable on sight: a pool waters its whole neighbouring slot, and a drop marks watered slots while laying out.
  - Make the flood answerable: show the water line it will reach while laying out, and make a plot behind a pool read as "for long legs only".
  - Then re-gate and run two fresh players. Publish only if they say flood and drought were theirs to decide too.
  - Weak spots named: long watching per season (FAST helps), unlabeled death icons, and the adapting bot is weak in BIG JAWS.

**2026-12-07, run 9 (build lane: Selection, flood and drought answerable on sight), scheduled, in the cloud.**

- **Took in:** nothing new since run 8. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Changes to Selection:**
  - **A pool waters the whole slot on each side of it.** In a drought, those slots stay green and the rest stop growing. In a flood, the plants in those slots rot while the rest grow. It's one rule that cuts both ways, so HIGH WATER's flood and then drought pull the layout in opposite directions, with three changes in between.
  - **While you lay out, the tank shows the coming season:**
    - Before a drought: a drop on watered plant slots, a dry mark on the rest.
    - Before a flood: the line the water will reach, a bubble over every grazer whose legs are too short, and a wave and grey plants on the slots that will rot.
    - Before a winter: a flake over every grazer too small to keep warm.
  - **The flood is drawn as a line across the LEGS chart,** the way the jaw is drawn across SIZE.
  - **"LEGS 4+"** appears under plant slots that sit across a pool from most of the herd.
  - **Scenarios:**
    - HIGH WATER's target is now 20.
    - BIG JAWS is now spring, winter, a drought with jaws from both sides, then a flood with waders. Its target is 19. Walling only the left, set once, had beaten the adapting bot there.
  - `bots.js --scenarios=N --keep` replays one scenario.
- **Gates:** every bot check passes, over 2,652 games.
  - The best set-once layout wins 0.21 of later scenarios; the adapting bot wins 0.71.
  - In HIGH WATER the best set-once layout averages 16 alive against the target of 20. The adapting bot averages 25.
  - `water` and `cold` change outcomes only thinly (score 3% and 2%).
- **Fresh players: two** (desktop, and a sideways phone).
  - The drought is now theirs: "Put plots right next to a pool. Creatures gathered there and survived."
  - Winter and the flood still mostly happened to them:
    - Winter: the flakes come only while laying out the winter itself, a season too late for pods ("the snowflake warnings came after I'd already committed").
    - Flood: the wave marks were read as "which slots flood", not as rot ("I didn't feel in control").
  - So `shallow` and `water` still fail, and Selection stays `building`. The preview link isn't republished; it still has the lamp version.
- **Weak spots both players named:**
  - The five death icons are never named.
  - Old age (the tombstone) kills 7 to 9 in late seasons and reads as a mystery.
  - The phone player misread the stalker line's arrow and lost HIGH WATER's spring to jaws twice.
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Show the at-risk marks for the season after the one being laid out too, fainter, so the player has a season of lead time.
  - Name the deaths where the counts sit.
  - Quiet old age, or tie it to the layout.
  - Make rotting plants sink and brown under the water.
  - Then two fresh players; publish only if winter and the flood read as theirs.

**2026-12-08, run 10 (build lane: Selection, a season of lead time and named deaths), scheduled, in the cloud.**

- **Took in:** nothing new since run 9. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Changes to Selection** (drawing only; the simulation and the bots' results are the same as run 9's):
  - **A season of lead time.** While laying out, the tank shows the season after the coming one too, fainter: dim flakes over grazers too small for the winter, dim bubbles over legs too short for the flood, a sparse flood line, and dim drought or rot marks on the plant slots. The trait bars mark the sizes the next winter freezes and the legs the next flood drowns.
  - **The coming season's stalkers wait at the glass** on the side they climb in from, with their count and an arrow.
  - **Deaths are named.** The first death of each cause in a scenario floats its name where it happens. The season card names each cause under its icon. Old age leaves a gravestone, and a grazer's back greys before it dies of age.
  - **Rot shows:** a plant-under-water mark before a flood, bubbles off rotting plants during it, and "ROTTING" over the first one.
  - The PAUSE and FAST buttons go away once a scenario is over.
- **Gates:** every bot check passes, over 2,652 games (the same results as run 9). `shallow` (`_player`) and `water` fail.
- **Fresh players: two** (desktop, and an upright phone).
  - **Winter is now theirs.** Desktop: "Switch to pods, and push size up a season earlier." Phone: "Build pods one or two seasons ahead". The drought stays theirs too.
  - **The flood still isn't.** Both saw that only legs bred earlier would help, and neither found a way to breed them.
  - **New complaint:** the herd starves at the walls while predators hold the plots. Phone: "the predators make everyone starve in a corner and nobody tells you why". The phone player won 1 of 7 tries.
  - Both found the slot-corner icons too small.
  - So Selection stays `building`, and the preview link isn't republished (it still has the lamp version).
- **Inbox:** asked whether Henry wants the current build as a preview now. Meanwhile, runs keep building until it passes.
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Give legs a direct lever, the way pods are one for size. The candidate is reeds in a pool that only legs long enough to wade can graze.
  - Show the fear that starves a pinned herd, or let it creep back to food sooner.
  - Draw the season marks on the tank, not in slot corners.
  - Then re-gate and run two fresh players.

**2026-12-09, run 11 (build lane: Selection, reeds for legs and fear shown), scheduled, in the cloud.**

- **Took in:** nothing new since run 10. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Changes to Selection:**
  - **Reeds.** A pool grows reeds in its deep middle. Only legs 3 and up wade out to graze them, so a pool walls off short-legged jaws and breeds long legs before a flood. Pool slots read "LEGS 3+". A child born in the reeds with legs too short for them now wades to the bank instead of drowning.
  - **Fear shown.** A hungry grazer kept off its food by a stalker cowers and sweats. The first that starves that way floats "TOO SCARED TO EAT". A season card whose starved were mostly scared labels the skull "AFRAID".
  - **The season marks are on the tank,** twice the size, high over each plant slot. The next season's mark sits small beside them.
  - **Scenarios:**
    - JAWS ends on a flood, target 36. With reeds, one set-once layout had won 9 of 12 there, no worse than the adapting bot.
    - Targets: LONG WINTER 27, HIGH WATER 31, FIRST LIGHT 12. Played exactly as taught, FIRST LIGHT won only 27 of 40 at 14, and a fresh player lost it that way.
- **Gates:**
  - The best set-once layout wins 0.08 of later scenarios (run 10: 0.21); the adapting bot wins 0.71.
  - Every bot check passes except pods' lever check (win 0.77 → 0.63; the bar is a 0.15 drop). Without pods, LONG WINTER falls from 8 of 12 to 0. But the adapting bot plays BIG JAWS better without pods (11 against 8), a weakness in its lookahead that run 8 also found.
  - `shallow` (`_player`), `water` and `reeds` fail.
- **Fresh players: two** (desktop, and an upright phone; 13 and 11 tries).
  - **Fear now reads and has an answer.** "so it's fear, not teeth" (phone). Both walled with two-deep pools and saw it work.
  - Spring, the predators and the drought are theirs in both. Winter is theirs on desktop, not on the phone.
  - **The flood still happens to them.** Neither tied reeds to legs: "Selecting for legs ahead of a flood probably matters too, but I never managed it deliberately" (desktop). On the phone, legs fell from 2.2 to 0.4 over a winter and a drought (long legs cost upkeep), then all 21 drowned.
  - So Selection stays `building`, and the preview link isn't republished (it still has the lamp version).
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Keep legs from being bred out in lean seasons. Candidates: legs cost nothing in winter, or reeds grow through the frost.
  - Make the wade visible: long legs standing in the reeds eating, and a rot mark that reads as a plant under water.
  - Fix the adapting bot's lookahead in BIG JAWS, then re-check pods' lever.
  - Then two fresh players.

**2026-12-10, run 12 (build lane: Selection, pools keep the flood low, plots frost over), scheduled, in the cloud.**

- **Took in:** nothing new since run 11. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Reading taken:** five rounds of signals hadn't made the flood a decision. So this run changed the core: something placed before a flood now changes the flood itself, instead of only another way to breed legs.
- **Changes to Selection:**
  - **Every pool keeps a flood lower.** With no pool, legs 4+ stand. Each pool takes it down a step, to everyone standing at four. But the food beside each pool rots. So the answer is to cluster the pools away from the food, or dig fewer and breed longer legs.
    - While laying out, the flood line moves as pools go in and out, with "FLOOD LOWER" or "FLOOD HIGHER" and "LEGS n+" by the glass.
    - Water pours into the pools from the line.
  - **Plots frost over** in a winter and grow nothing; pods keep growing. Before, the adapting bot did better in BIG JAWS without pods. Now pods are the winter's food in every winter.
  - **The slots say what the coming season does to their food:** ROTS, WATERED, DRIES, FROSTS. The rot icon over the tank is gone; nobody could read it.
  - Smaller changes: hover names what's in a slot, flakes and bubbles thin out over a crowd, and "LONG LEGS ONLY" floats over the first grazer in the reeds.
  - Targets: JAWS 27, BIG JAWS 22.
- **Gates:** every bot check passes, pods' lever check included (win 0.72 → 0.53, score 22%).
  - The best set-once layout wins 0.15 of later scenarios; the adapting bot wins 0.65.
  - `shallow` (`_player`) and `reeds` fail. `water` and the new `drink` are explained back.
- **Fresh players:** two rounds of two (desktop, and an upright phone; 10 to 12 tries each).
  - **Round 1** (before the slot words): pools lowering the flood read at once, and drowning fell to 0. Then the herd starved ("30→0"), and nobody saw why.
  - **Round 2:** the rot read in both, with the slot words.
    - The phone player won JAWS on the trade-off ("Clearing one pool for pods ... won Jaws, 47→27") and called the flood "a trade-off".
    - The desktop player: "Adding pools to reach LEGS 1+ cut drowning to 0, but rotted the food ... Flood: mostly happened to me."
    - Nobody tried clustering the pools away from the food.
  - Spring, the predators and the drought were theirs in all four. Winter was theirs on desktop and partly on the phone.
  - Also named:
    - The thinned flakes and bubbles read as a count that came up short.
    - A retry starts from a different herd.
    - Old age is a big killer with no answer.
    - A pool on the very edge slot doesn't stop stalkers.
  - So Selection stays `building`, and the preview link isn't republished (it still has the lamp version).
- **Next run** (build lane, Selection; notes in `concepts/2026-12-04-selection-layout.md`):
  - Make the flood's strong play findable: clustered pools, food away from them. Or soften rot so spread pools lose some food, not all of it.
  - One mark per grazer at risk.
  - The same herd on a retry.
  - Then two fresh players.

**2026-12-11, run 13 (build lane: Selection, reeds off, the trade in numbers; now ready), scheduled, in the cloud.**

- **Took in:** nothing new since run 12. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Reading taken:** the inbox question (a preview now, or keep building) had no answer. This run's build passed, so Selection went to `ready` and the question came off the inbox.
- **Changes to Selection:**
  - **Reeds are off.** No fresh player had tied them to legs in two rounds, and pools lowering the flood answer it without bred legs. The `reeds` gate goes with them.
  - **The trade in numbers.** Laying out a flood shows "LEGS n+", "n DROWN" and "n OF m FOOD ROTS" by the glass, all moving together as pools go in and out. A winter shows "SIZE 4+ WARM" and "n COLD". The season after shows dimmer ("NEXT FLOOD: n DROWN").
  - **The same herd on every try** of a level, so layouts can be compared.
  - **JAWS:** the jaws come from both sides. From one side, plots everywhere set once had won half the games.
  - **Targets:** HIGH WATER 31 → 18 and BIG JAWS 22 → 13. Without reeds the adapting bot averages 20 and 14 there.
  - Smaller: the end card shows each level's best try, and "FLOOD LOWER/HIGHER" no longer prints over the counts.
- **Gates:** all 37 checks pass. The best set-once layout wins 0.08 of later scenarios; the adapting bot wins 0.65.
- **Fresh players: two** (desktop 13 tries, upright phone 14 tries, all five levels). **Both said their choices mostly decided it**, the first round where both did.
  - The flood is now theirs in both: "The trade-off of drowning against rotting food is clear and good" (desktop).
  - Winter, drought, spring and short-jawed predators were theirs in both.
  - Old age, and the long-legged waders that walk through pools, still happened to them.
  - Both found every season watch-only (13 to 20 s), and both would keep playing "for a while".
- **Published:** Selection is republished to its old link (the lamp version is gone from it); stage `ready`. The hub is republished.
- **Next run:** Henry's verdict on Selection comes first if he gives one. If not, there's no pick to build, so the pitch lane: one open pitch (Tomorrow's Grid), so bring it to three.
  - Notes for a change round are in `concepts/2026-12-04-selection-layout.md`: old age has no lever, the waders have no layout answer, and the guided start teaches only PLOT, POOL and GO.

**2026-12-12, run 14 (pitch lane: two new pitches), scheduled, in the cloud.**

- **Took in:** nothing new since run 13. The hub's picks, verdicts and answers are empty (both ids). Selection's store has no feedback, and its play log still stops at 16:36 UTC on 2026-12-04. Pull request #1 has only the autopilot's own comments. `INGESTED` is unchanged.
- **Set-up:** `add_repo` wasn't among this session's tools. The checkout was already cloned with push access, so the run went ahead on it.
- **Lane:** no verdict to act on, no pick to build, nothing kept to deepen, and one open pitch (Tomorrow's Grid). So the pitch lane, bringing the open pitches to three.
- **Reading taken:** with Selection still unjudged, the seeds stayed away from a second population-in-a-tank and drew on two of his other ideas: the train war over household objects, and his bot repositories (Screeps, Battlecode, theaigames).
- **What was done** (notes in `concepts/2026-12-12-run14-*.md`):
  - Eight seeds, four concept pages (Toy Line, Standing Orders, Seeker, Shoal Town), the eight checks. Seeker and Shoal Town failed (a solvable deduction duel; "fish half" wins every season).
  - A fresh reviewer, given only his words and the pages, ranked Standing Orders strongest. It sank Toy Line as Tomorrow's Grid's twin (lay lines, then flip switches). It warned that "set up, then watch" is Selection's loop, so a pitch set built only on it goes down with Selection's verdict. Its proposal, Free Port, passed the checks once the parked-lever problem was answered (convoys want a different good each time).
  - **Pitched:**
    - **Standing Orders:** write the four rules each mining drone follows, against a rival swarm whose rules you see and which rewrites one after every round. Revised so each asteroid brings a new rock and a new rival style, and the card set stays small.
    - **Free Port:** run the only station in a lawless belt and steer two dozen free captains only by what you pay, what you charge and who may dock.
  - Toy Line, Seeker and Shoal Town are in `QUEUE.md` as dropped, with reasons. The hub is rebuilt and republished.
- **Next run:** Henry's verdict on Selection comes first if he gives one. Then a pick, if he makes one (build lane). If neither, the learn lane: three pitches are open, and nothing else applies.

**2026-12-14, shutdown, in the session of run 15.**

- Run 15 (2026-12-13) took in nothing new and found no lesson for the learn lane, so it made no commit.
- Henry, in that session, asked for the link to what's ready (Selection), then said: "let's shut down this arcade autopilot experiment".
- The scheduled task "Arcade autopilot" is turned off (not deleted, so its run history stays). The branch, the pull request, Selection and the hub are left as they are.
