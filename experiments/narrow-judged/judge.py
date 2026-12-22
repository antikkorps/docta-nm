"""How an Evaluate core judges a file of examples, by label.

`uv run python experiments/narrow-judged/judge.py EXAMPLES CORE... [N]`
"""

import collections
import random
import sys
from pathlib import Path

from docta_train.evaluate_data import read_examples
from docta_train.predictor import Predictor


def main(examples, *rest):
    n = int(rest[-1]) if rest[-1].isdigit() else 2000
    rows = collections.defaultdict(list)
    for e in read_examples(Path(examples)):
        rows[e.label].append(e)
    for path in (p for p in rest if not p.isdigit()):
        core = Predictor(Path(path))
        said = []
        for label, cases in sorted(rows.items()):
            sample = random.Random(0).sample(cases, min(n, len(cases)))
            enough = sum(core.prob_enough(e.question, list(e.excerpts)) >= 0.5 for e in sample)
            said.append(f"label {label}: enough {enough} of {len(sample)}")
        print(f"{path.split('/runs/')[1]}: " + "; ".join(said))


if __name__ == "__main__":
    main(*sys.argv[1:])
