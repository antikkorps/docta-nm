"""How often a model abstains on answerable questions whose sources use a wording.

For the comparisons one seed loses on `val`: the answerable one-hop and
comparison questions of a split, kept when a sentence stating a required
fact is written with a template holding NEEDLE, and the share each run
abstains on, beside the same share on every other question of the kind.
Ground truth only selects and labels the rows.

`python experiments/narrow-judged/wording_abstention.py WORLDS NEEDLE PREDICTIONS...`
"""

import collections
import json
import sys
from pathlib import Path

KINDS = ("retrieve", "compare")


def rows(path):
    return map(json.loads, Path(path).read_text().splitlines())


def groups(worlds, needle):
    """Each answerable retrieve or compare question, as (primitive, uses the wording)."""
    wording, asked = {}, {}
    for r in rows(worlds):
        if r["type"] == "source":
            for p in r["phrasings"]:
                wording[r["world_id"], r["source_id"], p["fact"]] = p["template"]
        elif r["type"] == "question" and r["answerable"] and r["primitive"] in KINDS:
            asked[r["world_id"], r["question_id"]] = r
    out = {}
    for key, q in asked.items():
        said = (
            wording.get((q["world_id"], s, f), "")
            for f in q["required_facts"]
            for s in q["required_sources"]
        )
        out[key] = (q["primitive"], any(needle in t for t in said))
    return out


def share(abstained, total, group):
    return f"{100 * abstained[group] / total[group]:.1f} % of {total[group]}"


def main(worlds, needle, *predictions):
    group = groups(worlds, needle)
    for path in predictions:
        total, abstained = collections.Counter(), collections.Counter()
        for r in rows(path):
            g = group.get((r["world_id"], r["question_id"]))
            if g is not None:
                total[g] += 1
                abstained[g] += r["abstained"]
        cells = " ".join(
            f"{p} {'with' if w else 'without'}: {share(abstained, total, (p, w))}"
            for p, w in sorted(total)
        )
        print(f"{path}\n  {cells}")


if __name__ == "__main__":
    main(*sys.argv[1:])
