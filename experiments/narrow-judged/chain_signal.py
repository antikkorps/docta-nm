"""Two ways for the loop to tell a chain, counted on first readings, per kind.

`pointer`: the Read core points at a bridge. `net`: the net's own test, the
answer read is not said of the subject and a bridge is pointed at. Also what
Confront's per-source judgment still disputes where the net's test does not
fire. Ground truth only labels the rows.

`uv run python experiments/narrow-judged/chain_signal.py WORLDS TRACE READER N EVALUATE...`
"""

import collections
import json
import random
import sys
from pathlib import Path

from docta_orchestrator.models.keyword import compared
from docta_orchestrator.search import Hit
from docta_train.confront_core import ReadConfrontedNetModel
from docta_train.predictor import Predictor
from docta_train.read_model import stated
from docta_train.reader import ReadPredictor


def kind(asked, question):
    if asked.get("trap"):
        return "trap:" + asked["trap"]
    if compared(question):  # the unanswerable comparisons too
        return "compare"
    return f"{asked['hops']}-hop " + ("answerable" if asked["answerable"] else "unanswerable")


def first_reading(trace):
    consult = next(s for s in trace["states"] if s["state"] == "consult")
    return [Hit(e["source_id"], e["title"], e["body"], 1.0) for e in consult["excerpts"]]


def sample(worlds, trace, n):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    gold = {(r["world_id"], r["question_id"]): r for r in rows if r["type"] == "question"}
    traces = list(map(json.loads, Path(trace).read_text().splitlines()))
    random.Random(0).shuffle(traces)
    by = collections.defaultdict(list)
    for t in traces:
        rows = by[kind(gold[t["world_id"], t["question_id"]], t["question"])]
        if len(rows) < n:
            rows.append(t)
    return by


def count(model, traces):
    c = collections.Counter()
    for t in traces:
        q, read = t["question"], first_reading(t)
        first = None if compared(q) else model.reader.read(q, read)
        net = bool(first and stated(first[0]) and model.unchecked(q, read, first))
        dispute = bool(model.disputed(q, read))
        c["pointer"] += not compared(q) and model.next_name(q, read) is not None
        c["net"] += net
        c["dispute"] += dispute
        c["dispute where net is silent"] += dispute and not net
    return c


def main(worlds, trace, reader, n, *cores):
    by = sample(worlds, trace, int(n))
    read = ReadPredictor(Path(reader))
    for core in cores:
        model = ReadConfrontedNetModel(Predictor(Path(core)), read, 0.5)
        print(core)
        for name, traces in sorted(by.items()):
            found = ", ".join(f"{k} {v}" for k, v in count(model, traces).items())
            print(f"  {name}: {len(traces)} rows, {found}")


if __name__ == "__main__":
    main(*sys.argv[1:])
