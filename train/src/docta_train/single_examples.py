"""Single-source examples for Evaluate: one source of a chain, alone.

Confront read by the cores has the Evaluate core judge each source alone
(`ReadConfronted.disputed`) whenever code does not know the chain's wording.
No example built from a search is one source of a chain, and a core never
trained on it takes a source stating a value for one stating the asked fact
(experiments/narrow-judged). Each source read that carries a hop of a
two-hop question gives one more example: that source alone, enough only
when it states both hops. Ground truth labels and selects; the core's input
is a source the search returned.

Real sources stating both hops are rare, so balanced alone they would be a
handful. `joined_examples` adds the same judgment at scale: two sources read
for the chain joined as one, enough only when they are its two hops.

Only these examples are written. Like the narrow ones, they go after every
step that reads Evaluate examples by question id: appended to what the fit
reads, and nowhere else.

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
from docta_orchestrator.models.keyword import capitalised_words, compared
from docta_orchestrator.search import Hit

from docta_train.chain_truth import Bridge, Key, chain_bridges
from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.narrow_examples import enough
from docta_train.shortcut import JOINED, SINGLE


def chain(e: Example, questions: Mapping[Key, dict]) -> dict | None:
    """The two-hop question an example was built for, if it compares
    nothing. An id with a suffix (a copy, a narrow example) is no question's."""
    asked = questions.get((e.world_id, e.question_id))
    return asked if asked and asked["hops"] == 2 and not compared(e.question) else None


def carries_a_hop(hit: Hit, asked: dict, bridge: Bridge | None) -> bool:
    """A source a chain stands on, or one about its bridge: what may pass for
    the answer alone. Any other source is a "no" that teaches nothing here,
    and thousands of them would be all a balanced draw keeps."""
    name = bridge[0] if bridge else None  # its link's source names it too
    needed = hit.source_id in asked["required_sources"]
    return needed or bool(name and re.search(rf"\b{re.escape(name)}\b", hit.body))


def single_examples(
    examples: Iterable[Example], questions: Mapping[Key, dict], bridges: Mapping[Key, Bridge]
) -> Iterator[Example]:
    """One example per source read that carries a hop of a two-hop question,
    whatever round read it."""
    seen: set[tuple[Key, Hit]] = set()
    for e in examples:
        key, asked = (e.world_id, e.question_id), chain(e, questions)
        if asked is None:
            continue
        for hit in e.excerpts:
            if (key, hit) in seen or not carries_a_hop(hit, asked, bridges.get(key)):
                continue
            seen.add((key, hit))
            qid, label = f"{e.question_id}{SINGLE}", enough(asked, (hit,))
            yield dataclasses.replace(e, question_id=qid, excerpts=(hit,), label=label)


def join(a: Hit, b: Hit) -> Hit:
    return Hit(a.source_id, a.title, f"{a.body} {b.body}", a.reliability)


def joined_examples(
    examples: Iterable[Example], questions: Mapping[Key, dict], same_fact: Mapping[Key, set[str]]
) -> Iterator[Example]:
    """Three examples per answerable chain read with its two sources and
    another: the two joined as one source (enough), and each joined with
    another source (not enough), each in a drawn order. `same_fact`: per
    question, the sources stating the asked kind of fact, of anyone."""
    done: set[Key] = set()
    for e in examples:
        key, asked = (e.world_id, e.question_id), chain(e, questions)
        if asked is None or key in done:
            continue
        rng = random.Random(f"{key[0]}:{key[1]}")
        trio = hops_and_others(asked, e.excerpts, same_fact.get(key, set()), rng)
        if trio is None:
            continue
        done.add(key)
        for a, b in trio:
            qid, label = f"{e.question_id}{JOINED}", enough(asked, (a, b))
            yield dataclasses.replace(e, question_id=qid, excerpts=(join(a, b),), label=label)


def hops_and_others(
    asked: dict, read: tuple[Hit, ...], same_fact: set[str], rng: random.Random
) -> list[tuple[Hit, Hit]] | None:
    """(link, fact), (link, other), (other, fact), each pair in a drawn
    order; None unless both hops were read from two sources, beside a source
    that does not say the answer. The others are the hard ones when read:
    beside the link, a source stating the asked kind of fact of someone
    else; beside the fact, a source naming the subject. Else "the subject
    named and such a fact stated" would be enough to tell the label."""
    if not asked["answerable"] or len(set(asked["required_sources"])) != 2:
        return None
    by_id = {h.source_id: h for h in read}
    link, fact = (by_id.get(asked["required_sources"][i]) for i in (0, -1))
    said = rf"\b{re.escape(str(asked['answer']))}\b"
    others = [h for h in read if h not in (link, fact) and not re.search(said, h.body)]
    if link is None or fact is None or not others or not enough(asked, (link, fact)):
        return None
    subject = set(capitalised_words(asked["text"]))
    like_fact = [h for h in others if h.source_id in same_fact] or others
    like_link = [h for h in others if subject & set(capitalised_words(h.body))] or others
    pairs = [(link, fact), (link, rng.choice(like_fact)), (rng.choice(like_link), fact)]
    return [pair if rng.random() < 0.5 else pair[::-1] for pair in pairs]


def stating_the_asked_fact(records: list[dict]) -> dict[Key, set[str]]:
    """Per answerable two-hop question, the sources of its world stating a
    fact of the asked predicate. Ground truth, used to pick hard examples."""
    preds, stating, found = {}, {}, {}
    for r in records:
        if r["type"] == "world":
            preds = {f["id"]: f["pred"] for f in r["facts"]}
            stating = {}
        elif r["type"] == "source":
            for fact in r["facts"]:
                stating.setdefault(preds[fact], set()).add(r["source_id"])
        elif r["hops"] == 2 and r["answerable"] and r["required_facts"]:
            asked = preds[r["required_facts"][-1]]
            found[(r["world_id"], r["question_id"])] = stating.get(asked, set())
    return found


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
    found = [
        *single_examples(read, questions, chain_bridges(records)),
        *joined_examples(read, questions, stating_the_asked_fact(records)),
    ]
    print(f"{args.out}: {write_examples(found, args.out)} single-source examples", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
