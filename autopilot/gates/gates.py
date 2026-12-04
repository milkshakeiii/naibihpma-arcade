#!/usr/bin/env python3
"""Check a demo's bot traces against Henry's five deal-breakers.

Games write traces (JSON Lines, one file per game played by a bot; see README.md for the
format). This script reads every trace in a folder, groups them by bot, and runs the gates:

  shallow      the idle bot loses, the random bot loses most games, taking any one lever away
               from the good bot makes it clearly worse, and the fresh players felt their own
               choices decided how it went (explained.json, "_player")
  solved       the best of the fixed-plan bots (including a set-once plan, "fixed-once-<plan>")
               fails the later scenarios, an adapting bot clearly beats it,
               and (for build games) more than one build wins and the best one changes
  grind        no long stretch without a new decision; few repeats of a solved situation
  slow-start   first real decision within 20 s, core idea within 60 s, at most 3 rules first
  mechanics    every mechanic shows up, changes what the good bot does or how it does, and
               was explained back by the fresh player (explained.json)

Bots measure balance, never fun. A pass means the demo is fit to show Henry, not that he'll
like it.

Usage:
  python3 -I gates.py <traces-folder> --config <gates.json> [--explained <explained.json>] [--json]
Exit status 0 when every gate passes, 1 when any fails, 2 on bad input, 3 when nothing failed
but some checks had no traces to measure (a demo is not ready until it exits 0).
"""

import argparse
import json
import statistics
import sys
from collections import Counter, defaultdict
from pathlib import Path

DEFAULTS = {
    # shallow
    "idle_max_win": 0.0,          # the idle bot must never win
    "random_max_win": 0.3,        # the random bot loses most games
    "lever_min_drop": 0.15,       # win-rate drop when a lever is taken away...
    "lever_min_score_drop": 0.10, # ...or relative score drop, whichever is met
    # solved
    "fixed_max_win_later": 0.4,   # the best fixed plan mostly fails the later scenarios
    "min_fixed_plans": 2,         # distinct fixed plans tried (fixed-<plan> bots)
    "adaptive_min_margin": 0.25,  # adapting beats the fixed plan by this much there
    "min_winning_builds": 2,      # distinct builds among the adaptive bot's wins
    # grind
    "max_decision_gap": 25.0,     # seconds of play with nothing new to decide
    "max_watch_gap": 45.0,        # the same, inside a phase marked as watching
    "max_repeat_share": 0.5,      # share of decisions in a situation already met 3 times
    # slow start
    "first_decision_by": 20.0,
    "core_by": 60.0,
    "max_rules_before_core": 3,
    # mechanics
    "mechanic_min_effect": 0.05,  # win-rate change when a mechanic is switched off...
    "mechanic_min_score_effect": 0.03,
    "mechanic_min_choice_shift": 0.10,  # ...or total-variation shift in the bot's choices
}


class TraceError(ValueError):
    pass


def load_trace(path):
    """One game: its header, decisions, phases, mechanics, rules, core and result."""
    game = {"path": str(path), "decisions": [], "phases": [], "mechanics": Counter(), "rules": [], "core": None, "result": None, "header": None}
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line:
                continue
            try:
                ev = json.loads(line)
            except ValueError as e:
                raise TraceError(f"{path}:{n}: not JSON ({e})")
            kind = ev.get("type")
            if kind == "game":
                game["header"] = ev
            elif kind == "decision":
                game["decisions"].append(ev)
            elif kind == "phase":
                game["phases"].append(ev)
            elif kind == "mechanic":
                game["mechanics"][ev["name"]] += 1
            elif kind == "rule":
                game["rules"].append(ev)
            elif kind == "core":
                if game["core"] is None:
                    game["core"] = ev
            elif kind == "result":
                game["result"] = ev
            else:
                raise TraceError(f"{path}:{n}: unknown event type {kind!r}")
    if game["header"] is None:
        raise TraceError(f"{path}: no 'game' header line")
    if game["result"] is None:
        raise TraceError(f"{path}: no 'result' line")
    h = game["header"]
    h.setdefault("levers_off", [])
    h.setdefault("mechanics_off", [])
    return game


def load_all(folder):
    paths = sorted(Path(folder).glob("*.jsonl"))
    if not paths:
        raise TraceError(f"no .jsonl traces in {folder}")
    return [load_trace(p) for p in paths]


def won(g):
    return g["result"].get("outcome") == "win"


def win_rate(games):
    return sum(won(g) for g in games) / len(games) if games else None


def mean_score(games):
    scores = [g["result"]["score"] for g in games if isinstance(g["result"].get("score"), (int, float))]
    return statistics.fmean(scores) if scores else None


def choices(games):
    c = Counter(d.get("choice") for g in games for d in g["decisions"] if not d.get("forced"))
    total = sum(c.values())
    return {k: v / total for k, v in c.items()} if total else {}


