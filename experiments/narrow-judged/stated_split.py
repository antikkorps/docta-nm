"""The stated "not enough" examples, split by the cues they hold, per core.

`both`: the subject is named and the asked kind of fact is stated of
another, the one "no" that asks to tie the fact to the subject. Ground truth
only labels the rows.

`uv run python experiments/narrow-judged/stated_split.py WORLDS STATED N CORE...`
"""

import collections
import random
import sys
from pathlib import Path

from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.keyword import capitalised_words
from docta_train.evaluate_data import read_examples
from docta_train.predictor import Predictor
from docta_train.stated_examples import stating


def cues(example, said):
    hit = example.excerpts[0]
    alike = hit.source_id in said[example.world_id, example.question_id.split("#")[0]][1]
    subject = set(capitalised_words(example.question)) & set(capitalised_words(hit.body))
    return "both" if alike and subject else "subject only" if subject else "kind only"


def main(worlds, examples, n, *cores):
    said = stating(r for _, r in read_records(Path(worlds)))
    rows = collections.defaultdict(list)
    for e in read_examples(Path(examples)):
        if not e.label:
            rows[cues(e, said)].append(e)
    for path in cores:
        core, out = Predictor(Path(path)), []
        for kind, cases in sorted(rows.items()):
            sample = random.Random(0).sample(cases, min(int(n), len(cases)))
            enough = sum(core.prob_enough(e.question, list(e.excerpts)) >= 0.5 for e in sample)
            out.append(f"{kind}: enough {enough} of {len(sample)}")
        print(f"{path}: " + "; ".join(out))


if __name__ == "__main__":
    main(*sys.argv[1:])
