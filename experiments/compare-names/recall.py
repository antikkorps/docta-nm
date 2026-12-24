"""What a comparison's search can return, with no model.

On a split's answerable comparisons: are both required sources among the
hits of the question alone, of the question then each compared name, of the
question then the question with each name appended? Ground truth only
scores the rows. Needs the split loaded (`DATABASE_URL`).

`python experiments/compare-names/recall.py WORLDS`
"""

import collections
import json
import os
import sys
from pathlib import Path

import psycopg
from docta_orchestrator.models.keyword import compared
from docta_orchestrator.search import search

KINDS = ("born earlier", "taller", "founded earlier", "lies higher", "larger population", "more")


def plans(question):
    names = compared(question) or ()
    return {
        "question": [question],
        "question, names": [question, *names],
        "question, question + name": [question, *(f"{question} {n}" for n in names)],
    }


def main(worlds):
    conn = psycopg.connect(os.environ["DATABASE_URL"])
    asked, found, read = collections.Counter(), collections.Counter(), collections.Counter()
    for r in map(json.loads, Path(worlds).read_text().splitlines()):
        if r["type"] != "question" or r["primitive"] != "compare" or not r["answerable"]:
            continue
        kind = next((k for k in KINDS if k in r["template"]), "other")
        asked[kind] += 1
        for plan, queries in plans(r["text"]).items():
            got = {h.source_id for q in queries for h in search(conn, r["world_id"], q)}
            found[plan, kind] += set(r["required_sources"]) <= got
            read[plan] += len(got)
    total = sum(asked.values())
    for plan in plans(""):
        both = sum(found[plan, k] for k in asked)
        by_kind = "  ".join(f"{k}: {100 * found[plan, k] / asked[k]:.0f}" for k in asked)
        print(f"{plan}: both sources {100 * both / total:.1f} %, {read[plan] / total:.1f} read")
        print(f"  {by_kind}")
    print(f"{total} answerable comparisons")


if __name__ == "__main__":
    main(*sys.argv[1:])