def total_variation(p, q):
    keys = set(p) | set(q)
    return 0.5 * sum(abs(p.get(k, 0) - q.get(k, 0)) for k in keys)


def select(games, bot, levers_off=(), mechanics_off=(), scenarios=None):
    out = []
    for g in games:
        h = g["header"]
        if h.get("bot") != bot:
            continue
        if sorted(h["levers_off"]) != sorted(levers_off) or sorted(h["mechanics_off"]) != sorted(mechanics_off):
            continue
        if scenarios is not None and h.get("scenario") not in scenarios:
            continue
        out.append(g)
    return out


def fmt(x):
    if x is None:
        return "--"
    if isinstance(x, float):
        return f"{x:.2f}"
    return str(x)


class Report:
    def __init__(self):
        self.rows = []

    def add(self, gate, check, measured, wanted, ok, note=""):
        # ok is True, False, or None for "not measured"
        self.rows.append({"gate": gate, "check": check, "measured": measured, "wanted": wanted, "ok": ok, "note": note})

    @property
    def failed(self):
        return [r for r in self.rows if r["ok"] is False]

    @property
    def missing(self):
        return [r for r in self.rows if r["ok"] is None]

    def markdown(self):
        lines = ["| Gate | Check | Measured | Wanted | Result |", "|---|---|---|---|---|"]
        for r in self.rows:
            res = {True: "pass", False: "**FAIL**", None: "not measured"}[r["ok"]]
            if r["note"]:
                res += f" ({r['note']})"
            lines.append(f"| {r['gate']} | {r['check']} | {r['measured']} | {r['wanted']} | {res} |")
        verdict = "PASS" if not self.failed and not self.missing else ("FAIL" if self.failed else "INCOMPLETE")
        lines.append("")
        lines.append(f"**{verdict}**: {len(self.failed)} failed, {len(self.missing)} not measured, {len(self.rows)} checks.")
        return "\n".join(lines)


def gate_shallow(games, cfg, t, rep):
    good = cfg.get("good_bot", "good")
    idle = select(games, "idle")
    wr = win_rate(idle)
    rep.add("shallow", "idle bot loses", f"wins {fmt(wr)} of {len(idle)}", f"<= {t['idle_max_win']}", None if wr is None else wr <= t["idle_max_win"])
    rnd = select(games, "random")
    wr = win_rate(rnd)
    rep.add("shallow", "random bot loses most", f"wins {fmt(wr)} of {len(rnd)}", f"<= {t['random_max_win']}", None if wr is None else wr <= t["random_max_win"])
    base = select(games, good)
    bw, bs = win_rate(base), mean_score(base)
    for lever in cfg.get("levers", []):
        cut = select(games, good, levers_off=[lever])
        if not base or not cut:
            rep.add("shallow", f"lever '{lever}' matters", "no traces", "a clear drop", None)
            continue
        cw, cs = win_rate(cut), mean_score(cut)
        drop = bw - cw
        sdrop = (bs - cs) / abs(bs) if bs not in (None, 0) and cs is not None else None
        ok = drop >= t["lever_min_drop"] or (sdrop is not None and sdrop >= t["lever_min_score_drop"])
        measured = f"win {fmt(bw)} -> {fmt(cw)}" + (f", score {fmt(sdrop * 100)}% lower" if sdrop is not None else "")
        rep.add("shallow", f"lever '{lever}' matters", measured, f"drop >= {t['lever_min_drop']} or score >= {int(t['lever_min_score_drop'] * 100)}%", ok, "" if ok else "decides nothing: make it matter or cut it")


