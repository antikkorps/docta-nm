"""Single-source examples for Evaluate: one source of a one-hop question.

Confront read by the cores asks the Evaluate core of each source alone:
does it state the asked fact? It then weighs those that do. A reading is
labelled the same way on a trap (`trap_claims`: enough once any source
stating its fact was read, true or false), but no example is one source
alone, so that judgment was never taught: it moves with the seed and with
whatever else an arm adds (experiments/narrow-judged). Each source read for
a one-hop question gives one more example: that source alone, enough when
it states the asked fact, true or false; who is right stays Confront's.

A source about neither the subject nor the asked kind of fact is a "no"
that teaches nothing here and would fill a balanced draw: left out.

Only these examples are written, appended to what the fit reads like the
narrow and single ones.

`python -m docta_train.stated_examples data/train.jsonl data/evaluate/train.jsonl --out OUT`
"""

import argparse
import dataclasses
import random
import sys
from collections.abc import Iterable, Iterator, Mapping
from pathlib import Path

from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.keyword import capitalised_words, compared
from docta_orchestrator.search import Hit

from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.shortcut import STATED
from docta_train.trap_claims import Key, asked_fact

# Per question: the sources stating its fact, and those stating a fact of
# the same predicate, of anyone.
Stating = tuple[set[str], set[str]]


def stating(records: Iterable[dict]) -> dict[Key, Stating]:
    """Ground truth, to label and to pick the hard "no". Records come
    grouped by world: the world, its sources, then its questions."""
    found: dict[Key, Stating] = {}
    world, preds, by_fact, by_pred, contested = None, {}, {}, {}, set()
    for r in records:
        if r["type"] == "world":
            world, by_fact, by_pred, contested = r, {}, {}, set()
            preds = {f["id"]: f["pred"] for f in r["facts"]}
        elif r["type"] == "source":
            false = [c["fact"] for c in r["false_claims"]]
            contested.update(false)
            for fact in r["facts"] + false:
                by_fact.setdefault(fact, set()).add(r["source_id"])
                by_pred.setdefault(preds[fact], set()).add(r["source_id"])
        elif r["hops"] == 1:
            assert world is not None, "a question before its world"
            fact = next(iter(r["required_facts"]), None)
            if r.get("trap"):
                fact = asked_fact(r, world, contested)
                if fact is None:  # which contested fact it asks cannot be told: no label
                    continue
            said = by_fact.get(fact, set()) if fact else set()
            found[(r["world_id"], r["question_id"])] = (said, by_pred.get(preds.get(fact), set()))
    return found


def one_hop(e: Example, questions: Mapping[Key, dict]) -> dict | None:
    """The one-hop question an example was built for, if it compares
    nothing. An id with a suffix (a copy, a narrow example) is no question's."""
    asked = questions.get((e.world_id, e.question_id))
    return asked if asked and asked["hops"] == 1 and not compared(e.question) else None


def hard(hit: Hit, asked: dict, alike: set[str]) -> int:
    """What may pass for the asked fact: 1 for the subject named or the
    asked kind of fact stated, 2 for both, 0 for neither."""
    subject = set(capitalised_words(asked["text"]))
    return (hit.source_id in alike) + bool(subject & set(capitalised_words(hit.body)))


EASY = 1 / 3  # the share kept of the "no" holding one cue


def kept(key: Key, hit: Hit, label: bool, cues: int, share: float) -> bool:
    """Every "yes"; every "no" holding both cues, the only one that asks to
    tie the fact to the subject, and one in twelve of what is built; a third
    of the "no" holding one cue, so that a balanced draw is not all of them."""
    if label or cues == 2:
        return True
    return cues == 1 and random.Random(f"{key[0]}:{key[1]}:{hit.source_id}").random() < share


def stated_examples(
    examples: Iterable[Example],
    questions: Mapping[Key, dict],
    said: Mapping[Key, Stating],
    share: float = EASY,
) -> Iterator[Example]:
    """One example per source kept among those read for a one-hop question,
    whatever round read it."""
    seen: set[tuple[Key, Hit]] = set()
    for e in examples:
        key, asked = (e.world_id, e.question_id), one_hop(e, questions)
        if asked is None or key not in said:
            continue
        states, alike = said[key]
        for hit in e.excerpts:
            label = hit.source_id in states
            if (key, hit) in seen or not kept(key, hit, label, hard(hit, asked, alike), share):
                continue
            seen.add((key, hit))
            qid = f"{e.question_id}{STATED}"
            yield dataclasses.replace(e, question_id=qid, excerpts=(hit,), label=label)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="python -m docta_train.stated_examples")
    parser.add_argument("worlds", type=Path, help="the generated split, e.g. data/train.jsonl")
    parser.add_argument("examples", type=Path, help="its Evaluate examples")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.out.resolve() == args.examples.resolve():
        print(f"error: {args.examples} would be overwritten by --out", file=sys.stderr)
        return 2
    records = [r for _, r in read_records(args.worlds)]
    questions = {(r["world_id"], r["question_id"]): r for r in records if r["type"] == "question"}
    found = stated_examples(read_examples(args.examples), questions, stating(records))
    print(f"{args.out}: {write_examples(found, args.out)} stated examples", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
