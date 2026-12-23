"""Each source of a one-hop question's first reading, judged alone, per core.

Confront weighs the sources the Evaluate core judges enough alone. Counted
by what the source holds: the asked fact, a false claim on it, or neither.
Ground truth only labels the rows.

`uv run python experiments/narrow-judged/one_hop_sources.py WORLDS TRACE N CORE...`
"""

import collections
import json
import random
import sys
from pathlib import Path

from docta_orchestrator.models.keyword import compared
from docta_orchestrator.search import Hit
from docta_train.predictor import Predictor


def load(worlds):
    asked, sources = {}, {}
    for r in map(json.loads, Path(worlds).read_text().splitlines()):
        if r["type"] == "question":
            asked[r["world_id"], r["question_id"]] = r
        if r["type"] == "source":
            sources[r["world_id"], r["source_id"]] = r
    return asked, sources


def holds(source, asked):
    need = set(asked["required_facts"])
    if need & set(source["facts"]):
        return "the asked fact"
    lied = {c["fact"] for c in source.get("false_claims") or []}
    return "a false claim on it" if need & lied else "neither"


def sample(asked, trace, n):
    traces = list(map(json.loads, Path(trace).read_text().splitlines()))
    random.Random(0).shuffle(traces)
    by = collections.defaultdict(list)
    for t in traces:
        q = asked[t["world_id"], t["question_id"]]
        if q["hops"] != 1 or not q["answerable"] or compared(t["question"]):
            continue
        rows = by["trap:" + q["trap"] if q.get("trap") else "plain one-hop"]
        if len(rows) < n:
            rows.append((t, q))
    return by


def count(core, by, sources):
    said = collections.defaultdict(lambda: [0, 0])
    for kind, rows in by.items():
        for t, q in rows:
            consult = next(s for s in t["states"] if s["state"] == "consult")
            for e in consult["excerpts"]:
                key = kind, holds(sources[t["world_id"], e["source_id"]], q)
                hit = Hit(e["source_id"], e["title"], e["body"], 1.0)
                said[key][0] += core.prob_enough(t["question"], [hit]) >= 0.5
                said[key][1] += 1
    return said


def main(worlds, trace, n, *cores):
    asked, sources = load(worlds)
    by = sample(asked, trace, int(n))
    for path in cores:
        print(path)
        for (kind, what), (enough, of) in sorted(count(Predictor(Path(path)), by, sources).items()):
            print(f"  {kind}, {what}: enough alone {enough} of {of}")


if __name__ == "__main__":
    main(*sys.argv[1:])
