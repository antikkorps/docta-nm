"""val's exact answer per clause, by how the question was said: bare, in a
seen form, or in a form holding val's own lead or close.

Usage (from the worktree that trained the cores):
  uv run python experiments/question-grammar/by_form.py READ_VAL SEEN LOG...
READ_VAL is Read's val.jsonl, SEEN worldgen's templates_seen.json, each LOG a
core's log.jsonl. A log gives a rate per question shape; the shapes'
sizes are counted here from READ_VAL with the same function.
"""

import collections
import json
import sys

from docta_train.shortcut import shape
from forms import VAL_CLOSE, VAL_LEAD, bare, form, seen_forms


def said(question: str, leads: list[str], closes: list[str]) -> tuple[str, str]:
    """(clause shape, "bare" | "seen" | "held") of one val question."""
    lead, close = form(question, [*leads, VAL_LEAD], [*closes, VAL_CLOSE])
    how = "held" if lead == VAL_LEAD or close == VAL_CLOSE else "seen" if lead or close else "bare"
    return shape(bare(question, lead, close)), how


def sizes(read_val: str, leads: list[str], closes: list[str]) -> dict:
    """shape as logged → (clause shape, how, examples), every head as logged."""
    out: dict = {}
    with open(read_val, encoding="utf-8") as lines:
        for e in map(json.loads, lines):
            key = shape(e["question"])
            clause, how = said(e["question"], leads, closes)
            n = out.get(key, (clause, how, 0))[2]
            out[key] = (clause, how, n + 1)
    return out


def table(log: str, groups: dict) -> None:
    with open(log, encoding="utf-8") as lines:
        for epoch in map(json.loads, lines):
            tally: dict = collections.defaultdict(lambda: [0.0, 0])
            for key, rate in epoch["val_by_shape"].items():
                if key in groups:
                    clause, how, n = groups[key]
                    tally[clause, how][0] += rate * n
                    tally[clause, how][1] += n
            print(f"{log} epoch {epoch['epoch']}")
            for clause in sorted({c for c, _ in tally}):
                cells = [
                    f"{how} {100 * tally[clause, how][0] / tally[clause, how][1]:5.1f} "
                    f"(n={tally[clause, how][1]})"
                    for how in ("bare", "seen", "held")
                    if tally[clause, how][1]
                ]
                print(f"  {clause:68} {'  '.join(cells)}")


if __name__ == "__main__":
    val, seen, *logs = sys.argv[1:]
    groups = sizes(val, *seen_forms(seen))
    for log in logs:
        table(log, groups)
