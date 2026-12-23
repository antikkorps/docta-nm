"""What the Evaluate fit reads when the recipe asks for examples judged alone.

The loop hands the Evaluate core views no search returns as such: a bridge's
sentences with its link (`narrow_examples`), one source of a chain alone or
two joined as one (`single_examples`), one source of a one-hop question
alone (`stated_examples`). Each kind is built from the pairs and from them
only, so a kind's examples do not depend on which others are asked for; the
fit reads the pairs, then each kind in the order the recipe names them. The
Read core's data is built from the labelled examples and never sees these.

`python -m docta_train.judged data/train.jsonl PAIRS --out OUT --kinds narrow single stated`
"""

import argparse
import sys
from collections.abc import Callable, Iterable, Iterator, Mapping, Sequence
from itertools import chain
from pathlib import Path

from docta_orchestrator.jsonl import read_records

from docta_train.chain_truth import chain_bridges
from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.narrow_examples import narrow_examples
from docta_train.single_examples import joined_examples, single_examples, stating_the_asked_fact
from docta_train.stated_examples import stated_examples, stating

Builder = Callable[[Sequence[Example], list[dict]], Iterable[Example]]


def _questions(records: list[dict]) -> dict[tuple[str, str], dict]:
    return {(r["world_id"], r["question_id"]): r for r in records if r["type"] == "question"}


def _narrow(examples: Sequence[Example], records: list[dict]) -> Iterable[Example]:
    return narrow_examples(examples, _questions(records), chain_bridges(records))


def _single(examples: Sequence[Example], records: list[dict]) -> Iterable[Example]:
    asked = _questions(records)
    return chain(
        single_examples(examples, asked, chain_bridges(records)),
        joined_examples(examples, asked, stating_the_asked_fact(records)),
    )


def _stated(examples: Sequence[Example], records: list[dict]) -> Iterable[Example]:
    return stated_examples(examples, _questions(records), stating(records))


KINDS: dict[str, Builder] = {"narrow": _narrow, "single": _single, "stated": _stated}


def judged(
    examples: Sequence[Example],
    records: list[dict],
    kinds: Sequence[str],
    builders: Mapping[str, Builder] = KINDS,
) -> Iterator[Example]:
    for kind in kinds:
        if kind not in builders:
            raise ValueError(f"unknown kind {kind!r}: known are {', '.join(builders)}")
    return chain(examples, *(builders[kind](examples, records) for kind in kinds))


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="python -m docta_train.judged")
    parser.add_argument("worlds", type=Path, help="the generated split, e.g. data/train.jsonl")
    parser.add_argument("examples", type=Path, help="its Evaluate pairs")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--kinds", nargs="+", required=True, choices=list(KINDS))
    args = parser.parse_args(argv)
    if args.out.resolve() == args.examples.resolve():
        print(f"error: {args.examples} would be overwritten by --out", file=sys.stderr)
        return 2
    records = [r for _, r in read_records(args.worlds)]
    pairs = list(read_examples(args.examples))
    count = write_examples(judged(pairs, records, args.kinds), args.out)
    print(f"{args.out}: {count} examples, {count - len(pairs)} judged alone", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
