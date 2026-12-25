"""What a negation weight puts in the files, and what they give away
without reading (PREDICTIONS.md, part A). Ground truth only, no model.

`uv run python experiments/negation-calibration/shares.py DIR...`, each DIR a
generated dataset (train.jsonl, val.jsonl, test.jsonl, ood.jsonl).
"""

import json
import sys
from collections import Counter
from pathlib import Path

from docta_eval.polarity import cases, level
from docta_orchestrator.jsonl import read_records

SPLITS = ("train", "val", "test", "ood")
LINKS = ("lives_in", "member_of", "based_in")
ASKS_DENIAL = ("denial_stated_alone", "denial_beside_plain", "denial_asked_plain_only",
               "denial_asked_neither")  # fmt: skip


def rate(yes: int, total: int) -> float | None:
    return round(yes / total, 3) if total else None


def answerable(seen: Counter, *names: str) -> float | None:
    """The share of answerable questions among those of these cases or
    levels. Counted from the questions: `plain` holds both kinds."""
    yes, no = (sum(seen[n, a] for n in names) for a in (True, False))
    return rate(yes, yes + no)


def traps(records: list[dict], facts: dict) -> dict[str, float | None]:
    """Trapped share of one-hop questions requiring one link fact, by the
    polarity asked. An undecidable trap requires nothing and is left out."""
    seen: Counter = Counter()
    for q in (r for r in records if r["type"] == "question"):
        if q["hops"] == 1 and len(q["required_facts"]) == 1:
            fact = facts[q["world_id"], q["required_facts"][0]]
            if fact["pred"] in LINKS:
                asked = "denial" if fact["negated"] else "plain"
                seen[asked, bool(q["trap"])] += 1
    return {a: rate(seen[a, True], seen[a, True] + seen[a, False]) for a in ("plain", "denial")}


def beside_lies(records: list[dict], facts: dict) -> dict[str, float | None]:
    """Share of denials stated, for links under a false claim and the others."""
    stated = {(r["world_id"], f) for r in records if r["type"] == "source" for f in r["facts"]}
    lied = {(r["world_id"], c["fact"]) for r in records if r["type"] == "source"
            for c in r["false_claims"]}  # fmt: skip
    plain = {(w, f["subj"], f["pred"]): (w, i) for (w, i), f in facts.items() if not f["negated"]}
    seen: Counter = Counter()
    for (w, i), f in facts.items():
        if f["negated"]:
            under = plain[w, f["subj"], f["pred"]] in lied
            seen[under, (w, i) in stated] += 1
    return {name: rate(seen[under, True], seen[under, True] + seen[under, False])
            for name, under in (("under_a_lie", True), ("others", False))}  # fmt: skip


def by_subject(records: list[dict], facts: dict, found: dict) -> dict[str, float | None]:
    """Answerable share of the plain one-hop link questions out of a trap,
    by the kind of their subject: whose link is asked must not say."""
    kinds = {(r["world_id"], e["id"]): e["kind"] for r in records if r["type"] == "world"
             for e in r["entities"]}  # fmt: skip
    seen: Counter = Counter()
    for q in (r for r in records if r["type"] == "question"):
        ids = q["required_facts"] or q["absent_facts"]
        name = level(q, found.get((q["world_id"], q["question_id"])))
        if name in ("plain", "plain_beside_denial", "plain_asked_denial_only"):
            fact = facts[q["world_id"], ids[0]]
            if fact["pred"] in LINKS:
                seen[kinds[q["world_id"], fact["subj"]], q["answerable"]] += 1
    return {k: rate(seen[k, True], seen[k, True] + seen[k, False]) for k in ("person", "guild")}


def read(path: Path) -> dict:
    records = [r for _, r in read_records(path)]
    facts = {(r["world_id"], f["id"]): f for r in records if r["type"] == "world"
             for f in r["facts"]}  # fmt: skip
    found = cases(records)
    questions = [r for r in records if r["type"] == "question"]
    seen = Counter(
        (level(q, found.get((q["world_id"], q["question_id"]))), q["answerable"]) for q in questions
    )
    counts: Counter = Counter()
    for (name, _), n in seen.items():
        counts[name] += n
    own = [r for r in records if r["type"] == "source" and r["copy_of"] is None]
    denying = sum(any(facts[r["world_id"], f]["negated"] for f in r["facts"]) for r in own)
    return {
        "questions": len(questions),
        "counts": dict(sorted(counts.items())),
        "denying_sources": rate(denying, len(own)),
        "answerable": {
            "plain": answerable(seen, "plain"),
            "denial_asked": answerable(seen, *ASKS_DENIAL),
            "denial_asked_plain_stated": answerable(
                seen, "denial_beside_plain", "denial_asked_plain_only"
            ),
            "denial_asked_plain_unstated": answerable(
                seen, "denial_stated_alone", "denial_asked_neither"
            ),
            "plain_asked_denial_stated": answerable(
                seen, "plain_beside_denial", "plain_asked_denial_only"
            ),
        },  # fmt: skip
        "answerable_link_by_subject": by_subject(records, facts, found),
        "trapped": traps(records, facts),
        "denial_stated": beside_lies(records, facts),
    }


def main(argv: list[str]) -> int:
    out = {d: {s: read(Path(d) / f"{s}.jsonl") for s in SPLITS} for d in argv}
    print(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
