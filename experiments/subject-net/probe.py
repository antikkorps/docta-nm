"""Calibration of the subject net on Read examples, before the loop.

One rule for every question, no wording read: the answer's sentence must name
the question's subject (one hop) or the bridge the core read, itself brought
in by a sentence about the subject (chain). Otherwise a warning, and the core
reads again only the sentences that name the bridge and not the subject. The
Evaluate core's judgement of that second reading is not played here. Ground
truth only scores and labels the rows.

`uv run python experiments/subject-net/probe.py READ_VAL WORLDS_VAL MODEL...`
"""

import collections
import json
import re
import sys
from pathlib import Path

from docta_orchestrator.models.keyword import capitalised_words
from docta_orchestrator.search import Hit
from docta_train.read_data import read_reads
from docta_train.reader import ReadPredictor


def groups(hit):
    found = []
    for sentence in re.split(r"(?<=\.)\s+", hit.body):
        # A sentence that names no one is about whom the one before named.
        if found and not capitalised_words(sentence):
            found[-1] += " " + sentence
        else:
            found.append(sentence)
    return found


def naming(excerpts, words, without=frozenset()):
    kept = []
    for h in excerpts:
        named = [(g, set(capitalised_words(g))) for g in groups(h)]
        said = [g for g, names in named if words & names and not without & names]
        if said:
            kept.append(Hit(h.source_id, h.title, " ".join(said), h.reliability))
    return kept


def holds(hits, found):
    word = r"\b" + re.escape(found[0]) + r"\b"
    return any(h.source_id == found[1] and re.search(word, h.body) for h in hits)


def net(core, question, excerpts):
    """(first reading, final reading, what happened)"""
    first = core.read(question, excerpts)
    if first is None:
        return first, first, "no reading"
    subject = set(capitalised_words(question))
    about = naming(excerpts, subject)
    if holds(about, first):
        return first, first, "names the subject"
    bridge = core.bridge(question, excerpts)
    if bridge and not set(bridge[0].split()) & subject and holds(about, bridge):
        near = naming(excerpts, set(bridge[0].split()))
        if holds(near, first):
            return first, first, "names the bridge"
        beyond = naming(excerpts, set(bridge[0].split()), without=frozenset(subject))
        again = core.read(question, beyond) if beyond else None
        return first, again, "warning: read again"
    return first, first, "unverified, kept"


def families(worlds):
    found = {}
    records = (json.loads(line) for line in Path(worlds).read_text().splitlines())
    for r in records:
        if r["type"] == "question":
            family = "chain" if r["hops"] == 2 else "one hop"
            key = r["world_id"], r["question_id"]
            found[key] = "compare" if r["primitive"] == "compare" else family
    return found


def main(val, worlds, *models):
    family = families(worlds)
    examples = [e for e in read_reads(Path(val)) if e.head == "answer" and e.answer]
    for model in models:
        core, rows = ReadPredictor(Path(model)), collections.defaultdict(lambda: [0, 0, 0])
        for e in examples:
            asked = family.get((e.world_id, e.question_id), "unknown")
            if asked == "compare":
                continue  # read option by option: the net leaves them alone
            first, final, how = net(core, e.question, e.excerpts)
            for row in (asked, f"  {asked}: {how}"):
                rows[row][0] += (first and first[0]) == e.answer
                rows[row][1] += (final and final[0]) == e.answer
                rows[row][2] += 1
        print(model)
        for row, (before, after, n) in sorted(rows.items(), key=lambda kv: kv[0].strip()):
            print(f"  {row:36} {100 * before / n:5.1f} -> {100 * after / n:5.1f}  n={n}")


if __name__ == "__main__":
    main(*sys.argv[1:])
