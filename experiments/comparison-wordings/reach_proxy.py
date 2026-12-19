"""A cheap stand-in for reach.py, to choose a wording before building data.

Usage: uv run python experiments/comparison-wordings/reach_proxy.py WORLDS_TRAIN N
(from the code worktree, DATABASE_URL set, the worlds loaded). For the first
N comparisons of train, each candidate wording is searched as the builder of
Evaluate's examples searches it: does it keep every source the comparison
needs? No label is built, so it runs in a minute where the data take an hour.
"""

import collections
import json
import os
import re
import sys

import psycopg
from docta_orchestrator.search import search
from docta_train.reading import readable

# What is compared, and the seen wordings' asking word for it.
ASKED = {
    "was founded earlier": "which",
    "has the larger population": "which",
    "was born earlier": "who",
    "lies higher": "which",
    "has more members": "which",
    "is taller": "who",
}
CANDIDATES = {
    "seen 1": "{W} {c}, {s} or {o}?",
    "seen 2": "{s} or {o}: {w} {c}?",
    "seen 3": "Tell me {w} {c}: {s} or {o}?",
    "cleft": "Now, is it {s} or {o} that {c}, would you say?",
    "cleft, short": "So, is it {s} or {o} that {c}, then?",
    "please": "Please tell me whether {s} or {o} {c}, then?",
    "wonder": "I wonder whether {s} or {o} {c}: which one?",
    "concerns": "My question concerns {s} or {o}: which one {c}?",
    "one": "One {c}, {s} or {o}: {w}?",
}


def comparisons(worlds: str, limit: int) -> list[tuple]:
    """(world, first name, second name, what is compared, needed sources)."""
    out = []
    with open(worlds, encoding="utf-8") as lines:
        for q in map(json.loads, lines):
            if q.get("type") != "question" or q["primitive"] != "compare":
                continue
            shape = re.escape(q["template"]).replace(r"\{s\}", "(?P<s>.+)")
            names = re.fullmatch(shape.replace(r"\{o\}", "(?P<o>.+)"), q["text"])
            clause = next(c for c in ASKED if c in q["template"])
            out.append((q["world_id"], names["s"], names["o"], clause, q["required_sources"]))
            if len(out) == limit:
                break
    return out


def main(argv: list[str]) -> int:
    found, total = collections.defaultdict(collections.Counter), collections.Counter()
    with psycopg.connect(os.environ["DATABASE_URL"]) as conn:
        for world, s, o, clause, needed in comparisons(argv[0], int(argv[1])):
            total[clause] += 1
            w = ASKED[clause]
            for name, template in CANDIDATES.items():
                text = template.format(s=s, o=o, c=clause, w=w, W=w.capitalize())
                kept = {h.source_id for h in readable(text, search(conn, world, text))}
                found[name][clause] += set(needed) <= kept
    print(" " * 14 + "".join(f"{c[:16]:>18s}" for c in ASKED))
    for name in CANDIDATES:
        shares = "".join(f"{100 * found[name][c] / total[c]:18.1f}" for c in ASKED)
        print(f"{name:14s}{shares}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
