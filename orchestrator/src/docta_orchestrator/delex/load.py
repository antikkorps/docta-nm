"""Loads one prepared delexicalised domain into Postgres:
`python -m docta_orchestrator.delex.load data/delex/bridges/rewritten`.

Articles split train/val/test by their own seed (so adding articles never
moves one), one world per domain and split (`delex_bridges_train`), its
sources the passages of the texts after the cuts. Each question also goes
to `<split>.jsonl` (schema delex-v0) with the groups of passages that
answer it: one passage of each group must be read for "enough" (a compare
needs a passage stating each subject's value, any of them). Ground truth:
training targets, never a model's input."""

import json
import os
import random
import sys
from pathlib import Path

import psycopg

from docta_orchestrator.delex.leaks import read
from docta_orchestrator.delex.questions import Index, stating
from docta_orchestrator.jsonl import WorldBatch
from docta_orchestrator.load import load_world
from docta_orchestrator.realtext.passages import sources
from docta_orchestrator.realtext.questions import named
from docta_orchestrator.realtext.redact import apply

SPLITS = ("delex-train", "delex-val", "delex-test")
SCHEMA, SEED = "delex-v0", 42


def split_of(qid: str, seed: int = SEED) -> str:
    """80/10/10 from the article's own seed."""
    r = random.Random(f"{seed}:split:{qid}").random()
    return SPLITS[0] if r < 0.8 else SPLITS[1] if r < 0.9 else SPLITS[2]


def within(question: dict, split: dict[str, str]) -> bool:
    """A comparison whose two subjects fell in different splits would need
    a world holding both: left out."""
    return len({split[s] for s in question["subjects"]}) == 1


class Corpus:
    """The texts after the cuts, indexed once: sentences that state a value,
    and the passages a search returns."""

    def __init__(self, articles: list[dict]):
        self.index, self.passages = Index(articles), sources(articles)

    def groups(self, question: dict, entities: dict, split: dict[str, str]) -> list[list[str]]:
        """One group per subject: the passages of the question's own split
        that state its value. Another split's passage would sit in another
        world, out of reach, and leak a val answer from train: an answerable
        question left with an empty group stops the load."""
        if not question["answerable"]:
            return []
        home = split[question["subjects"][0]]
        out = []
        for subject in question["subjects"]:
            group = [p for p in self.stating(entities[subject], question["fact"])
                     if split[p.split(":")[0]] == home]  # fmt: skip
            if not group:
                raise ValueError(f"{question['question_id']}: no passage of {home} states it")
            out.append(group)
        return out

    def stating(self, entity: dict, fact: str) -> list[str]:
        """The passages holding a sentence that states the entity's value."""
        said = stating(self.index, entity, fact)
        return sorted({p["source_id"] for q, s, _ in said for p in self.passages
                       if p["source_id"].split(":")[0] == q and s in p["text"]})  # fmt: skip


def answering(question: dict, entities: dict, articles: list[dict]) -> list[list[str]]:
    """Groups with every article in one split: for checks on a single domain."""
    return Corpus(articles).groups(question, entities, {a["qid"]: SPLITS[0] for a in articles})


def record(question: dict, world_id: str, groups: list[list[str]]) -> dict:
    """The question as the loader stores it; required_sources lists every
    answering passage, the groups go to the delex-v0 export."""
    return {"question_id": question["question_id"], "text": question["body"],
            "primitive": question["primitive"], "hops": question["hops"],
            "answerable": question["answerable"], "answer": question["answer"],
            "missing": question["missing"], "required_facts": [],
            "required_sources": sorted({p for g in groups for p in g}),
            "trap": None, "expected_exit": None}  # fmt: skip


def exported(question: dict, world_id: str, groups: list[list[str]]) -> dict:
    return {"schema": SCHEMA, "type": "question", "world_id": world_id,
            "question_id": question["question_id"], "text": question["body"],
            "shape": question["shape"], "fact": question["fact"],
            "primitive": question["primitive"], "hops": question["hops"],
            "subjects": question["subjects"], "answerable": question["answerable"],
            "answer": question["answer"], "unanswerable": question["unanswerable"],
            "required_groups": groups}  # fmt: skip


def world(domain: str, split: str, entities: list[dict]) -> dict:
    facts = [
        {"id": f"{e['qid']}:{k}:{i}", "subj": e["qid"], "pred": k, "obj": v}
        for e in entities
        for k, vs in e["facts"].items()
        for i, v in enumerate(vs)
    ]
    return {"world_id": f"delex_{domain}_{split.removeprefix('delex-')}", "seed": SEED,
            "split": split, "facts": facts,
            "entities": [{"id": e["qid"], "kind": e["kind"], "name": e["label"]}
                         for e in entities]}  # fmt: skip


def batches(entities, articles, cuts, questions):
    """One (batch, export) per split."""
    split = {a["qid"]: split_of(a["qid"]) for a in articles}
    texts, ents = apply(articles, cuts), {e["qid"]: e for e in named(entities)}
    corpus, domain = Corpus(texts), entities[0]["domain"]
    for name in SPLITS:
        mine = [e for e in entities if split.get(e["qid"]) == name]
        w = world(domain, name, mine)
        asked = [q for q in questions if within(q, split) and split[q["subjects"][0]] == name]
        grouped = [(q, corpus.groups(q, ents, split)) for q in asked]
        passages = [p for p in corpus.passages if split[p["source_id"].split(":")[0]] == name]
        batch = WorldBatch(w, passages, [record(q, w["world_id"], g) for q, g in grouped])
        yield batch, [exported(q, w["world_id"], g) for q, g in grouped]


def main(argv: list[str]) -> int:
    where = Path(argv[0])
    names = ("entities", "articles", "cuts", "questions")
    entities, articles, cuts, questions = (read(where / f"{n}.jsonl") for n in names)
    with psycopg.connect(os.environ["DATABASE_URL"]) as conn, conn.transaction():
        for batch, export in batches(entities, articles, cuts, questions):
            load_world(conn, batch)
            split = batch.world["split"].removeprefix("delex-")
            with (where / f"{split}.jsonl").open("w", encoding="utf-8") as f:
                f.writelines(json.dumps(r, ensure_ascii=False) + "\n" for r in export)
            print(f"{batch.world['world_id']}: {len(batch.sources)} passages, "
                  f"{len(export)} questions", file=sys.stderr)  # fmt: skip
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
