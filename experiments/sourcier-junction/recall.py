"""No model: do both searches find the sources a question requires?

Each answerable question of the exported worlds is asked of Postgres and of
its world's Sourcier store, five hits each. Ground truth only counts.

`python experiments/sourcier-junction/recall.py WORLDS.jsonl STORES SOURCIER`
(DATABASE_URL set, the same worlds loaded)
"""

import collections
import json
import os
import sys
from pathlib import Path

import psycopg
from docta_orchestrator.search import search
from docta_orchestrator.sourcier import Store, known
from export import OPTIONS

K = 5


def questions(path, exported):
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        if row["type"] == "question" and row["answerable"] and row["world_id"] in exported:
            yield row


def tally(path, stores, binary, conn):
    counts = collections.Counter()
    exported = {folder.name for folder in stores.iterdir()}
    for q in questions(path, exported):
        folder = stores / q["world_id"]
        store = Store(Path(binary), folder, OPTIONS, known(folder))
        found = {
            "postgres": [h.source_id for h in search(conn, q["world_id"], q["text"], K)],
            "sourcier": [h.source_id for h in store.search(q["text"], K)],
        }
        need, shape = set(q["required_sources"]), q["primitive"]
        counts[shape, "questions"] += 1
        counts[shape, "same first"] += found["postgres"][:1] == found["sourcier"][:1]
        for name, got in found.items():
            counts[shape, name] += need <= set(got)
    return counts


def share(counts, shape, key):
    """Per cent of the shape's questions counted under `key`."""
    total = lambda k: sum(n for (s, c), n in counts.items() if c == k and shape in (s, "all"))  # noqa: E731
    return total("questions"), 100 * total(key) / total("questions")


def main(argv):
    with psycopg.connect(os.environ["DATABASE_URL"]) as conn:
        counts = tally(argv[0], Path(argv[1]), argv[2], conn)
    for shape in [*sorted({shape for shape, _ in counts}), "all"]:
        n, postgres = share(counts, shape, "postgres")
        sourcier, first = share(counts, shape, "sourcier")[1], share(counts, shape, "same first")[1]
        print(f"{shape:9} {n:5} questions  every required source in {K}: postgres {postgres:5.1f}"
              f"  sourcier {sourcier:5.1f}  same first hit {first:5.1f}")  # fmt: skip


if __name__ == "__main__":
    main(sys.argv[1:])
