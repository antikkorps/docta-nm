"""A Read core's exact answer on a val set, per clause asked bare.

Usage (from the worktree that trained the cores):
  uv run python experiments/relation-clauses/by_wording.py READ_VAL SEEN MODEL...
READ_VAL is any Read val.jsonl (not only the one the core was kept on), SEEN
worldgen's templates_seen.json. Only the questions said in no form count, so
a core is read on the same questions whatever forms its own data said.
"""

import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "question-grammar"))

from by_form import said  # noqa: E402
from docta_train.read_data import read_reads  # noqa: E402
from docta_train.reader import ReadPredictor  # noqa: E402
from forms import seen_forms  # noqa: E402


def main(read_val: str, seen: str, *models: str) -> int:
    leads, closes = seen_forms(seen)
    asked = [(e, said(e.question, leads, closes)) for e in read_reads(Path(read_val))]
    bare = [(e, clause) for e, (clause, how) in asked if how == "bare"]
    for model in models:
        core, tally = ReadPredictor(Path(model)), collections.defaultdict(lambda: [0, 0])
        for e, clause in bare:
            # A chain's first hop is read by the bridge head, as in training.
            point = core.bridge if e.head == "bridge" else core.read
            got = point(e.question, e.excerpts)
            for row in (clause, "(all bare questions)"):
                tally[row][0] += (got and got[0]) == e.answer
                tally[row][1] += 1
        print(model, f"n={len(bare)}")
        for clause, (right, n) in sorted(tally.items()):
            print(f"  {clause[:66]:66} {100 * right / n:5.1f}  n={n}")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
