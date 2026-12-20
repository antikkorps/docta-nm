"""A val wording's exact answer by how the source states the fact asked.

Usage (from the worktree that trained the cores):
  uv run python experiments/question-grammar/by_sentence.py READ_VAL WORDING MODEL...
WORDING is a piece of a one-hop question ("is the seat of"). Each example
is sorted by the sentence that holds both the question's name and the
answer: whether it says a word of the question again (an echo: "seat"),
and which of the two names comes first. The answer sorts the examples
here; no model reads it.
"""

import collections
import re
import sys
from pathlib import Path

from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor

NAME = re.compile(r"[A-Z][a-z]+(?: [A-Z][a-z]+)*")
WORD = re.compile(r"[a-z]{4,}")


def stated(e) -> str:
    """How the excerpts state the fact, for the question's last name."""
    subject = NAME.findall(e.question)[-1]
    sentences = [s for h in e.excerpts for s in re.split(r"(?<=\.)\s+", h.body)]
    both = [s for s in sentences if subject in s and e.answer in s]
    if not both:
        return "no sentence names both"
    asked = set(WORD.findall(e.question.lower())) - set(WORD.findall(subject.lower()))
    said = set(WORD.findall(NAME.sub("", both[0]).lower()))
    echo = "echo " + "+".join(sorted(asked & said)) if asked & said else "no echo"
    order = "answer first" if both[0].find(e.answer) < both[0].find(subject) else "subject first"
    return f"{echo}, {order}"


def main(read_val: str, wording: str, *models: str) -> int:
    asked = [(e, stated(e)) for e in read_reads(Path(read_val)) if wording in e.question]
    for model in models:
        core, tally = ReadPredictor(Path(model)), collections.defaultdict(lambda: [0, 0])
        for e, how in asked:
            got = core.read(e.question, e.excerpts)
            tally[how][0] += (got and got[0]) == e.answer
            tally[how][1] += 1
        print(model, f"n={len(asked)}")
        for how, (right, n) in sorted(tally.items(), key=lambda kv: -kv[1][1]):
            print(f"  {how:44} {100 * right / n:5.1f}  n={n}")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
