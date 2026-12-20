"""A Read core's exact answer where val's added clause states the fact.

Usage (from the worktree that trained the cores):
  uv run python experiments/relation-clauses/by_clause.py READ_VAL MODEL...
Each example whose answer stands in a sentence written by one of val's
added clauses (worldgen's more_clause_list.rs) is counted under its
relation; every other example with an answer under "other"; the rows are
split by what is read, a final answer or a chain's next name. The clause is
told from the sentence's words, which a hedge, a date or an aside may
stretch; the answer sorts the examples here, no model reads it.
"""

import collections
import re
import sys
from pathlib import Path

from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor

# One mark per relation: the words of val's added clause, with room for a
# hedge before a number and for a date after "in".
ADDED = {
    "founded_in": r"took its charter (in|on)\b",
    "population": r"\bshelters? \D{0,24}\d[\d,]* people\b",
    "based_in": r"\b(has|have) its quarters in\b",
    "born_in": r"\b(has|have) been in the world since\b",
    "lives_in": r"\bstays? at home in\b",
    "member_of": r"\bserves? [A-Z]",
    "elevation": r"\bperched \D{0,24}\d[\d,]* metres above the sea\b",
    "members": r"\bmusters? \D{0,24}\d[\d,]* members\b",
    "height": r"\bstature of .{1,60} comes? to\b|\b(His|Her|Their) stature comes to\b",
}
MARKS = {name: re.compile(mark) for name, mark in ADDED.items()}


def stated(e) -> str:
    """The relation whose added clause wrote the answer's sentence, or "other"."""
    sentences = [s for h in e.excerpts for s in re.split(r"(?<=\.)\s+", h.body)]
    for s in (s for s in sentences if e.answer in s):
        for name, mark in MARKS.items():
            if mark.search(s):
                return name
    return "other"


def main(read_val: str, *models: str) -> int:
    asked = [(e, stated(e)) for e in read_reads(Path(read_val)) if e.answer]
    for model in models:
        core, tally = ReadPredictor(Path(model)), collections.defaultdict(lambda: [0, 0])
        for e, how in asked:
            # A chain's first hop is read by the bridge head; the answer head
            # on it would point at the final answer and count as wrong.
            point = core.bridge if e.head == "bridge" else core.read
            got = point(e.question, e.excerpts)
            tally[how, e.head][0] += (got and got[0]) == e.answer
            tally[how, e.head][1] += 1
        print(model, f"n={len(asked)}")
        for (how, head), (right, n) in sorted(tally.items()):
            print(f"  {how:12} {head:7} {100 * right / n:5.1f}  n={n}")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
