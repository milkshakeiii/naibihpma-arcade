"""Tests for gates.py: a healthy set of traces passes, and each kind of broken demo fails the
gate meant to catch it. Run: python3 -I -m pytest autopilot/gates (or python3 -I test_gates.py)."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import gates  # noqa: E402

CONFIG = {
    "game": "toy",
    "levers": ["fit", "dodge"],
    "mechanics": ["armor-bounce", "shield"],
    "later_scenarios": ["s3", "s4"],
    "build_game": True,
}
EXPLAINED = {"armor-bounce": {"explained": True}, "shield": {"explained": True}, "_player": {"choices_mattered": True, "said": "my build decided it"}}
SCENARIOS = ["s1", "s2", "s3", "s4"]
COUNTER = {"s1": "lance", "s2": "spread", "s3": "lance", "s4": "spread"}


def trace(bot, seed, scenario, outcome, score, *, levers_off=(), mechanics_off=(), gap=8.0,
          core_at=30.0, rules=("move", "fit", "bounce"), choice=None, mechanics=("armor-bounce", "shield"),
          end=120.0, first_at=5.0, situation=None):
    ev = [{"type": "game", "game": "toy", "bot": bot, "seed": seed, "scenario": scenario,
           "levers_off": list(levers_off), "mechanics_off": list(mechanics_off)}]
    for i, r in enumerate(rules):
        ev.append({"type": "rule", "t": 2.0 + i, "name": r})
    ev.append({"type": "core", "t": core_at})
    if bot != "idle":
        t, i = first_at, 0
        while t < end:
            sit = situation or f"{scenario}-{i}"
            ev.append({"type": "decision", "t": t, "choice": choice or f"c{i % 4}", "lever": "fit", "situation": sit})
            t += gap
            i += 1
    for m in mechanics:
        if m not in mechanics_off:
            ev.append({"type": "mechanic", "t": 40.0, "name": m})
    build = choice or COUNTER[scenario]
    ev.append({"type": "result", "t": end, "outcome": outcome, "score": score, "build": build})
    return ev


def healthy():
    out = []
    for seed in range(1, 6):
        for s in SCENARIOS:
            later = s in CONFIG["later_scenarios"]
            out.append(trace("idle", seed, s, "loss", 0))
            out.append(trace("random", seed, s, "win" if (seed == 1 and not later) else "loss", 20))
            out.append(trace("good", seed, s, "win", 100, choice=COUNTER[s]))
            out.append(trace("good", seed, s, "win" if seed <= 2 else "loss", 60, levers_off=["fit"], choice="lance"))
            out.append(trace("good", seed, s, "win" if seed <= 3 else "loss", 70, levers_off=["dodge"], choice=COUNTER[s]))
            out.append(trace("good", seed, s, "win" if seed <= 2 else "loss", 55, mechanics_off=["armor-bounce"], choice="lance"))
            out.append(trace("good", seed, s, "win" if seed <= 3 else "loss", 80, mechanics_off=["shield"], choice=COUNTER[s]))
            out.append(trace("fixed-lance", seed, s, "win" if (not later or seed == 1) else "loss", 40, choice="lance"))
            out.append(trace("fixed-spread", seed, s, "win" if (not later or seed == 2) else "loss", 40, choice="spread"))
            out.append(trace("fixed-once-lance", seed, s, "win" if not later else "loss", 30, choice="lance"))
            out.append(trace("adaptive", seed, s, "win", 100, choice=COUNTER[s]))
            out.append(trace("newcomer", seed, s, "win", 50, choice=COUNTER[s]))
    return out


class GatesTest(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())

    def tearDown(self):
        shutil.rmtree(self.dir)

    def write(self, traces):
        for i, ev in enumerate(traces):
            (self.dir / f"t{i:04d}.jsonl").write_text("".join(json.dumps(e) + "\n" for e in ev))

    def run_gates(self, traces, cfg=CONFIG, explained=EXPLAINED):
        self.write(traces)
        return gates.run(self.dir, cfg, explained)

    def failed_checks(self, rep):
        return {(r["gate"], r["check"]) for r in rep.failed}

    def test_healthy_demo_passes(self):
        rep = self.run_gates(healthy())
        self.assertEqual(rep.failed, [], rep.markdown())
        self.assertEqual(rep.missing, [], rep.markdown())

    def test_idle_bot_winning_fails_shallow(self):
        t = healthy()
        t.append(trace("idle", 9, "s1", "win", 10))
        self.assertIn(("shallow", "idle bot loses"), self.failed_checks(self.run_gates(t)))

    def test_random_bot_winning_fails_shallow(self):
        t = [e for e in healthy() if e[0]["bot"] != "random"]
        t += [trace("random", s, "s1", "win", 90) for s in range(10)]
        self.assertIn(("shallow", "random bot loses most"), self.failed_checks(self.run_gates(t)))

    def test_lever_that_decides_nothing_fails(self):
        t = [e for e in healthy() if e[0]["levers_off"] != ["dodge"]]
        t += [trace("good", s, sc, "win", 100, levers_off=["dodge"], choice=COUNTER[sc]) for s in range(1, 6) for sc in SCENARIOS]
        self.assertIn(("shallow", "lever 'dodge' matters"), self.failed_checks(self.run_gates(t)))

    def test_fixed_plan_that_keeps_winning_fails_solved(self):
        t = [e for e in healthy() if e[0]["bot"] != "fixed-lance"]
        t += [trace("fixed-lance", s, sc, "win", 100, choice="lance") for s in range(1, 6) for sc in SCENARIOS]
        failed = self.failed_checks(self.run_gates(t))
        self.assertIn(("solved", "best fixed plan fails later scenarios"), failed)
        self.assertIn(("solved", "adapting beats the best fixed plan"), failed)

    def test_weak_fixed_plan_does_not_hide_a_strong_one(self):
        # Quiet Survey, 2026-12-02: "cruise straight" lost, so the gate passed; "flank straight" won.
        t = [e for e in healthy() if e[0]["bot"] != "fixed-spread"]
        t += [trace("fixed-spread", s, sc, "win", 100, choice="spread") for s in range(1, 6) for sc in SCENARIOS]
        failed = self.failed_checks(self.run_gates(t))
        self.assertIn(("solved", "best fixed plan fails later scenarios"), failed)

    def test_no_set_once_plan_fails_solved(self):
        t = [e for e in healthy() if e[0]["bot"] != "fixed-once-lance"]
        self.assertIn(("solved", "a set-once plan tried"), self.failed_checks(self.run_gates(t)))

    def test_set_once_plan_that_wins_fails_solved(self):
        # Selection: the lamp set once and left alone won Big Jaws (Henry, 2026-12-04)
        t = [e for e in healthy() if e[0]["bot"] != "fixed-once-lance"]
        t += [trace("fixed-once-lance", s, sc, "win", 90, choice="lance") for s in range(1, 6) for sc in SCENARIOS]
        self.assertIn(("solved", "best fixed plan fails later scenarios"), self.failed_checks(self.run_gates(t)))

    def test_player_who_felt_it_happened_to_them_fails_shallow(self):
        e = {**EXPLAINED, "_player": {"choices_mattered": False, "said": "Wins felt like they happened to me"}}
        self.assertIn(("shallow", "fresh players felt their choices decided it"), self.failed_checks(self.run_gates(healthy(), CONFIG, e)))

    def test_player_answer_not_recorded_is_not_ready(self):
        e = {k: v for k, v in EXPLAINED.items() if k != "_player"}
        rep = self.run_gates(healthy(), CONFIG, e)
        self.assertIn(("shallow", "fresh players felt their choices decided it"), [(r["gate"], r["check"]) for r in rep.missing])

    def test_one_fixed_plan_is_not_enough(self):
        t = [e for e in healthy() if e[0]["bot"] not in ("fixed-spread", "fixed-once-lance")]
        self.assertIn(("solved", "fixed plans tried"), self.failed_checks(self.run_gates(t)))

    def test_one_build_for_everything_fails_solved(self):
        t = [e for e in healthy() if e[0]["bot"] != "adaptive"]
        t += [trace("adaptive", s, sc, "win", 100, choice="lance") for s in range(1, 6) for sc in SCENARIOS]
        failed = self.failed_checks(self.run_gates(t))
        self.assertIn(("solved", "more than one build wins"), failed)
        self.assertIn(("solved", "best build changes by scenario"), failed)

    def test_long_gap_fails_grind(self):
        t = [e for e in healthy() if e[0]["bot"] != "adaptive"]
        t += [trace("adaptive", s, sc, "win", 100, choice=COUNTER[sc], gap=40.0) for s in range(1, 6) for sc in SCENARIOS]
        self.assertIn(("grind", "longest gap between real decisions"), self.failed_checks(self.run_gates(t)))

    def test_long_gap_inside_a_watch_is_judged_separately(self):
        t = [e for e in healthy() if e[0]["bot"] != "adaptive"]
        for s in range(1, 6):
            for sc in SCENARIOS:
                ev = trace("adaptive", s, sc, "win", 100, choice=COUNTER[sc], end=60.0)
                ev.insert(-1, {"type": "phase", "t": 60.0, "name": "watch", "edge": "start"})
                ev.insert(-1, {"type": "decision", "t": 115.0, "choice": "c9", "situation": f"after-{s}"})
                ev.insert(-1, {"type": "phase", "t": 115.0, "name": "watch", "edge": "end"})
                ev[-1]["t"] = 120.0
                t.append(ev)
        failed = self.failed_checks(self.run_gates(t))
        self.assertNotIn(("grind", "longest gap between real decisions"), failed)
        self.assertIn(("grind", "longest watch with nothing to decide"), failed)

    def test_repeating_a_solved_situation_fails_grind(self):
        t = [e for e in healthy() if e[0]["bot"] != "adaptive"]
        t += [trace("adaptive", s, sc, "win", 100, choice=COUNTER[sc], situation="same") for s in range(1, 6) for sc in SCENARIOS]
        self.assertIn(("grind", "decisions in a situation already met 3 times"), self.failed_checks(self.run_gates(t)))

    def test_slow_start_fails(self):
        t = [e for e in healthy() if e[0]["bot"] != "newcomer"]
        t += [trace("newcomer", 1, "s1", "win", 50, core_at=95.0, first_at=30.0, rules=("a", "b", "c", "d", "e"))]
        failed = self.failed_checks(self.run_gates(t))
        self.assertIn(("slow-start", "first real decision"), failed)
        self.assertIn(("slow-start", "core idea happening"), failed)
        self.assertIn(("slow-start", "rules met before the core"), failed)

    def test_meaningless_mechanic_fails(self):
        t = [e for e in healthy() if e[0]["mechanics_off"] != ["shield"]]
        t += [trace("good", s, sc, "win", 100, mechanics_off=["shield"], choice=COUNTER[sc]) for s in range(1, 6) for sc in SCENARIOS]
        self.assertIn(("mechanics", "'shield' changes something"), self.failed_checks(self.run_gates(t)))

    def test_mechanic_that_never_shows_fails(self):
        cfg = {**CONFIG, "mechanics": CONFIG["mechanics"] + ["ghost"]}
        rep = self.run_gates(healthy(), cfg, {**EXPLAINED, "ghost": {"explained": True}})
        self.assertIn(("mechanics", "'ghost' shows up"), self.failed_checks(rep))

    def test_unexplained_mechanic_fails(self):
        rep = self.run_gates(healthy(), CONFIG, {"armor-bounce": {"explained": True}, "shield": {"explained": False}})
        self.assertIn(("mechanics", "'shield' explained back"), self.failed_checks(rep))

    def test_missing_traces_are_incomplete_not_passing(self):
        t = [e for e in healthy() if e[0]["bot"] != "random" and not e[0]["bot"].startswith("fixed")]
        self.write(t)
        code = gates.main([str(self.dir), "--config", self.cfg_file(CONFIG), "--explained", self.cfg_file(EXPLAINED, "e.json")])
        self.assertEqual(code, 3)

    def test_bad_trace_is_an_input_error(self):
        (self.dir / "bad.jsonl").write_text('{"type": "decision", "t": 1}\n')
        self.assertEqual(gates.main([str(self.dir), "--config", self.cfg_file(CONFIG)]), 2)

    def cfg_file(self, obj, name="cfg.json"):
        p = self.dir.parent / f"{self.dir.name}-{name}"
        p.write_text(json.dumps(obj))
        self.addCleanup(p.unlink)
        return str(p)

    @unittest.skipUnless(shutil.which("node"), "node not installed")
    def test_trace_js_writes_what_gates_read(self):
        script = f"""
        const {{ Trace }} = require({json.dumps(str(HERE / 'trace.js'))});
        const tr = new Trace({{ game: 'toy', bot: 'good', seed: 1, scenario: 's1' }});
        tr.rule(1, 'move').core(10).decision(3, {{ choice: 'lance', lever: 'fit', situation: 'a' }});
        tr.mechanic(12, 'armor-bounce').watch(20, 'start').watch(30, 'end');
        tr.result(40, 'win', {{ score: 9, build: 'lance' }});
        tr.save({json.dumps(str(self.dir / 'js.jsonl'))});
        """
        subprocess.run(["node", "-e", script], check=True)
        g = gates.load_trace(self.dir / "js.jsonl")
        self.assertEqual(g["header"]["bot"], "good")
        self.assertEqual(g["core"]["t"], 10)
        self.assertEqual(g["mechanics"]["armor-bounce"], 1)
        self.assertEqual(gates.watch_spans(g), [(20, 30)])
        self.assertTrue(gates.won(g))


if __name__ == "__main__":
    unittest.main()
