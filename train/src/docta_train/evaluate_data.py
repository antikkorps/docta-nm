"""Builds the Evaluate dataset: question + excerpts read → enough or not.

Each example is exactly what the core sees at inference: the question, and the
excerpts the real search tool returns for it. The label comes from ground
truth: enough means the question has an answer AND every source it needs was
read. So the core learns "is what I read sufficient?", not "does an answer
exist?".

`python -m docta_train.evaluate_data data/train.jsonl data/val.jsonl --out data/evaluate`
"""

import argparse
import json
import os
import sys
from collections.abc import Callable, Iterable, Iterator, Mapping
from dataclasses import asdict, dataclass
from pathlib import Path

import psycopg
from docta_orchestrator.jsonl import read_records
from docta_orchestrator.loop import Search
from docta_orchestrator.models.dig import revealed
from docta_orchestrator.models.keyword import compared
from docta_orchestrator.search import Hit, search

from docta_train.chain_truth import Bridge, Key, chain_bridges
from docta_train.reading import MAX_LEN, readable
from docta_train.trap_claims import with_claims


@dataclass(frozen=True)
class Example:
    world_id: str
    question_id: str
    split: str
    question: str
    excerpts: tuple[Hit, ...]
    label: bool  # True: the excerpts are enough to answer


def enough(question: dict, hits: Iterable[Hit]) -> bool:
    """Every needed source read. A delexicalised question (delex-v0) names
    groups instead: any passage of each group will do, as several passages
    may state the same value."""
    read = {h.source_id for h in hits}
    if "claim_sources" in question:  # a trap: any value for its fact (trap_claims)
        return bool(read & set(question["claim_sources"]))
    if not question["answerable"]:
        return False
    if "required_groups" in question:
        return all(read & set(group) for group in question["required_groups"])
    return set(question["required_sources"]) <= read


def build_examples(
    questions: Iterable[dict],
    search_for: Callable[[str], Search],
    split: str,
    bridges: Mapping[Key, Bridge] | None = None,
    max_len: int = MAX_LEN,
) -> Iterator[Example]:
    """One example per question, searched the way the models plan: a single
    query made of the question itself. Each question gets a second one, as
    core_bridge sees it in round 2: what it holds once a name it brought in
    was searched (see dug_name). Questions already enough dig too: were
    only "not enough" ones dug, the number of excerpts alone would give the
    label away. Both hold only what the core can read (see readable)."""
    for q in questions:
        search, text = search_for(q["world_id"]), q["text"]
        hits = readable(text, search(text), max_len)
        yield Example(q["world_id"], q["question_id"], split, text, hits, enough(q, hits))
        name = dug_name(q, hits, bridges or {})
        if name:
            read = {h.source_id for h in hits}
            more = hits + tuple(h for h in search(name) if h.source_id not in read)
            dug = readable(text, more, max_len)
            if dug == hits:
                continue  # nothing new fits: the same example twice would weigh double
            yield Example(q["world_id"], q["question_id"], split, text, dug, enough(q, dug))


def dug_name(question: dict, hits: tuple[Hit, ...], bridges: Mapping[Key, Bridge]) -> str | None:
    """The name core_bridge would search next: a chain's bridge once its link
    was read (where the Read core learns to point); otherwise, as a stand-in
    for wherever the core points, the first name a sentence about the
    subject brings in. Comparisons never dig. Evaluate thus sees more read
    than needed on every shape, not only on chains that have an answer."""
    # A delexicalised question says its shape: real names ("aiguille du
    # Tour") escape the wording pattern compared() reads.
    if question.get("shape") == "compare" or compared(question["text"]):
        return None
    bridge = bridges.get((question["world_id"], question["question_id"]))
    if bridge and bridge[1] in {h.source_id for h in hits}:
        return bridge[0]
    names = revealed(question["text"], hits)
    return names[0] if names else None


def write_examples(examples: Iterable[Example], path: Path) -> int:
    path.parent.mkdir(parents=True, exist_ok=True)
    count = 0
    with path.open("w", encoding="utf-8") as out:
        for e in examples:
            out.write(json.dumps(asdict(e), ensure_ascii=False) + "\n")
            count += 1
    return count


def read_examples(path: Path) -> Iterator[Example]:
    with path.open(encoding="utf-8") as lines:
        for line in lines:
            r = json.loads(line)
            hits = tuple(Hit(**h) for h in r["excerpts"])
            yield Example(
                r["world_id"], r["question_id"], r["split"], r["question"], hits, r["label"]
            )


def delex_questions(paths: Iterable[Path]) -> dict[str, list[dict]]:
    """Questions of delexicalised domains (schema delex-v0, from
    `delex.load`), merged by split: each domain writes its own train.jsonl."""
    merged: dict[str, list[dict]] = {}
    for path in paths:
        with path.open(encoding="utf-8") as lines:
            for n, line in enumerate(lines, 1):
                r = json.loads(line)
                if r.get("schema") != "delex-v0":
                    raise ValueError(f"{path}:{n}: schema {r.get('schema')!r}, expected delex-v0")
                merged.setdefault(path.stem, []).append(r)
    return merged


def write_delex(conn: psycopg.Connection, paths: list[Path], out: Path, max_len: int) -> None:
    """One file per split; no chain is ever dug (none in this corpus)."""
    for split, questions in delex_questions(paths).items():
        examples = build_examples(
            questions, lambda wid: lambda q: search(conn, wid, q), split, max_len=max_len
        )
        n = write_examples(examples, out / f"{split}.jsonl")
        print(f"delex {split}: {n} examples", file=sys.stderr)


def write_worlds(conn: psycopg.Connection, paths: list[Path], out: Path, max_len: int) -> None:
    for path in paths:
        bridges = chain_bridges(r for _, r in read_records(path))
        questions = (r for _, r in read_records(path) if r["type"] == "question")
        questions = with_claims((r for _, r in read_records(path)), questions)
        search_for = lambda wid: lambda q: search(conn, wid, q)  # noqa: E731
        examples = build_examples(questions, search_for, path.stem, bridges, max_len=max_len)
        n = write_examples(examples, out / f"{path.stem}.jsonl")
        print(f"{path.stem}: {n} examples", file=sys.stderr)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="python -m docta_train.evaluate_data")
    parser.add_argument(
        "splits", type=Path, nargs="+", help="generated splits, e.g. data/train.jsonl"
    )
    parser.add_argument("--out", type=Path, default=Path("data/evaluate"))
    parser.add_argument(
        "--delex", action="store_true", help="inputs are delex-v0 files (delex.load), by split"
    )
    parser.add_argument(
        "--max-len",
        type=int,
        default=MAX_LEN,
        help=f"tokens an example may hold, 1 to {MAX_LEN} (the core's window)",
    )
    return parser


def main(argv: list[str]) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if not 1 <= args.max_len <= MAX_LEN:
        parser.error(f"--max-len must be between 1 and {MAX_LEN}")
    url = os.environ.get("DATABASE_URL")
    if not url:
        print("error: DATABASE_URL is not set (see .env.example)", file=sys.stderr)
        return 2
    write = write_delex if args.delex else write_worlds
    try:
        with psycopg.connect(url, autocommit=True) as conn:
            write(conn, args.splits, args.out, args.max_len)
    except (OSError, ValueError, psycopg.Error) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
