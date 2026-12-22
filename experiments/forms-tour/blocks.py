"""Where the answerable chains that end as not found stop, from the traces.

Two blocks, as in the subject net's diagnosis: no name is searched after the
first evaluation; or a name is searched and read, no warning is ever raised,
and the Evaluate core never says enough. Also counts the unanswerable two-hop
questions each model answers. Ground truth only labels the rows.

`python experiments/forms-tour/blocks.py WORLDS TRACES_DIR [MODEL...]`
"""

import collections
import json
import sys
from pathlib import Path


def questions(worlds):
    gold = {}
    for r in map(json.loads, Path(worlds).read_text().splitlines()):
        if r["type"] == "question" and r["hops"] == 2 and r["primitive"] != "compare":
            gold[r["world_id"], r["question_id"]] = r
    return gold


def block(trace):
    """Which block an abstained chain falls in."""
    dug = any(s["state"] == "plan" and s["round"] > 1 and s["queries"] for s in trace["states"])
    warned = any(s.get("warning") for s in trace["states"] if s["state"] == "evaluate")
    if not dug:
        return "no name searched" if not warned else "warned, no name searched"
    return "dug, warned" if warned else "dug, never enough"


def count(gold, traces):
    blocks, by_template, answered = collections.Counter(), collections.Counter(), 0
    chains = sum(r["answerable"] for r in gold.values())
    for t in map(json.loads, Path(traces).read_text().splitlines()):
        asked = gold.get((t["world_id"], t["question_id"]))
        if asked is None:
            continue
        if not asked["answerable"]:
            answered += not t["decision"]["abstained"]
        elif t["decision"]["abstained"]:
            blocks[block(t)] += 1
            if block(t) == "dug, never enough":
                by_template[asked["template"]] += 1
    return chains, len(gold) - chains, blocks, by_template, answered


def main(worlds, traces, *models):
    gold = questions(worlds)
    for model in models or ("core_net",):
        chains, unanswerable, blocks, by_template, answered = count(
            gold, Path(traces) / f"{model}.jsonl"
        )
        print(f"{model}: {chains} answerable chains, {sum(blocks.values())} not found")
        for name, n in blocks.most_common():
            print(f"  {name}: {n} ({100 * n / chains:.1f} %)")
        print(f"  unanswerable two-hop answered: {answered} of {unanswerable}")
        for template, n in by_template.most_common(6):
            print(f"    never enough, {template}: {n}")


if __name__ == "__main__":
    main(*sys.argv[1:])
