"""What a Read core copies on val's comparisons: the asked option's value,
the other option's, or something else.

Usage: uv run python experiments/comparison-wordings/diagnose.py VAL CHECKPOINT...
VAL is Read's val file (twins/val.jsonl). The answer only scores the reading.
"""

import collections
import sys
from pathlib import Path

from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor

KINDS = ("right", "other option", "else", "none")


def comparisons(path: Path) -> list[tuple]:
    """Each comparison as (asked, other): the same question, one per option."""
    by_question = collections.defaultdict(list)
    for e in read_reads(path):
        if "? " in e.question and " or " in e.question:
            by_question[(e.world_id, e.question_id)].append(e)
    two = [pair for pair in by_question.values() if len(pair) == 2]
    return [p for a, b in two for p in ((a, b), (b, a))]


def kind(word: str | None, asked, other) -> str:
    if word is None:
        return "none"
    if word == asked.answer:
        return "right"
    return "other option" if word == other.answer else "else"


def tally(core: ReadPredictor, pairs: list[tuple]) -> dict:
    """Counts by (comparison, place of the asked option in the question)."""
    counts = collections.defaultdict(collections.Counter)
    for asked, other in pairs:
        body, name = asked.question.rsplit("? ", 1)
        place = "first" if body.startswith(f"Of {name} or ") else "second"
        got = core.read(asked.question, asked.excerpts)
        counts[(body.split(", ", 1)[1], place)][kind(got and got[0], asked, other)] += 1
    return counts


def main(argv: list[str]) -> int:
    pairs = comparisons(Path(argv[0]))
    for checkpoint in argv[1:]:
        print(checkpoint)
        counts = tally(ReadPredictor(Path(checkpoint)), pairs)
        for (stem, place), c in sorted(counts.items()):
            n = sum(c.values())
            shares = "  ".join(f"{k} {100 * c[k] / n:5.1f}" for k in KINDS)
            print(f"  {stem:32s} asked {place:6s} n={n:4d}  {shares}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
