"""Narrow examples for Evaluate: a bridge's sentences and its link alone.

When the net warns, core_net has the Evaluate core judge only the sentences
naming the bridge, its link to the subject included (`views`). No example
built from a search looks like that, and a core never trained on it may take
another fact of the bridge for the asked one (experiments/forms-tour). Each
Evaluate example of a chain whose link was read gives one more: what the
loop would hand the core there, enough only when the link and the sentence
stating the answer are both in it. Ground truth labels, and picks the
bridge; the core's input is text the search returned, cut by code.

Only the narrow examples are written. They go after every other step that
reads Evaluate examples by question id (counterfactual pairs, Read's data):
appended to what the fit reads, and nowhere else.

`python -m docta_train.narrow_examples data/train.jsonl data/evaluate/train.jsonl --out OUT`
"""

import argparse
import dataclasses
import re
import sys
from collections.abc import Iterable, Iterator, Mapping
from pathlib import Path

from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.dig import links
from docta_orchestrator.models.keyword import capitalised_words
from docta_orchestrator.models.net import pronoun_links, views
from docta_orchestrator.search import Hit

from docta_train.chain_truth import Bridge, Key, chain_bridges
from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.shortcut import NARROW


def enough(question: dict, judged: tuple[Hit, ...]) -> bool:
    """Both hops are still said once the sources are cut to the bridge's
    sentences: the link's source still names the subject, and the answer's
    own source still holds the answer. Said elsewhere, neither counts."""
    if not question["answerable"]:
        return False
    link, fact = question["required_sources"][0], question["required_sources"][-1]
    subject = set(capitalised_words(question["text"]))
    said = rf"\b{re.escape(str(question['answer']))}\b"
    linked = any(h.source_id == link and subject & set(capitalised_words(h.body)) for h in judged)
    return linked and any(h.source_id == fact and re.search(said, h.body) for h in judged)


def tied(question: str, read: tuple[Hit, ...]) -> set[str]:
    """The names core_net ties to the subject: brought in by a sentence
    naming it, or by a pronoun sentence after one."""
    named = {n for n, _ in links(question, read)}
    return named | {n for n, _, _ in pronoun_links(question, list(read))}


def narrow_examples(
    examples: Iterable[Example], questions: Mapping[Key, dict], bridges: Mapping[Key, Bridge]
) -> Iterator[Example]:
    """One narrow example per distinct reading of a chain whose link was
    read and tied by code. Counterfactual copies are skipped: their text
    was edited."""
    seen: set[tuple[Key, tuple[Hit, ...]]] = set()
    for e in examples:
        key = (e.world_id, e.question_id)
        name, link = bridges.get(key, (None, None))
        if name is None or link not in {h.source_id for h in e.excerpts}:
            continue
        if name not in tied(e.question, e.excerpts):
            continue  # the loop never judges a bridge its code cannot tie
        about, _, beyond = views(e.question, list(e.excerpts), name)
        judged = tuple(about)
        # Nothing read about the bridge beyond its link: the loop searches
        # it instead of judging, and a link alone would always be a "no".
        if not beyond or judged == e.excerpts or (key, judged) in seen:
            continue
        seen.add((key, judged))
        label = enough(questions[key], judged)
        qid = f"{e.question_id}{NARROW}"
        yield dataclasses.replace(e, question_id=qid, excerpts=judged, label=label)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="python -m docta_train.narrow_examples")
    parser.add_argument("worlds", type=Path, help="the generated split, e.g. data/train.jsonl")
    parser.add_argument("examples", type=Path, help="its Evaluate examples")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.out.resolve() == args.examples.resolve():
        print(f"error: {args.examples} would be overwritten by --out", file=sys.stderr)
        return 2
    records = [r for _, r in read_records(args.worlds)]
    questions = {(r["world_id"], r["question_id"]): r for r in records if r["type"] == "question"}
    found = narrow_examples(read_examples(args.examples), questions, chain_bridges(records))
    print(f"{args.out}: {write_examples(found, args.out)} narrow examples", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
