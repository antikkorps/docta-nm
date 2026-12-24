"""The third arm on five seeds against the tour, as the rule reads it.

Medians over the seeds of core_net's scores for each run, the per-seed
figures beside, and the unanswerable two-hop questions core_net and
core_bridge answer on each seed. Ground truth only labels the rows.

`python experiments/narrow-judged/five_seeds.py WORLDS TOUR_SPLIT_DIR ARM_SPLIT_DIR`
where a split dir holds `s1` ... `s5`, each with `scores.json` and the
predictions.
"""

import json
import statistics
import sys
from pathlib import Path

ROWS = (
    ("overall", lambda m: m["overall"]["accuracy"]),
    ("abstention F1", lambda m: m["overall"]["abstention_f1"]),
    ("chains", lambda m: m["by_primitive"]["chain"]["accuracy"]),
    ("retrieve", lambda m: m["by_primitive"]["retrieve"]["accuracy"]),
    ("comparisons", lambda m: m["by_primitive"]["compare"]["accuracy"]),
    ("traps", lambda m: m["traps"]["all"]["accuracy"]),
)


def seeds(split_dir):
    return sorted(p for p in Path(split_dir).glob("s[0-9]*") if (p / "scores.json").exists())


def scores(split_dir):
    """Per row, core_net's figure on each seed, in points."""
    nets = [
        json.loads((s / "scores.json").read_text())["models"]["core_net"] for s in seeds(split_dir)
    ]
    return {name: [100 * pick(m) for m in nets] for name, pick in ROWS}


def unanswerable_two_hop(worlds):
    rows = map(json.loads, Path(worlds).read_text().splitlines())
    return {
        (r["world_id"], r["question_id"])
        for r in rows
        if r["type"] == "question" and r["hops"] == 2 and not r["answerable"]
    }


def answered(predictions, asked):
    rows = map(json.loads, Path(predictions).read_text().splitlines())
    return sum(not r["abstained"] for r in rows if (r["world_id"], r["question_id"]) in asked)


def main(worlds, tour_dir, arm_dir):
    tour, arm = scores(tour_dir), scores(arm_dir)
    print(f"seeds: tour {len(seeds(tour_dir))}, arm {len(seeds(arm_dir))}")
    for name, _ in ROWS:
        t, a = statistics.median(tour[name]), statistics.median(arm[name])
        by_seed = " ".join(f"{x:.1f}" for x in arm[name])
        print(f"{name:14} tour {t:.1f}  arm {a:.1f}  ({a - t:+.1f})  by seed {by_seed}")
    asked = unanswerable_two_hop(worlds)
    print(f"unanswerable two-hop answered, of {len(asked)}: core_net, core_bridge")
    for seed in seeds(arm_dir):
        net, bridge = (answered(seed / f"{m}.jsonl", asked) for m in ("core_net", "core_bridge"))
        print(f"  {seed.name}: {net} {bridge}  {'no more' if net <= bridge else 'MORE'}")


if __name__ == "__main__":
    main(*sys.argv[1:])
