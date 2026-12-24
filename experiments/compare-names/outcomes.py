"""What each run does with comparisons, answerable or not.

Per predictions file: the answerable comparisons right, wrong and abstained
on, and how many unanswerable questions shaped as a comparison are
answered. Ground truth only labels the rows.

`python experiments/compare-names/outcomes.py WORLDS PREDICTIONS...`
"""

import collections
import json
import sys
from pathlib import Path

from docta_orchestrator.models.keyword import compared


def rows(path):
    return map(json.loads, Path(path).read_text().splitlines())


def norm(text):
    return " ".join(str(text).lower().split())


def comparisons(worlds):
    """Each question shaped as a comparison, by world and id."""
    asked = (r for r in rows(worlds) if r["type"] == "question")
    return {(r["world_id"], r["question_id"]): r for r in asked if compared(r["text"])}


def outcome(asked, said):
    if not asked["answerable"]:
        return "unanswerable abstained" if said["abstained"] else "unanswerable answered"
    if said["abstained"]:
        return "abstained"
    return "right" if norm(said["answer"]) == norm(asked["answer"]) else "wrong"


def main(worlds, *predictions):
    asked = comparisons(worlds)
    for path in predictions:
        count = collections.Counter()
        for said in rows(path):
            q = asked.get((said["world_id"], said["question_id"]))
            if q is not None:
                count[outcome(q, said)] += 1
        print(path)
        print("  " + ", ".join(f"{k} {v}" for k, v in sorted(count.items())))


if __name__ == "__main__":
    main(*sys.argv[1:])
