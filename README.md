# Naibihpma Arcade

Look-and-feel rules for small Rust games on a 400x300 VGA renderer, kept faithful to early-1990s DOS pixel graphics:

- [`AGENTS.md`](AGENTS.md): the rules every project follows (integer-only grid, exact `Nx` scaling, indexed palette, 15 FPS ticks, hardware mouse pointer), and the phone shape, an alternative for games played on a phone: the frame takes the screen's shape at an exact `Nx`, and touch replaces keys.
- [`visual_and_rendering_principles.md`](visual_and_rendering_principles.md): the longer rationale and implementation notes behind those rules.
- [`music_listening_notes.md`](music_listening_notes.md): a catalog of the five mastered albums (`s1`–`s5`) used for game music.
- [`hold/`](hold/): Naibihpma Hold v1, a Majesty-like village of amphibians in *The Enchanted Forest of Naibihpma*, built from the five design documents in `hold/design/`, with the album as its soundtrack. The first five-minute demo is kept in `hold/demo-v0/`.
- [`worldspan/`](worldspan/): Worldspan, a real-time tower game in DOS style, restarted from one stone mortar on plain dirt (the first design, a NetStorm-inspired PvP game with a faction for each *Many Worlds* album, is kept in history). [`worldspan/web-js/`](worldspan/web-js/) plays it on a phone, with nb-pixel art.
- [`creature-fitter/`](creature-fitter/): Creature Fitter (working title), a creature builder where building a creature looks like fitting out an EVE Online ship, with fixed hulls that have special characteristics. Henry is designing it; [`design/design.md`](creature-fitter/design/design.md) holds his decisions so far and the open questions.
- [`auto-rts/`](auto-rts/): Auto-RTS (working title), an autobattler where you build an RTS faction, like Warcraft's or StarCraft's, instead of a single combat force. Henry is designing it with Claude; [`design/design.md`](auto-rts/design/design.md) holds his decisions so far and the open questions.
- [`tools/nb-pixel/`](tools/nb-pixel/): `nb-pixel`, a CLI that generates and extracts ungarbled native-grid pixel sprites and full-bleed backgrounds from Gemini Nano Banana 2.1.
- [`.claude/skills/game-design/`](.claude/skills/game-design/): the process Claude follows to design games for Henry and show them to him, with its tests.

The prototypes that used to live here (Interstellar Forager, Star Pond, Chuteworks, Mise en Space, and the roguelike lab) were removed on 2026-11-07. They remain in this repository's history up to b9303e8, and the `chuteworks-prototype` and `starpond-underbrush-prototype` branches still carry their own copies.

Many Worlds Line (its design and leg 1) was removed on 2026-11-28, after Henry set the concept aside. It remains in this repository's history at c41c32d.

Monster Workshop started here and moved to its own repository, with its history, on 2026-11-07: [milkshakeiii/monsterworkshop](https://github.com/milkshakeiii/monsterworkshop). Its commits up to b7047f7 are still in this repository's log.
