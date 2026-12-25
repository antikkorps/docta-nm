"""Read twins: a joined sentence teaches both its clauses (experiments/read-twins).

A Read example whose answer is stated only in joined clauses gets a twin:
the same excerpts, a retrieve question on the clause mate's fact, its value
as target. Together they make what is asked (the subject, or the predicate
when both clauses share it) the only way to pick the clause: without twins
"the value in the sentence naming the subject" is right on every single
sentence and Read never learns more. Ground truth builds the targets only.
Train only, from train worlds' retrieve templates: val stays comparable and
ood's held-out wordings never reach training.
"""

from __future__ import annotations

import zlib
from collections import defaultdict
from collections.abc import Iterable, Iterator
from dataclasses import dataclass, field, replace
from typing import TYPE_CHECKING

from docta_orchestrator.models.question_forms import bare, form, said

if TYPE_CHECKING:  # read_data imports this module: no import cycle at run time
    from docta_train.read_data import ReadExample

TWIN = "~twin:"  # question_id suffix: a twin asks a question no record holds


@dataclass
class Worlds:
    names: dict[tuple[str, str], str] = field(default_factory=dict)
    facts: dict[tuple[str, str], dict] = field(default_factory=dict)
    # Per source, each fact it states -> its clause mate (None: a sentence of its own).
    stated: dict[tuple[str, str], dict[str, str | None]] = field(default_factory=dict)
    templates: dict[str, list[str]] = field(default_factory=lambda: defaultdict(list))
    # Per source, the facts it claims falsely (liar origins and their copies).
    lied: dict[tuple[str, str], set[str]] = field(default_factory=dict)


def index(records: Iterable[dict]) -> Worlds:
    worlds, split, questions = Worlds(), {}, []
    for r in records:
        w = r["world_id"]
        if r["type"] == "world":
            split[w] = r["split"]
            worlds.names.update({(w, e["id"]): e["name"] for e in r["entities"]})
            worlds.facts.update({(w, f["id"]): f for f in r["facts"]})
        elif r["type"] == "source":
            worlds.lied[w, r["source_id"]] = {c["fact"] for c in r["false_claims"]}
            if r["copy_of"] is None:
                worlds.stated[w, r["source_id"]] = states(r)
        elif r["type"] == "question":
            questions.append(r)
    for q in questions:
        if split[q["world_id"]] == "train" and is_plain_retrieve(q):
            asked = worlds.facts[q["world_id"], q["required_facts"][0]]
            if asked["negated"]:
                continue  # asks where the subject is *not*: no wording for a plain mate
            pred = asked["pred"]
            # The clause, whatever form train said it in: a twin takes its
            # original's form, so twins are formed as often as questions.
            clause = bare(q["template"])
            if clause not in worlds.templates[pred]:
                worlds.templates[pred].append(clause)
    for templates in worlds.templates.values():
        templates.sort()
    return worlds


def states(source: dict) -> dict[str, str | None]:
    """Facts the source states, each with its clause mate if it states it too."""
    stated = set(source["facts"])
    out = {}
    for p in source["phrasings"]:
        mate = (p.get("joined") or {}).get("with")
        if p["fact"] in stated:
            out[p["fact"]] = mate if mate in stated else None
    return out


def is_plain_retrieve(q: dict) -> bool:
    return q["primitive"] == "retrieve" and q["hops"] == 1 and q["answerable"] and not q["trap"]


def value(worlds: Worlds, w: str, fact: str) -> str:
    obj = worlds.facts[w, fact]["obj"]
    return worlds.names.get((w, obj), str(obj)) if isinstance(obj, str) else str(obj)


def answer_fact(worlds: Worlds, e: ReadExample) -> str | None:
    """The fact the target states: the one its sources give with that value."""
    found = {
        f
        for s in e.sources
        for f in worlds.stated.get((e.world_id, s), {})
        if value(worlds, e.world_id, f) == e.answer
    }
    return found.pop() if len(found) == 1 else None


def mate_of(worlds: Worlds, e: ReadExample, fact: str) -> str | None:
    """The clause mate, if every excerpt stating the fact joins it to one."""
    mates = [
        worlds.stated[e.world_id, h.source_id][fact]
        for h in e.excerpts
        if fact in worlds.stated.get((e.world_id, h.source_id), {})
    ]
    return mates[0] if mates and all(mates) else None


def twin(worlds: Worlds, e: ReadExample) -> ReadExample | None:
    fact = answer_fact(worlds, e) if e.split == "train" and e.head == "answer" else None
    mate = fact and mate_of(worlds, e, fact)
    # A liar in the excerpts makes the mate a trap: weighing it is Confront's step.
    if not mate or any(mate in worlds.lied.get((e.world_id, h.source_id), ()) for h in e.excerpts):
        return None
    f = worlds.facts[e.world_id, mate]
    templates = worlds.templates.get(f["pred"])
    if not templates:
        return None
    pick = zlib.crc32(f"{e.world_id}:{e.question_id}:{mate}".encode()) % len(templates)
    asked = said(templates[pick], form(e.question))
    question = asked.replace("{s}", worlds.names[e.world_id, f["subj"]])
    sources = tuple(
        h.source_id for h in e.excerpts if mate in worlds.stated.get((e.world_id, h.source_id), {})
    )
    return replace(
        e,
        question_id=f"{e.question_id}{TWIN}{mate}",
        question=question,
        answer=value(worlds, e.world_id, mate),
        sources=sources,
    )


def with_twins(records: Iterable[dict], examples: Iterable[ReadExample]) -> Iterator[ReadExample]:
    """Each example, followed by its twin when it has one."""
    worlds = index(records)
    for e in examples:
        yield e
        t = twin(worlds, e)
        if t is not None:
            yield t
