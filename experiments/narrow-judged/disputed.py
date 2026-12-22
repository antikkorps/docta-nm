"""How often Confront sees a dispute on a two-hop question, per Evaluate core.

`--confront read` has the Evaluate core judge each source alone, unless
`split_chain` knows the chain's wording. This replays that judgment on what
the loop read first (the traces of any run on the same data), with each
core given. Ground truth only labels the rows.

`uv run python experiments/narrow-judged/disputed.py WORLDS TRACE READER N EVALUATE...`
"""

import json
import random
import sys
from pathlib import Path

from docta_orchestrator.models.decompose import split_chain
from docta_orchestrator.search import Hit
from docta_train.confront_core import ReadConfrontedNetModel
from docta_train.predictor import Predictor
from docta_train.reader import ReadPredictor

COUNTS = ("rows", "chain seen by split_chain", "dispute", "sources enough alone")


def two_hop(worlds):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    return {
        (r["world_id"], r["question_id"]): r["answerable"]
        for r in rows
        if r["type"] == "question" and r["hops"] == 2 and r["primitive"] != "compare"
    }


def first_reading(trace):
    consult = next(s for s in trace["states"] if s["state"] == "consult")
    return [Hit(e["source_id"], e["title"], e["body"], 1.0) for e in consult["excerpts"]]


def count(model, rows, gold):
    counts = {True: [0, 0, 0, 0], False: [0, 0, 0, 0]}
    for trace in rows:
        q, read = trace["question"], first_reading(trace)
        n = counts[gold[trace["world_id"], trace["question_id"]]]
        n[0] += 1
        n[1] += bool(split_chain(q))
        n[2] += bool(model.disputed(q, read))
        n[3] += sum(model.core.prob_enough(q, [hit]) >= model.threshold for hit in read)
    return counts


def main(worlds, trace, reader, n, *cores):
    gold = two_hop(worlds)
    rows = [t for t in map(json.loads, Path(trace).read_text().splitlines())]
    rows = [t for t in rows if (t["world_id"], t["question_id"]) in gold]
    random.Random(0).shuffle(rows)
    read = ReadPredictor(Path(reader))
    for core in cores:
        model = ReadConfrontedNetModel(Predictor(Path(core)), read, 0.5)
        print(core)
        for answerable, found in count(model, rows[: int(n)], gold).items():
            label = "answerable" if answerable else "unanswerable"
            named = zip(COUNTS, found, strict=True)
            print(f"  {label}: " + ", ".join(f"{k} {v}" for k, v in named))


if __name__ == "__main__":
    main(*sys.argv[1:])
