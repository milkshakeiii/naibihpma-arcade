"""Check the hub page in headless Chrome with a stand-in for the artifact store: picking a pitch,
giving a verdict, saving a note and answering a question all write the documents a run reads.

Run: python3 -I autopilot/hub/test_hub.py   (needs Python Playwright and a Chrome or Chromium)
"""

import json
import shutil
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
DATA = {
    "updated": "2026-12-02",
    "games": [
        {"id": "g1", "title": "Ready Game", "stage": "ready", "line": "Click PLAY. Arrows fly.", "link": "https://claude.ai/x", "updated": "-"},
        {"id": "p1", "title": "Pitch One", "stage": "pitched", "line": "You do a thing.", "link": "", "updated": "-"},
        {"id": "w1", "title": "Being Built", "stage": "building", "line": "You do another thing.", "link": "", "updated": "-"},
    ],
    "questions": [{"id": "q1", "question": "Which?", "meanwhile": "the first", "asked": "-"}],
}

# A small in-memory stand-in for the db capability: doc().set/get/onSnapshot, collection().add/onSnapshot.
MOCK = r"""
(() => {
  const docs = new Map(); const subs = [];
  const snapDoc = (path) => { const d = docs.get(path); return { id: path.split('/').pop(), exists: !!d, data: () => d, metadata: { fromCache: false, hasPendingWrites: false } }; };
  const notify = () => { for (const s of subs) s(); };
  const docRef = (path) => ({
    path, set: async (d) => { docs.set(path, JSON.parse(JSON.stringify(d))); notify(); },
    get: async () => snapDoc(path),
    onSnapshot: (next) => { const f = () => next(snapDoc(path)); subs.push(f); setTimeout(f, 0); return () => {}; },
  });
  let n = 0;
  const colRef = (path) => ({
    path, doc: (id) => docRef(path + '/' + (id || 'auto' + (n++))),
    add: async (d) => { const r = docRef(path + '/auto' + (n++)); await r.set(d); return r; },
    onSnapshot: (next) => { const f = () => { const ds = [...docs.keys()].filter((k) => k.startsWith(path + '/') && k.split('/').length === path.split('/').length + 1).map(snapDoc); next({ docs: ds, size: ds.length, empty: !ds.length, docChanges: () => [], metadata: { fromCache: false } }); }; subs.push(f); setTimeout(f, 0); return () => {}; },
  });
  const db = { doc: docRef, collection: colRef };
  window.__docs = docs;
  window.claude = { use: async (name) => (name === 'db' ? db : null) };
})();
"""


def main():
    chrome = shutil.which("google-chrome") or shutil.which("chromium") or shutil.which("chromium-browser")
    page_src = (HERE / "page.html").read_text()
    tmp = Path(tempfile.mkdtemp())
    try:
        (tmp / "index.html").write_text(page_src.replace("__DATA__", json.dumps(DATA).replace("<", "\\u003c")))
        with sync_playwright() as p:
            b = p.chromium.launch(executable_path=chrome, args=["--no-sandbox"]) if chrome else p.chromium.launch()
            pg = b.new_page(viewport={"width": 900, "height": 900})
            errors = []
            pg.on("pageerror", lambda e: errors.append(str(e)))
            pg.add_init_script(MOCK)
            pg.goto((tmp / "index.html").as_uri())
            pg.wait_for_function("!document.querySelector('#pick button').disabled")
            pg.click("#pick button")
            pg.wait_for_function("document.querySelector('#pick button').textContent.includes('PICKED')")
            pg.click("#play button.k")
            pg.fill("#play textarea", "too easy")
            pg.click("text=SAVE NOTE")
            pg.fill("#ask textarea", "the second")
            pg.click("text=ANSWER")
            pg.wait_for_timeout(300)
            docs = dict(pg.evaluate("[...window.__docs.entries()]"))
            work = pg.inner_text("#work")
            b.close()
        assert not errors, errors
        assert docs["picks/p1"]["pick"] is True, docs
        verdicts = [d for k, d in docs.items() if k.startswith("verdicts/")]
        assert {"game": "g1", "kind": "keep"}.items() <= next(v for v in verdicts if v["kind"] == "keep").items(), verdicts
        assert any(v["kind"] == "note" and v["text"] == "too easy" for v in verdicts), verdicts
        assert docs["answers/q1"]["text"] == "the second", docs
        assert "BUILDING" in work and "Being Built" in work, work
        print("hub page: pick, verdict, note and answer all saved")
    finally:
        shutil.rmtree(tmp)


if __name__ == "__main__":
    sys.exit(main())
