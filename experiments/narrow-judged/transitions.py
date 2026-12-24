"""Arm against tour, the same answerable chains, one seed: where they went.

For one model, counts each (tour outcome, arm outcome) pair, then the
Evaluate verdicts of both runs on the chains the tour had right and the arm
has not: E enough, n not enough, w a warning raised. Ground truth only
labels the rows.

`python experiments/narrow-judged/transitions.py WORLDS TOUR_DIR ARM_DIR MODEL SEED`
"""

import collections
import json
import sys
from pathlib import Path


def chains(worlds):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    return {
        (r["world_id"], r["question_id"]): r
        for r in rows
        if r["type"] == "question" and r["primitive"] == "chain" and r["answerable"]
    }


def load(run, kind, seed, model):
    rows = map(json.loads, Path(run, kind, "val", seed, f"{model}.jsonl").read_text().splitlines())
    return {(r["world_id"], r["question_id"]): r for r in rows}


def outcome(prediction, asked):
    if prediction["abstained"]:
        return "abstained"
    same = str(prediction["answer"]).strip().lower() == str(asked["answer"]).strip().lower()
    return "right" if same else "wrong"


def verdicts(trace):
    judged = [s for s in trace["states"] if s["state"] == "evaluate"]
    marks = (("E" if s["enough"] else "n", "w" if s.get("warning") else "") for s in judged)
    return "".join(verdict + warned for verdict, warned in marks)


def main(worlds, tour, arm, model, seed):
    gold = chains(worlds)
    said = {run: load(run, "loop", seed, model) for run in (tour, arm)}
    read = {run: load(run, "traces", seed, model) for run in (tour, arm)}
    pairs, lost = collections.Counter(), collections.Counter()
    for key, asked in gold.items():
        before, after = outcome(said[tour][key], asked), outcome(said[arm][key], asked)
        pairs[before, after] += 1
        if before == "right" and after != "right":
            lost[after, verdicts(read[tour][key]), verdicts(read[arm][key])] += 1
    for (before, after), n in sorted(pairs.items()):
        print(f"tour {before:9} arm {after:9} {n}")
    print("tour right, arm not: arm outcome, tour verdicts, arm verdicts")
    for (after, was, now), n in lost.most_common(12):
        print(f"  {after:9} {was:6} {now:6} {n}")


if __name__ == "__main__":
    main(*sys.argv[1:6])
