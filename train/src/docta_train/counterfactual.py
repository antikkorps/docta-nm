"""Counterfactual pairs for Evaluate's training (experiments/counterfactual-pairs).

Every entity has exactly one fact no source states, so the excerpts show all
of a subject's other facts exactly when the asked one is missing: cores
learned to count them instead of reading the asked sentence. For a share of
the "enough" examples, a copy without the clause stating one required fact,
labelled "not enough", leaves every count as it was: only reading tells the
pair apart. Ground truth (phrasings, required facts) only builds the copy and
its label, never the core's input beyond what the copy's text holds.

`python -m docta_train.counterfactual data/train.jsonl data/evaluate/train.jsonl --out OUT`
"""

import argparse
import dataclasses
import random
import re
import sys
from collections.abc import Iterable, Iterator
from pathlib import Path

from docta_orchestrator.jsonl import read_records

from docta_train.evaluate_data import Example, read_examples, write_examples
from docta_train.shortcut import rounds
from docta_train.trap_claims import asked_fact

SENTENCE = re.compile(r"(?<=\.) ")
# Where a fact is said in a source: sentence, clause (None unless joined),
# joiner, sentence count, and whether removing it would leave a source no
# natural one looks like (see `blocked`).
Place = tuple[int, int | None, str | None, int, bool]


def places(phrasings: list[dict], subject: dict[str, str]) -> dict[str, Place]:
    """Each fact's place in a source's text, from the phrasings in order."""
    spots, s, i = [], 0, 0
    while i < len(phrasings):
        p = phrasings[i]
        j = p.get("joined")
        if j and i + 1 < len(phrasings) and j["with"] == phrasings[i + 1]["fact"]:
            spots += [(p, s, 0, j["joiner"]), (phrasings[i + 1], s, 1, j["joiner"])]
            i += 2
        else:
            spots.append((p, s, None, None))
            i += 1
        s += 1
    said = [p for p, *_ in spots]
    return {
        p["fact"]: (sent, clause, joiner, s, blocked(said, k, subject))
        for k, (p, sent, clause, joiner) in enumerate(spots)
    }


def blocked(said: list[dict], k: int, subject: dict[str, str]) -> bool:
    """Whether removing phrasing `k` leaves an oddity that would tell the
    label: an empty source, a source no longer opening on its title's
    subject (worldgen titles a source after its first fact's subject, which
    it opens on), or a pronoun after it with no subject left."""
    who = [subject.get(p["fact"]) for p in said]
    retitled = k == 0 and (len(who) < 2 or who[1] != who[0])
    leaned = k + 1 < len(said) and "{s}" not in said[k + 1]["template"] and who[k + 1] == who[k]
    return retitled or leaned


def without(body: str, place: Place) -> str | None:
    """`body` without the clause at `place`; a joined sentence's other clause
    is written back whole. None when the text does not match its phrasings
    or the cut would leave an oddity (see `blocked`)."""
    sent, clause, joiner, count, odd = place
    sents = SENTENCE.split(body)
    if odd or len(sents) != count:
        return None
    if clause is None:
        return " ".join(sents[:sent] + sents[sent + 1 :])
    parts = sents[sent].split(joiner, 1)
    if len(parts) != 2:
        return None
    rest = parts[0] + "." if clause == 1 else parts[1][:1].upper() + parts[1][1:]
    return " ".join(sents[:sent] + [rest] + sents[sent + 1 :])


def index(records: Iterable[dict]) -> tuple[dict, dict, dict]:
    """(questions by key, places of each fact by source, each trap's asked
    fact and the sources stating it without a place), from a split's
    records. worldgen writes a liar's copies with no phrasings."""
    worlds, subject, sources, questions, contested, stating = {}, {}, [], {}, {}, {}
    for r in records:
        w = r["world_id"]
        if r["type"] == "world":
            worlds[w], subject[w] = r, {f["id"]: f["subj"] for f in r["facts"]}
        elif r["type"] == "source":
            sources.append(r)
            false = [c["fact"] for c in r.get("false_claims", [])]
            contested.setdefault(w, set()).update(false)
            for fact in r.get("facts", []) + false:
                stating.setdefault((w, fact), set()).add(r["source_id"])
        elif r["type"] == "question":
            questions[(w, r["question_id"])] = r
    said: dict[tuple[str, str], dict[str, Place]] = {}
    for s in sources:
        w = s["world_id"]
        for fact, place in places(s["phrasings"], subject.get(w, {})).items():
            said.setdefault((w, fact), {})[s["source_id"]] = place
    asked = {}
    for k, q in questions.items():
        fact = asked_fact(q, worlds[k[0]], contested.get(k[0], set())) if q.get("trap") else None
        if fact:  # with the sources stating it that no place can cut
            asked[k] = (fact, stating[(k[0], fact)] - said.get((k[0], fact), {}).keys())
    return questions, said, asked


def copy_without(e: Example, where: dict[str, Place], uncut: Iterable[str] = ()) -> Example | None:
    """`e` with the fact's clause gone from every excerpt saying it; None if
    an excerpt comes from a source in `uncut`, which says it with no place."""
    if any(h.source_id in uncut for h in e.excerpts):
        return None
    hits, cut = [], False
    for h in e.excerpts:
        if h.source_id in where:
            body = without(h.body, where[h.source_id])
            if body is None:
                return None
            h, cut = dataclasses.replace(h, body=body), True
        hits.append(h)
    return dataclasses.replace(e, excerpts=tuple(hits), label=False) if cut else None


def counterfactuals(
    records: Iterable[dict], examples: Iterable[Example], share: float, seed: int
) -> Iterator[Example]:
    """For about `share` of the "enough" examples, the copy without one
    required fact's clause, or on a trap without every value of its asked
    fact, true or false (label A: any value read is enough, see
    trap_claims); its id says its round (`q7#cf2`)."""
    questions, said, asked = index(records)
    examples = list(examples)
    for e, r in zip(examples, rounds(examples), strict=True):
        q = questions[(e.world_id, e.question_id)]
        rng = random.Random(f"{seed}:{e.world_id}:{e.question_id}:{r}")
        if not e.label or rng.random() >= share:
            continue
        if q.get("trap"):
            if (e.world_id, e.question_id) not in asked:
                continue
            fact, uncut = asked[(e.world_id, e.question_id)]
        else:
            fact, uncut = rng.choice(q["required_facts"]), set()
        copy = copy_without(e, said.get((e.world_id, fact), {}), uncut)
        if copy is not None:
            yield dataclasses.replace(copy, question_id=f"{e.question_id}#cf{r}")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="python -m docta_train.counterfactual")
    parser.add_argument("split", type=Path, help="generated split, e.g. data/train.jsonl")
    parser.add_argument("examples", type=Path, help="its Evaluate examples")
    parser.add_argument("--out", type=Path, required=True, help="examples, then the copies")
    parser.add_argument("--share", type=float, default=0.5)
    parser.add_argument("--seed", type=int, default=0)
    args = parser.parse_args(argv)
    if not 0.0 <= args.share <= 1.0:
        parser.error("--share must be between 0 and 1")
    if args.out.resolve() == args.examples.resolve():
        parser.error("--out must differ from the examples it reads")
    try:
        records = (r for _, r in read_records(args.split))
        original = list(read_examples(args.examples))
        copies = list(counterfactuals(records, original, args.share, args.seed))
        n = write_examples(original + copies, args.out)
    except (OSError, ValueError, KeyError) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    print(f"{n} examples, {len(copies)} counterfactual copies", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
