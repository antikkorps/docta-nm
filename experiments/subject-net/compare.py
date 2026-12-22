"""The second judgment's five-seed measure: control, then the rule's numbers.

Control: core_read and core_bridge must answer every question the same in
both runs. Then core_net, without (the tour) and with the second judgment:
chain accuracy, overall accuracy, abstention F1, and the share of
unanswerable two-hop questions answered. Ground truth only scores.

`uv run python experiments/subject-net/compare.py WORLDS TOUR_LOOP NEW_LOOP [seeds]`
(the two loop folders of one split, each holding s1..s5)
"""

import json
import statistics
import sys
from pathlib import Path

KEPT = ("abstained", "answer", "cited_sources", "exit")


def decisions(path):
    rows = map(json.loads, Path(path).read_text().splitlines())
    return {(r["world_id"], r["question_id"]): tuple(str(r[k]) for k in KEPT) for r in rows}


def unanswerable_two_hop(worlds):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    return {
        (r["world_id"], r["question_id"])
        for r in rows
        if r["type"] == "question" and r["hops"] == 2 and not r["answerable"]
    }


def measures(folder, hard):
    net = json.loads((folder / "scores.json").read_text())["models"]["core_net"]
    said = decisions(folder / "core_net.jsonl")
    answered = sum(said[k][0] == "False" for k in hard)
    return (
        100 * net["by_primitive"]["chain"]["accuracy"],
        100 * net["overall"]["accuracy"],
        100 * net["overall"]["abstention_f1"],
        100 * answered / len(hard),
    )


def main(worlds, tour, new, seeds="12345"):
    hard, rows = unanswerable_two_hop(worlds), []
    for k in seeds:
        a, b = Path(tour) / f"s{k}", Path(new) / f"s{k}"
        for model in ("core_read", "core_bridge"):
            before, after = decisions(a / f"{model}.jsonl"), decisions(b / f"{model}.jsonl")
            differ = sum(before[q] != after.get(q) for q in before) + len(after.keys() - before)
            print(f"s{k} control {model}: {differ} of {len(before)} questions differ")
        rows.append((measures(a, hard), measures(b, hard)))
    names = ("chain", "overall", "abstention F1", "unanswerable two-hop answered")
    for i, name in enumerate(names):
        without, with_ = [r[0][i] for r in rows], [r[1][i] for r in rows]
        by_seed = ", ".join(f"{x:.1f} → {y:.1f}" for x, y in zip(without, with_, strict=True))
        medians = f"{statistics.median(without):.1f} → {statistics.median(with_):.1f}"
        print(f"{name}: {by_seed}; median {medians}")


if __name__ == "__main__":
    main(*sys.argv[1:])
