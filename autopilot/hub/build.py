"""Build the hub page from the autopilot's state files.

Reads the table in ../QUEUE.md (one row per game) and the table in ../INBOX.md (questions for
Henry), and writes index.html: page.html with that data inlined. Publish index.html as the hub
artifact (its slug is in ARTIFACT); see ../README.md.

Run: python3 -I autopilot/hub/build.py [--date YYYY-MM-DD]
"""

import argparse
import datetime
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
STAGES = {"seeded", "pitched", "picked", "building", "fresh-tested", "ready", "played", "kept", "deepening", "dropped"}


def table(path, columns):
    """The first markdown table in a file whose header has exactly these columns."""
    rows, header = [], None
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line.startswith("|"):
            if header and rows:
                break
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if header is None:
            if [c.lower() for c in cells] == columns:
                header = cells
            continue
        if set("".join(cells)) <= set("-: "):
            continue
        if len(cells) != len(columns):
            raise ValueError(f"{path.name}: row has {len(cells)} cells, expected {len(columns)}: {line}")
        rows.append(dict(zip(columns, cells)))
    if header is None:
        raise ValueError(f"{path.name}: no table with columns {columns}")
    return rows


def data(date):
    games = table(ROOT / "QUEUE.md", ["id", "title", "stage", "line", "link", "updated"])
    for g in games:
        if g["stage"] not in STAGES:
            raise ValueError(f"QUEUE.md: unknown stage {g['stage']!r} for {g['id']}")
        if g["link"] in ("", "-", "—"):
            g["link"] = ""
    questions = [q for q in table(ROOT / "INBOX.md", ["id", "question", "meanwhile", "asked"]) if q["id"] not in ("", "-")]
    return {"updated": date, "games": games, "questions": questions}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", default=datetime.date.today().isoformat())
    a = ap.parse_args()
    d = data(a.date)
    blob = json.dumps(d, ensure_ascii=False, indent=1).replace("<", "\\u003c")
    page = (HERE / "page.html").read_text(encoding="utf-8")
    assert page.count("__DATA__") == 1
    (HERE / "index.html").write_text(page.replace("__DATA__", blob), encoding="utf-8")
    print(f"index.html: {len(d['games'])} games, {len(d['questions'])} questions")


if __name__ == "__main__":
    main()
