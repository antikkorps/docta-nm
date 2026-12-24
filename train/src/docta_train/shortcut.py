"""Question shape: what the label would look like to a core that never reads.

A single search is enough far more often for some question templates than for
others (a chain question rarely finds both hops at once). A core can then score
well by recognising the template and ignoring the excerpts. The shape is the
question with its names and numbers hidden, so it is the template a core could
learn; balancing labels within each shape removes that shortcut from training,
and `shape_accuracy` measures what it would have been worth.
"""

import random
import re
from collections import Counter, defaultdict
from collections.abc import Sequence

from docta_train.evaluate_data import Example

# Invented names are the only capitalised words besides a question's first
# one, which is hidden too: two templates that differed only by their opening
# word would share a shape (none do today; see worldgen's phrasings.rs).
NAME = re.compile(r"\b[A-Z][a-z]+\b")
NUMBER = re.compile(r"\d+")
CF_ROUND = re.compile(r"#cf([12])$")  # see docta_train.counterfactual
NARROW = "#narrow"  # see docta_train.narrow_examples
SINGLE = "#single"  # see docta_train.single_examples
JOINED = "#joined"  # see docta_train.single_examples
STATED = "#stated"  # see docta_train.stated_examples


def shape(question: str) -> str:
    return NUMBER.sub("#", NAME.sub("_", question))


def corpus(e: Example) -> str:
    return "delex" if e.world_id.startswith("delex_") else "worlds"


def balance(examples: Sequence[Example], seed: int) -> list[Example]:
    """Per corpus, shape and round, as many enough as not enough: the
    minority label is kept whole, the majority one sampled down. Shapes with
    a single label go, since their label is the shape. Corpora apart, or a
    shape both share would tie the label to the corpus; rounds apart, or the
    excerpt count a dig adds would tell the label. One draw per group, so
    adding a corpus leaves the other's sample as it was. A counterfactual
    copy kept keeps its original. Order is kept."""
    groups: dict[tuple[str, str, int, bool], list[int]] = defaultdict(list)
    for i, (e, r) in enumerate(zip(examples, rounds(examples), strict=True)):
        groups[(corpus(e), shape(e.question), r, e.label)].append(i)
    twin = originals(examples)
    kept: list[int] = []
    for c, s, r in sorted({(c, s, r) for c, s, r, _ in groups}):
        yes, no = groups[(c, s, r, True)], groups[(c, s, r, False)]
        n = min(len(yes), len(no))
        rng = random.Random(f"{seed}:{c}:{s}:{r}")
        if not any(i in twin for i in no):  # as every arm before was drawn
            kept += rng.sample(yes, n) + rng.sample(no, n)
            continue
        drawn_no = rng.sample(no, n)
        kept += drawn_yes(yes, [twin[i] for i in drawn_no if i in twin], n, rng) + drawn_no
    return [examples[i] for i in sorted(kept)]


def drawn_yes(yes: list[int], forced: list[int], n: int, rng: random.Random) -> list[int]:
    """`n` of `yes`, the originals of the kept copies among them: a copy
    teaches only beside its original (experiments/joined-pairs)."""
    rest = sorted(set(yes) - set(forced))
    return forced + rng.sample(rest, n - len(forced))


def originals(examples: Sequence[Example]) -> dict[int, int]:
    """Index of each counterfactual copy (`q7#cf2`) -> index of its original,
    the same question in the same round."""
    at = {
        (e.world_id, e.question_id, r): i
        for i, (e, r) in enumerate(zip(examples, rounds(examples), strict=True))
    }
    out = {}
    for (w, q, r), i in at.items():
        base, sep, _ = q.partition("#cf")
        if sep and (w, base, r) in at:
            out[i] = at[(w, base, r)]
    return out


def rounds(examples: Sequence[Example]) -> list[int]:
    """1 for a question's first example, 2 for the one after its dig. Reads
    the input order, so examples must keep the order build_examples wrote.
    A counterfactual copy says its source's round in its id (`q7#cf2`):
    balanced with its own round, its excerpt count tells nothing. A narrow
    example (`q7#narrow`) is a round of its own, 3: cut to a bridge's
    sentences, it is balanced apart and leaves the other draws as they were.
    A single-source example (`q7#single`) is another, 4, for the same reason,
    and one joining two sources (`q7#joined`), 5: twice as long as a source.
    A single source of a one-hop question (`q7#stated`) is round 6."""
    seen: set[tuple[str, str]] = set()
    out = []
    for e in examples:
        if e.question_id.endswith(NARROW):
            out.append(3)
            continue
        if e.question_id.endswith(STATED):
            out.append(6)
            continue
        if e.question_id.endswith((SINGLE, JOINED)):
            out.append(4 if e.question_id.endswith(SINGLE) else 5)
            continue
        copied = CF_ROUND.search(e.question_id)
        if copied:
            out.append(int(copied.group(1)))
            continue
        key = (e.world_id, e.question_id)
        out.append(2 if key in seen else 1)
        seen.add(key)
    return out


def shape_accuracy(train: Sequence[Example], val: Sequence[Example]) -> float:
    """Accuracy on `val` of the majority label of each shape seen in `train`."""
    if not train or not val:
        raise ValueError("no example to measure the shape shortcut on")
    by_shape: dict[str, Counter[bool]] = defaultdict(Counter)
    for e in train:
        by_shape[shape(e.question)][e.label] += 1
    overall = Counter(e.label for e in train).most_common(1)[0][0]
    guess = {s: c.most_common(1)[0][0] for s, c in by_shape.items()}
    right = sum(guess.get(shape(e.question), overall) == e.label for e in val)
    return right / len(val)
