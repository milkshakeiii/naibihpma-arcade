# Repricing from self-play

These scripts made [points draft 2](../../../design/points-draft-2.md). Run them in order.

1. `python3 -I reprice2.py 3 4000`: three rounds of 4000 random battles (`gen.js`, `run.js`,
   `worker.js`). It weighs what the teams fielded (`value.js`) and moves prices toward value. Its
   battles are kept in `/tmp/reprice2_*.json`.
2. `python3 -I price.py /tmp/reprice2_*.json`: fits the weights on all the battles at once and
   prices each item-size at the upper quartile of what it adds (`itemvalues.js`). Writes
   `prices.json`, `weights.json` and `report.json`.
3. `node meta.js prices.json prices_meta2.json 8`: the counter-the-meta pass on single-fit teams.
   This run did it as 5 iterations and then 3 more.
4. `python3 -I write_draft.py prices_meta2.json CHECKS.md`: writes the PRICES table into
   `data.js` and the review document.

`validate.js PRICES.json` plays the playtest's teams under any price list.
