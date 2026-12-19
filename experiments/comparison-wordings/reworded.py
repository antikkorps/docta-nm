"""val's comparisons asked again in other wordings, the excerpts unchanged.

Usage: uv run python experiments/comparison-wordings/reworded.py VAL CHECKPOINT...
(from the commit that trained the core). val asks "Of A or B, which ...?".
Here the same two names and the same excerpts are read under each wording
train shows: where a core fails on val's wording and not on these, what it
lacks is the wording; where it fails on these too, it is the reading.
"""

import collections
import re
import sys
from pathlib import Path

from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor

WORDINGS = {
    "val": "Of {s} or {o}, {w} {c}?",
    "seen 1": "{W} {c}, {s} or {o}?",
    "seen 2": "{s} or {o}: {w} {c}?",
    "seen 3": "Tell me {w} {c}: {s} or {o}?",
    "added 1": "I wonder whether {s} or {o} {c}: which one?",
    "added 2": "My question concerns {s} or {o}: which one {c}?",
    "added 3": "One {c}, {s} or {o}: {w}?",
}
VAL = re.compile(r"Of (?P<s>.+) or (?P<o>.+), (?P<w>which|who) (?P<c>.+)\? (?P<asked>.+)")


def comparisons(path: Path) -> list[tuple]:
    """(example, its question's parts) for val's comparisons."""
    found = ((e, VAL.fullmatch(e.question)) for e in read_reads(path))
    return [(e, m.groupdict()) for e, m in found if m]


def tally(core: ReadPredictor, cases: list[tuple]) -> dict:
    """Right answers by (wording, place of the asked option), with totals."""
    right, total = collections.Counter(), collections.Counter()
    for e, parts in cases:
        place = "first" if parts["asked"] == parts["s"] else "second"
        for name, template in WORDINGS.items():
            text = template.format(**parts, W=parts["w"].capitalize())
            got = core.read(f"{text} {parts['asked']}", e.excerpts)
            total[(name, place)] += 1
            right[(name, place)] += bool(got) and got[0] == e.answer
    return {key: 100 * right[key] / total[key] for key in total}


def main(argv: list[str]) -> int:
    cases = comparisons(Path(argv[0]))
    print(f"{len(cases)} examples")
    for checkpoint in argv[1:]:
        shares = tally(ReadPredictor(Path(checkpoint)), cases)
        print(checkpoint)
        for name in WORDINGS:
            first, second = shares[(name, "first")], shares[(name, "second")]
            print(f"  {name:8s} asked first {first:5.1f}   asked second {second:5.1f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
