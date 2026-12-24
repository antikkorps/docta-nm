"""Upper bound of a loop whose Confront leaves two-hop questions alone.

Composes two runs' predictions: two-hop questions (no trap is one) from the
run without Confront, the rest from the run with it. Ground truth chooses the
run, so this is a bound, not a loop; score the output with `docta_eval`.

`python experiments/narrow-judged/bound.py WORLDS WITH.jsonl WITHOUT.jsonl OUT.jsonl`
"""

import json
import sys
from pathlib import Path


def load(path):
    rows = map(json.loads, Path(path).read_text().splitlines())
    return {(r["world_id"], r["question_id"]): r for r in rows}


def main(worlds, confronted, bare, out):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    two_hop = {(r["world_id"], r["question_id"]) for r in rows if r.get("hops") == 2}
    with_confront, without = load(confronted), load(bare)
    lines = [json.dumps(without[k] if k in two_hop else v) for k, v in with_confront.items()]
    Path(out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
