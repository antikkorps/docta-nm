"""What should the Evaluate core judge before a second reading is stated?

Replays, on what the loop gathered (its traces), the two-hop questions where
core_net warned, read again and abstained. The second reading is played once;
only the excerpts handed to the Evaluate core change:

- `beyond`: the bridge's sentences alone (what the first measure did);
- `all read`: everything gathered (what let the first answer through);
- `link + bridge`: every sentence naming the bridge, its link included.

Ground truth only scores and splits the rows (answerable or not).

`uv run python experiments/subject-net/judged.py WORLDS TRACE EVALUATE READ [N]`
"""

import collections
import json
import random
import sys
from pathlib import Path

from docta_orchestrator.models.keyword import capitalised_words
from docta_orchestrator.search import Hit
from docta_train.predictor import Predictor
from docta_train.reader import ReadPredictor
from probe import holds, naming

THRESHOLD = 0.5


def gathered(trace):
    """Every excerpt the loop consulted, once each, in the order met."""
    seen = {}
    for state in trace["states"]:
        for e in state.get("excerpts", []) if state["state"] == "consult" else []:
            seen.setdefault(e["source_id"], Hit(e["source_id"], e["title"], e["body"], 1.0))
    return list(seen.values())


def warned(worlds, traces):
    """Abstained two-hop questions whose last evaluation warned and read again."""
    gold = {}
    for r in map(json.loads, Path(worlds).read_text().splitlines()):
        if r["type"] == "question" and r["hops"] == 2 and r["primitive"] != "compare":
            gold[r["world_id"], r["question_id"]] = r
    for t in map(json.loads, Path(traces).read_text().splitlines()):
        asked = gold.get((t["world_id"], t["question_id"]))
        last = [s for s in t["states"] if s["state"] == "evaluate"][-1:]
        again = last and "read again" in last[0].get("warning", "")
        if asked and again and t["decision"]["abstained"]:
            yield t, asked


def replay(core, reader, trace, asked):
    """The second reading's outcome under each judgment, or None if no replay."""
    q, read = trace["question"], gathered(trace)
    subject = set(capitalised_words(q))
    bridge = reader.bridge(q, read)
    if not bridge or set(bridge[0].split()) & subject or not holds(naming(read, subject), bridge):
        return None
    name = set(bridge[0].split())
    about, beyond = naming(read, name), naming(read, name, without=frozenset(subject))
    second = reader.read(q, beyond) if beyond else None
    if not second or second[0] == bridge[0]:
        return dict.fromkeys(("beyond", "all read", "link + bridge"), "abstains")
    said = "right" if second[0] == str(asked["answer"]) else "wrong"
    judged = {"beyond": beyond, "all read": read, "link + bridge": about}
    return {
        k: said if core.prob_enough(q, hits) >= THRESHOLD else "abstains"
        for k, hits in judged.items()
    }


def main(worlds, traces, evaluate, read, n="400"):
    core, reader = Predictor(Path(evaluate)), ReadPredictor(Path(read))
    cases = collections.defaultdict(list)
    for t, asked in warned(worlds, traces):
        cases["answerable" if asked["answerable"] else "no source answers"].append((t, asked))
    for label, rows in sorted(cases.items()):
        sample = random.Random(0).sample(rows, min(int(n), len(rows)))
        counts = collections.defaultdict(collections.Counter)
        for t, asked in sample:
            for judgment, outcome in (replay(core, reader, t, asked) or {}).items():
                counts[judgment][outcome] += 1
        print(f"{label}: {len(rows)} warned and abstained, {len(sample)} replayed")
        for judgment, c in counts.items():
            print(f"  judged on {judgment:14} {dict(sorted(c.items()))}")


if __name__ == "__main__":
    main(*sys.argv[1:])
