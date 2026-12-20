"""How many of train's answerable questions reach Read's examples, form by form.

Usage: python experiments/question-grammar/reach.py WORLDS_TRAIN READ_TRAIN SEEN
SEEN is worldgen's templates_seen.json. The run fails when a lead or a close
reaches Read more than FLOOR points under the bare questions of the same
primitive.
Read only learns from the excerpts Evaluate's label calls enough, and the
excerpts come from a search on the question's own words: a form that searched
worse would be thinner in Read's data than its share of train
(experiments/comparison-wordings, where a wording of the sources' words lost
20 to 46 points).
"""

import collections
import json
import sys

from forms import form, seen_forms

FLOOR = 5.0  # points
TWIN = "~twin:"


def asked(worlds: str, leads: list[str], closes: list[str]) -> dict:
    """(world, question) → (primitive, lead, close), answerable questions."""
    out = {}
    with open(worlds, encoding="utf-8") as lines:
        for q in map(json.loads, lines):
            if q.get("type") == "question" and q["answerable"]:
                key = (q["world_id"], q["question_id"])
                out[key] = (q["primitive"], *form(q["text"], leads, closes))
    return out


def reached(read: str) -> set:
    with open(read, encoding="utf-8") as lines:
        return {
            (e["world_id"], e["question_id"])
            for e in map(json.loads, lines)
            if TWIN not in e["question_id"]
        }


def shares(questions: dict, got: set) -> dict[tuple[str, str], tuple[float, int]]:
    """(primitive, part) → (share reaching Read, questions); part is a lead,
    a close, or "bare" for a question said in no form."""
    tally: dict = collections.defaultdict(lambda: [0, 0])
    for key, (primitive, lead, close) in questions.items():
        for part in [lead, close] if lead or close else ["bare"]:
            if part:
                tally[primitive, part][0] += key in got
                tally[primitive, part][1] += 1
    return {k: (100 * r / n, n) for k, (r, n) in sorted(tally.items())}


def main(worlds: str, read: str, seen: str) -> int:
    found = shares(asked(worlds, *seen_forms(seen)), reached(read))
    thin = []
    for (primitive, part), (share, n) in found.items():
        floor = found[primitive, "bare"][0] - FLOOR
        print(f"{primitive:10} {part!r:26} {share:5.1f}  n={n}")
        if share < floor:
            thin.append(f"{primitive} {part!r}: {share:.1f} under {floor:.1f}")
    print("\n".join(thin) if thin else "every form within the floor")
    return 1 if thin else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
