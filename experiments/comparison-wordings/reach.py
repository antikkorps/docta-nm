"""How many of train's comparisons reach Read's examples, wording by wording.

Usage: python experiments/comparison-wordings/reach.py WORLDS_TRAIN READ_TRAIN [SEEN]
SEEN is worldgen's templates_seen.json: with it, the run fails when an added
wording reaches Read more than FLOOR points under the weakest seen wording
of its predicate.
Read only learns from the excerpts Evaluate's label calls enough, and the
excerpts come from a search on the question's own words: a wording that
searched worse would be thinner in Read's data than its share of train.
"""

import collections
import json
import sys

FLOOR = 5.0  # points


def comparisons(worlds: str) -> dict[tuple[str, str], str]:
    """(world, question) → template, for the answerable comparisons."""
    out = {}
    with open(worlds, encoding="utf-8") as lines:
        for line in lines:
            q = json.loads(line)
            if q.get("type") == "question" and q["primitive"] == "compare":
                out[(q["world_id"], q["question_id"])] = q["template"]
    return out


def reached(read: str) -> collections.Counter:
    """(world, question) → Read examples built from it (one per option)."""
    with open(read, encoding="utf-8") as lines:
        return collections.Counter(
            (e["world_id"], e["question_id"]) for e in map(json.loads, lines)
        )


def thin(share: dict[str, float], seen_path: str) -> list[str]:
    """The added wordings under their predicate's weakest seen one by FLOOR."""
    with open(seen_path, encoding="utf-8") as f:
        seen = json.load(f)
    out = []
    for pred, three in seen["comparisons"].items():
        least = min(share[t] for t in three)
        out += [t for t in seen["more_comparisons"][pred] if share.get(t, 0.0) < least - FLOOR]
    return out


def main(argv: list[str]) -> int:
    asked, examples = comparisons(argv[0]), reached(argv[1])
    total, kept = collections.Counter(), collections.Counter()
    for key, template in asked.items():
        total[template] += 1
        kept[template] += examples[key] == 2
    share = {t: 100 * kept[t] / total[t] for t in total}
    for template in sorted(total):
        print(f"{share[template]:5.1f} %  {kept[template]:5d} of {total[template]:5d}  {template}")
    under = thin(share, argv[2]) if len(argv) > 2 else []
    for template in under:
        print(f"too thin: {template}")
    return 1 if under else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