def gate_solved(games, cfg, t, rep):
    later = cfg.get("later_scenarios")
    if not later:
        rep.add("solved", "later scenarios named", "none in config", "a list", None)
        return
    # Every simple plan the controls allow gets its own bot ("fixed-<plan>"; a lone "fixed" counts
    # as one). The best of them is held to the bar: a builder-picked weak plan proves nothing
    # (Quiet Survey passed with "cruise straight" while "flank straight" won; Henry, 2026-12-02).
    plans = sorted({g["header"]["bot"] for g in games if g["header"].get("bot") == "fixed" or str(g["header"].get("bot", "")).startswith("fixed-")})
    rep.add("solved", "fixed plans tried", f"{len(plans)}: {', '.join(plans) or '-'}", f">= {t['min_fixed_plans']}", None if not plans else len(plans) >= t["min_fixed_plans"], "" if len(plans) >= t["min_fixed_plans"] else "add a fixed-<plan> bot for each simple plan the controls allow")
    # Set every control once and then do nothing: Henry won Selection's Big Jaws that way, while
    # every fixed bot kept steering (2026-12-04). A game he can leave alone has nothing to decide.
    once = [p for p in plans if p.startswith("fixed-once")]
    rep.add("solved", "a set-once plan tried", f"{len(once)}: {', '.join(once) or '-'}", ">= 1", None if not plans else len(once) >= 1, "" if once else "add fixed-once-<plan> bots: set the controls at the start, then nothing")
    best, fw, n = None, None, 0
    for plan in plans:
        sel = select(games, plan, scenarios=later)
        w = win_rate(sel)
        if w is not None and (fw is None or w > fw):
            best, fw, n = plan, w, len(sel)
    adaptive = select(games, cfg.get("adaptive_bot", "adaptive"), scenarios=later)
    aw = win_rate(adaptive)
    rep.add("solved", "best fixed plan fails later scenarios", f"{best or '-'} wins {fmt(fw)} of {n}", f"<= {t['fixed_max_win_later']}", None if fw is None else fw <= t["fixed_max_win_later"])
    ok = None if fw is None or aw is None else aw - fw >= t["adaptive_min_margin"]
    rep.add("solved", "adapting beats the best fixed plan", f"{fmt(aw)} vs {fmt(fw)}", f"margin >= {t['adaptive_min_margin']}", ok)
    if cfg.get("build_game"):
        every = select(games, cfg.get("adaptive_bot", "adaptive"))
        wins = [g for g in every if won(g) and g["result"].get("build")]
        builds = Counter(g["result"]["build"] for g in wins)
        rep.add("solved", "more than one build wins", f"{len(builds)} distinct", f">= {t['min_winning_builds']}", None if not every else len(builds) >= t["min_winning_builds"])
        best = {}
        for g in wins:
            best.setdefault(g["header"].get("scenario"), Counter())[g["result"]["build"]] += 1
        tops = {s: c.most_common(1)[0][0] for s, c in best.items()}
        ok = None if len(tops) < 2 else len(set(tops.values())) > 1
        rep.add("solved", "best build changes by scenario", f"{len(set(tops.values()))} across {len(tops)} scenarios", "> 1", ok)


def watch_spans(g):
    spans, start = [], None
    for p in sorted(g["phases"], key=lambda p: p["t"]):
        if p.get("name") == "watch" and p.get("edge", "start") == "start":
            start = p["t"]
        elif p.get("name") == "watch" and p.get("edge") == "end" and start is not None:
            spans.append((start, p["t"]))
            start = None
    if start is not None:
        spans.append((start, g["result"]["t"]))
    return spans


def gate_grind(games, cfg, t, rep):
    bot = cfg.get("adaptive_bot", "adaptive")
    runs = select(games, bot) or select(games, cfg.get("good_bot", "good"))
    if not runs:
        rep.add("grind", "longest gap between real decisions", "no traces", f"<= {t['max_decision_gap']} s", None)
        return
    worst, worst_watch, where = 0.0, 0.0, ""
    repeat_shares = []
    for g in runs:
        ts = [0.0] + [d["t"] for d in g["decisions"] if not d.get("forced")] + [g["result"]["t"]]
        spans = watch_spans(g)
        for a, b in zip(ts, ts[1:]):
            # Time spent watching counts against the watch limit, the rest against the
            # decision limit.
            watched = sum(max(0.0, min(b, e) - max(a, s)) for s, e in spans)
            outside = (b - a) - watched
            worst_watch = max(worst_watch, watched)
            if outside > worst:
                worst, where = outside, f"{Path(g['path']).name} at {a:.0f} s"
        seen = Counter()
        repeats = 0
        real = [d for d in g["decisions"] if not d.get("forced") and d.get("situation")]
        for d in real:
            if seen[d["situation"]] >= 3:
                repeats += 1
            seen[d["situation"]] += 1
        if real:
            repeat_shares.append(repeats / len(real))
    rep.add("grind", "longest gap between real decisions", f"{worst:.0f} s" + (f" ({where})" if where else ""), f"<= {t['max_decision_gap']:.0f} s", worst <= t["max_decision_gap"])
    rep.add("grind", "longest watch with nothing to decide", f"{worst_watch:.0f} s", f"<= {t['max_watch_gap']:.0f} s", worst_watch <= t["max_watch_gap"])
    share = max(repeat_shares) if repeat_shares else None
    rep.add("grind", "decisions in a situation already met 3 times", fmt(share), f"<= {t['max_repeat_share']}", None if share is None else share <= t["max_repeat_share"], "" if share is not None else "add 'situation' to decisions")


