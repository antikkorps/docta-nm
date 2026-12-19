"""What a Read core reads when it is wrong on one of val's wordings.

Usage (from the worktree that trained the cores):
  uv run python experiments/question-grammar/wrong.py READ_VAL WORLDS_VAL WORDING MODEL...
WORDING is a piece of the question ("is the seat of"). For each wrong
answer, the world's ground truth tells what the word read is: the value of
another fact about the subject, a fact about someone else, the subject's
own name, or nothing the world states. Ground truth sorts the answers
here; no model reads it.
"""

import collections
import json
import sys
from pathlib import Path

from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor


def worlds(path: str) -> dict[str, dict]:
    """world → its names by id and its facts."""
    out = {}
    with open(path, encoding="utf-8") as lines:
        for r in map(json.loads, lines):
            if r["type"] == "world":
                names = {e["id"]: e["name"] for e in r["entities"]}
                out[r["world_id"]] = {"names": names, "facts": r["facts"]}
    return out


def what(word: str | None, question: str, world: dict) -> str:
    """What the word read is, in the world the question is asked in."""
    if word is None:
        return "nothing read"
    names = world["names"]
    if any(word in name.split() for name in names.values() if name in question):
        return "the subject's own name"
    for f in world["facts"]:
        value = names.get(f["obj"], str(f["obj"])) if isinstance(f["obj"], str) else str(f["obj"])
        if word in value.split():
            whose = "the subject" if names[f["subj"]] in question else "another entity"
            return f"{f['pred']} of {whose}"
    return "a subject's name" if any(word in n.split() for n in names.values()) else "else"


def main(read_val: str, worlds_val: str, wording: str, *models: str) -> int:
    world = worlds(worlds_val)
    asked = [e for e in read_reads(Path(read_val)) if wording in e.question]
    for model in models:
        core, counts = ReadPredictor(Path(model)), collections.Counter()
        for e in asked:
            got = core.read(e.question, e.excerpts)
            word = got and got[0]
            counts["right" if word == e.answer else what(word, e.question, world[e.world_id])] += 1
        print(model, f"n={len(asked)}")
        for kind, n in counts.most_common():
            print(f"  {kind:40} {100 * n / len(asked):5.1f}  ({n})")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
