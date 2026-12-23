"""The joined "not enough" examples, split by the hop they hold, per core.

`fact + other`: the joined text holds the answer's value, so the fact's
source with another one; `link + other`: the link's source with another one.
Ground truth only labels the rows.

`uv run python experiments/narrow-judged/joined_split.py WORLDS JOINED N CORE...`
"""

import collections
import json
import random
import sys
from pathlib import Path

from docta_orchestrator.search import Hit
from docta_train.predictor import Predictor

ASKED = ("founding year", "elevation", "inhabitants", "members")


def kind(row, asked):
    words = row["excerpts"][0]["body"].replace(".", " ").replace(",", " ").split()
    hop = "fact + other" if asked["answer"] in words else "link + other"
    what = next((a for a in ASKED if a in asked["template"].lower()), "other")
    return hop, f"{hop}, {what}"


def hits(row):
    return [Hit(e["source_id"], e["title"], e["body"], e["reliability"]) for e in row["excerpts"]]


def main(worlds, examples, n, *cores):
    records = map(json.loads, Path(worlds).read_text().splitlines())
    gold = {(r["world_id"], r["question_id"]): r for r in records if r["type"] == "question"}
    rows = [r for r in map(json.loads, Path(examples).read_text().splitlines()) if not r["label"]]
    random.Random(0).shuffle(rows)
    for path in cores:
        core, said = Predictor(Path(path)), collections.defaultdict(lambda: [0, 0])
        for row in rows[: int(n)]:
            asked = gold[row["world_id"], row["question_id"].split("#")[0]]
            enough = core.prob_enough(row["question"], hits(row)) >= 0.5
            for key in kind(row, asked):
                said[key][0] += enough
                said[key][1] += 1
        print(path)
        for key, (accepted, of) in sorted(said.items()):
            print(f"  {key}: {accepted} of {of}")


if __name__ == "__main__":
    main(*sys.argv[1:])
