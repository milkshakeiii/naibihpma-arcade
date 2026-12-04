# Verdicts

Append-only. One entry per verdict Henry gives, newest at the bottom:
- the date and the game
- keep, change or drop (or a reaction that isn't one of those)
- his words, quoted, with where they were recorded
- the lesson drawn, marked as Claude's reading

A lesson that holds beyond one game also goes into `TASTE.md`, and, if it changes how games are made, into the game-design skill with an eval case.

The entries before 2026-12-02 were collected from the repository's design notes when the autopilot started. They come from games Henry directed himself, so they say what he dislikes more reliably than what he would pick.

---

**2026-11-07. Interstellar Forager, Star Pond, Chuteworks, Mise en Space, the roguelike lab.** Removed.
- His words: not recorded in the repository.
- Lesson: none known. Ask him on the hub why, if it would help a pitch.

**2026-11-08. No Mind Wing, toy 1 and proving-ground round 1.** Kept the feel, reworked the depth.
- His verdict (`nomindwing/ROUNDS.md`, `README.md`): "the feel and AI layering are good. The parts system fails"; toy 1 had "good feel and no depth". Spread-out flak plus extra cores beat everything, whatever its shape.
- Lesson (Claude): in a build game, check early for one build that beats all shapes. Good feel does not carry a game with one answer.

**2026-11-10. No Mind Wing, the match.** Reaction while playing.
- His words (`nomindwing/MATCH.md`): "I'm loving the changes so far. Mostly the better AI. And the slower pace too. Was way too spammy before."
- Lesson (Claude): a smarter opponent and a calmer pace both read as improvements to him.

**2026-11-13. No Mind Wing, commanding.** A correction of Claude's reading of Savage.
- His words (`nomindwing/MATCH.md`): "It's the fact that the units are so smart all you have to give them is suggestions and they figure everything out themselves".
- Lesson (Claude): indirect command works for him when the units are visibly clever.

**2026-11-26. Many Worlds Line, leg 1.** Drop.
- His reasons (game-design skill notes): the time limit made no sense for what felt like a deliberate track-drawing puzzle; the theme didn't match the music; no immersion; the rules were never explained.
- Lesson (Claude): no planning against an unstoppable clock; gray boxes can't be judged; a tutorial must be checked by someone who doesn't know the rules.

**2026-11-27 to 2026-11-30. Naibihpma Hold.** Keep, deepened over several rounds he directed.
- His words, 2026-11-29 (`hold/design/07-stakes-and-signals.md`): "Currently it seems to me like you can just build whatever, and stuff happens, and you win."
- His words (`hold/design/08-counters-and-causes.md`): "I'm also still not noticing why my creatures succeed, it still feels like build city -> win." "Possibly we need enemies that require specific counters."
- His words (`hold/design/09-gorfs-bog.md`): "a simple heuristic like 'steady' shouldn't do very well ideally, unless you put a lot of smarts in there. Maybe it's okay for the first couple scenarios, but not future scenarios."
- His words (`hold/design/10-the-underbrush.md`): "instead of an even kingdom winning, you should need to focus on a counter (rather than simple HAVING a counter in your army)." And: "no rough prototype please, make it the full presentation".
- His words, 2026-11-30 (game-design skill): "no one expects games to spell everything out in words. They just expect to see fear affect their units and then they figure out how to get around it."
- Lesson (Claude): challenge and visible cause and effect come first; a fixed plan must stop working; teach by showing.

**2026-11-28. Many Worlds Line.** Set aside and removed from the repository.

**2026-12-01. The autopilot itself.** Deal-breakers named.
- His answers: he drops a game when he has solved it, when it is grind, when it is too shallow, or when it starts slowly.
- His words: "Another thing that often makes me stop playing is unexplained game mechanics, especially when they additionally feel meaningless."
- His words: "Music less is fine. Being set in an album is a bonus but feel free to interpret them loosely."

**2026-12-02. Echo Raid and Five Seconds (pitches).** Neither picked.
- His words, in the chat that set up the autopilot: "Suggestion 1 was too run of the mill for me and I didn't understand the suggestion 2 description."
- Lesson (Claude): a fresh mechanic on a familiar shell (fly a ship, shoot a fortress) still reads as ordinary to him; the core of a pitch has to be something he hasn't played. A pitch line has to say plainly what you do and what you see. Five Seconds packed in planning, hold, flank, rush and simultaneous play, and it didn't land.
- Acted on (2026-12-02): both set aside; a new pitch run in the same chat, using his repositories as well as his list.

**2026-12-02. Boss Rush and Low Tide (pitches).** Neither picked.
- His words: "Something seems to be driving you towards very self-contained 'indie gem' ideas. Maybe try something a little more simulation-y or connected to my existing game ideas?"
- Lesson (Claude): the skill's limits (a five-minute demo, a day's build, one screen, three rules) were choosing small arcade concepts, and the reviewer's proposals were held to the same limits. His favourites are mostly deep simulations. A pitch can be the first five-minute slice of a simulation that the autopilot grows over months, and it can build on his own ideas (his repositories), as long as it doesn't take over a project he's running himself.
- Acted on (2026-12-02): a third pitch run aimed at simulations connected to his ideas; `TASTE.md` and the skill's checks updated.

