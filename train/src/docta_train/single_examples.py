"""Single-source examples for Evaluate: one source of a chain, alone.

Confront read by the cores has the Evaluate core judge each source alone
(`ReadConfronted.disputed`) whenever code does not know the chain's wording.
No example built from a search is one source of a chain, and a core never
trained on it takes a source stating a value for one stating the asked fact
(experiments/narrow-judged). Each source read for a two-hop question gives
one more example: that source alone, enough only when it states both hops.
Ground truth labels; the core's input is a source the search returned.

Real sources stating both hops are rare, so balanced alone they would be a
handful. `joined_examples` adds the same judgment at scale: two sources read
for the chain joined as one, enough only when they are its two hops.

Only these examples are written. Like the narrow ones, they go
after every step that reads Evaluate examples by question id: appended to
what the fit reads, and nowhere else.

`python -m docta_train.single_examples data/train.jsonl data/evaluate/train.jsonl --out OUT`
"""

import argparse
import dataclasses
import random
import re
import sys
from collections.abc import Iterable, Iterator, Mapping
from pathlib import Path

from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.keyword import compared
from docta_orchestrator.search import Hit

from docta_train.chain_truth import Key
from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.narrow_examples import enough
from docta_train.shortcut import JOINED, SINGLE


def single_examples(
    examples: Iterable[Example], questions: Mapping[Key, dict]
) -> Iterator[Example]:
    """One example per source read for a two-hop question that compares
    nothing, whatever round read it. Copies and narrow examples are skipped:
    their text was edited or cut."""
    seen: set[tuple[Key, Hit]] = set()
    for e in examples:
        key = (e.world_id, e.question_id)
        asked = questions.get(key)  # an id with a suffix is no question's
        if asked is None or asked["hops"] != 2 or compared(e.question):
            continue
        for hit in e.excerpts:
            if (key, hit) in seen:
                continue
            seen.add((key, hit))
            qid = f"{e.question_id}{SINGLE}"
            yield dataclasses.replace(
                e, question_id=qid, excerpts=(hit,), label=enough(asked, (hit,))
            )


def join(a: Hit, b: Hit) -> Hit:
    return Hit(a.source_id, a.title, f"{a.body} {b.body}", a.reliability)


def joined_examples(
    examples: Iterable[Example], questions: Mapping[Key, dict]
) -> Iterator[Example]:
    """Three examples per answerable chain read with its two sources and
    another: the two joined as one source (enough), and each joined with the
    other source (not enough), in an order drawn per question. A real source
    stating both hops is rare (see `single_examples`): these teach the same
    judgment, both hops in the one source shown, at equal lengths."""
    done: set[Key] = set()
    for e in examples:
        key = (e.world_id, e.question_id)
        asked = questions.get(key)
        if asked is None or key in done or asked["hops"] != 2 or compared(e.question):
            continue
        trio = hops_and_another(asked, e.excerpts, random.Random(f"{key[0]}:{key[1]}"))
        if trio is None:
            continue
        done.add(key)
        for a, b in trio:
            label = enough(asked, (a, b))
            qid = f"{e.question_id}{JOINED}"
            yield dataclasses.replace(e, question_id=qid, excerpts=(join(a, b),), label=label)


def hops_and_another(
    asked: dict, read: tuple[Hit, ...], rng: random.Random
) -> list[tuple[Hit, Hit]] | None:
    """(link, fact), (link, other), (other, fact), each pair in a drawn
    order; None unless both hops were read from two sources, beside a
    source that does not say the answer."""
    if not asked["answerable"] or len(set(asked["required_sources"])) != 2:
        return None
    by_id = {h.source_id: h for h in read}
    link, fact = (
        by_id.get(s) for s in (asked["required_sources"][0], asked["required_sources"][-1])
    )
    said = rf"\b{re.escape(str(asked['answer']))}\b"
    others = [h for h in read if h not in (link, fact) and not re.search(said, h.body)]
    if link is None or fact is None or not others or not enough(asked, (link, fact)):
        return None
    other = rng.choice(others)
    pairs = [(link, fact), (link, other), (other, fact)]
    return [pair if rng.random() < 0.5 else pair[::-1] for pair in pairs]


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="python -m docta_train.single_examples")
    parser.add_argument("worlds", type=Path, help="the generated split, e.g. data/train.jsonl")
    parser.add_argument("examples", type=Path, help="its Evaluate examples")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.out.resolve() == args.examples.resolve():
        print(f"error: {args.examples} would be overwritten by --out", file=sys.stderr)
        return 2
    records = [r for _, r in read_records(args.worlds)]
    questions = {(r["world_id"], r["question_id"]): r for r in records if r["type"] == "question"}
    read = list(read_examples(args.examples))
    found = [*single_examples(read, questions), *joined_examples(read, questions)]
    print(f"{args.out}: {write_examples(found, args.out)} single-source examples", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