def gate_slow_start(games, cfg, t, rep):
    runs = select(games, "newcomer") or select(games, cfg.get("good_bot", "good"))
    if not runs:
        rep.add("slow-start", "first real decision", "no traces", f"<= {t['first_decision_by']:.0f} s", None)
        return
    firsts, cores, rules = [], [], []
    for g in runs:
        real = [d["t"] for d in g["decisions"] if not d.get("forced")]
        firsts.append(real[0] if real else float("inf"))
        core = g["core"]["t"] if g["core"] else float("inf")
        cores.append(core)
        rules.append(len({r["name"] for r in g["rules"] if r["t"] <= core}))
    rep.add("slow-start", "first real decision", f"{max(firsts):.0f} s", f"<= {t['first_decision_by']:.0f} s", max(firsts) <= t["first_decision_by"])
    rep.add("slow-start", "core idea happening", f"{max(cores):.0f} s", f"<= {t['core_by']:.0f} s", max(cores) <= t["core_by"])
    rep.add("slow-start", "rules met before the core", str(max(rules)), f"<= {t['max_rules_before_core']}", max(rules) <= t["max_rules_before_core"])


def gate_mechanics(games, cfg, t, rep, explained):
    good = cfg.get("good_bot", "good")
    base = select(games, good)
    seen = Counter()
    for g in games:
        if g["header"].get("bot") == good and not g["header"]["mechanics_off"]:
            seen.update(g["mechanics"])
    for m in cfg.get("mechanics", []):
        rep.add("mechanics", f"'{m}' shows up", f"{seen[m]} times", "> 0", None if not base else seen[m] > 0, "" if seen[m] or not base else "never happens in play: cut it or bring it in")
        off = select(games, good, mechanics_off=[m])
        if not base or not off:
            rep.add("mechanics", f"'{m}' changes something", "no traces with it off", "an effect", None)
        else:
            dw = abs(win_rate(base) - win_rate(off))
            bs, os_ = mean_score(base), mean_score(off)
            ds = abs(bs - os_) / abs(bs) if bs not in (None, 0) and os_ is not None else 0.0
            dc = total_variation(choices(base), choices(off))
            ok = dw >= t["mechanic_min_effect"] or ds >= t["mechanic_min_score_effect"] or dc >= t["mechanic_min_choice_shift"]
            rep.add("mechanics", f"'{m}' changes something", f"win {fmt(dw)}, score {fmt(ds * 100)}%, choices {fmt(dc)}", "any clear effect", ok, "" if ok else "meaningless: cut it")
        if explained is None:
            rep.add("mechanics", f"'{m}' explained back", "no explained.json", "fresh player explains it", None)
        else:
            e = explained.get(m)
            ok = bool(e and e.get("explained"))
            rep.add("mechanics", f"'{m}' explained back", "yes" if ok else "no", "fresh player explains it", ok, "" if ok else "give it a clearer visible signal")


def gate_player(cfg, rep, explained):
    # The bots measure balance, never fun. The fresh players' own answers do: if they say wins
    # just happened to them, it is too shallow whatever the bots found. Run 6's tester said
    # exactly that about Selection ("Wins felt like they happened to me"), the run filed it as a
    # weak spot, and Henry then found no gameplay in it (2026-12-04).
    p = None if explained is None else explained.get("_player")
    if not p:
        rep.add("shallow", "fresh players felt their choices decided it", "not recorded", "yes", None, "record _player in explained.json from the fresh players' answers")
        return
    ok = bool(p.get("choices_mattered"))
    rep.add("shallow", "fresh players felt their choices decided it", "yes" if ok else "no", "yes", ok, "" if ok else "too shallow: change the design before showing it")


def run(folder, cfg, explained=None):
    t = {**DEFAULTS, **cfg.get("thresholds", {})}
    games = load_all(folder)
    rep = Report()
    for name, fn in [("shallow", gate_shallow), ("solved", gate_solved), ("grind", gate_grind), ("slow-start", gate_slow_start)]:
        if name not in cfg.get("skip_gates", []):
            fn(games, cfg, t, rep)
    if "shallow" not in cfg.get("skip_gates", []):
        gate_player(cfg, rep, explained)
    if "mechanics" not in cfg.get("skip_gates", []):
        gate_mechanics(games, cfg, t, rep, explained)
    return rep


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("traces")
    ap.add_argument("--config", required=True)
    ap.add_argument("--explained")
    ap.add_argument("--json", action="store_true", help="print the rows as JSON instead of a table")
    a = ap.parse_args(argv)
    try:
        cfg = json.loads(Path(a.config).read_text())
        explained = json.loads(Path(a.explained).read_text()) if a.explained else None
        rep = run(a.traces, cfg, explained)
    except (TraceError, OSError, ValueError, KeyError) as e:
        print(f"gates: {e}", file=sys.stderr)
        return 2
    print(json.dumps(rep.rows, indent=1) if a.json else rep.markdown())
    return 1 if rep.failed else (3 if rep.missing else 0)


if __name__ == "__main__":
    sys.exit(main())