**2026-12-02. Run 3's pitches.** Picked Quiet Survey and Selection; not Tomorrow's Grid.
- His words: "No 1 and 2 look good"
- Lesson (Claude): the two he picked build on his own ideas (his astronomy proposal's signature model, his terrarium); the one he passed on only borrowed an album. Building on his ideas lands better than album dressing.
- Acted on (2026-12-02): both set to `picked`; Quiet Survey builds first, then Selection. Tomorrow's Grid stays open as a pitch.

**2026-12-02. Quiet Survey (demo).** Drop.
- His words, in the chat after run 4: "Quiet survey was boring. I just flanked through everything. I failed one mission but it wasn't clear why. Looked like a very trivial movement game to me. I suppose you could gamify it to a point where it might be fun but that's not really the type of game I'm interested in making."
- Lesson (Claude): the gates passed a solved game. The solved gate's one fixed plan was chosen by the builder (cruise straight), and it was the weakest one. Flanking straight at every target won 23 of 48 later games (0.48; the bar is 0.40), and a person adjusting a little does better. The gate has to try every one-line plan the controls allow (each speed, straight, ping on arrival) and hold the best of them to the bar.
- Lesson (Claude): a lost job has to show its cause where it happened, like a deal-breaker 5 mechanic. The result card said "A JOB FAILED" and nothing else.
- Lesson (Claude): a pitch built on one of his ideas still has to be the kind of game he wants to make. Steering one ship and hiding from patrols reads to him as a movement game, however much of the signature model sits under it.
- His words, after: "Also you can fly around the enemies with flank." And on Selection: "Yes, a terrarium game is more like what I like making."
- Acted on (2026-12-02): stage `dropped`; `TASTE.md` updated. The solved gate now runs a `fixed-<plan>` bot for every simple plan and holds the best one to the bar. Two new gate tests cover this. With the new check, Quiet Survey's own traces fail: `fixed-flank` wins 0.48 of the later games. `autopilot.md` now says every failure shows its cause. Selection stays next to build.


**2026-12-04. Selection (preview, build a11fa56).** Change.
- His words, in the chat after run 6: "I played Selection. As always, I'm pretty happy with the DOS look. But I could hardly see any gameplay. The only thing was getting them to high ground on one level. Other than that it was just shine the light and that's it." He chose "Change it" when asked whether to drop, change or set it aside.
- His play log (2026-12-04, 16:30 to 16:36 UTC) shows the same thing:
  - He won First Light, Stalkers and Winter by moving the lamp alone.
  - In Big Jaws he set the lamp at 2.8 s, never touched anything again, and won with 40 alive.
  - He lost The Flood once (24 drowned), then won it by draining the pool and leading the herd to the shelf.
- Lesson (Claude): the solved gate passed a game that a parked lamp beats.
  - The fixed bots all followed the herd with the lamp. None set the lamp once and left it, which is the plan he used.
  - Parked on the herd, the lamp wins 0.53 of Stalkers to Big Jaws, and Big Jaws 12 of 16.
  - Fix: the fixed plans include "set it once and wait". The solved bar also covers every scenario after the guided one, not only the last three.
- Lesson (Claude): births outran every pressure, so leaving it alone kept the herd alive. A sim the player only nudges has to fall apart when left alone, or there is nothing to decide.
- Lesson (Claude): his one moment of play was moving the herd somewhere in time (to high ground before the flood). Moving the herd under a threat is the decision this game has. A lamp sitting on the herd is not.
- Acted on (2026-12-04, in the chat): change round 1.
  - Tried pasture that wears out under grazing and recovers in the dark. Parking then lost everywhere. But following the herd with a narrow beam still won 0.48 of later scenarios, and the grind gate flagged the pasture moves as a repeated chore (0.75 against a bar of 0.5).
  - Asked Henry. He chose to rework the core into "layout, then watch" over more tuning of the lamp. Stage `picked`, with notes in `concepts/2026-12-04-selection-layout.md`.
  - Gates: Selection's fixed plans now include setting the lamp once and leaving it, and the solved bar covers Stalkers too. On the lamp build, the parked lamp wins 0.59 of later scenarios, so the gate now agrees with his verdict.
