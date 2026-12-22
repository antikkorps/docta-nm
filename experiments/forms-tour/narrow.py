"""Does an Evaluate core say enough on a bridge's sentences and its link?

On the two-hop questions where core_net warned (its traces), each Evaluate
core given judges the sentences naming the bridge the warning points at:
what the loop hands it after a second reading. Compared across cores on the
same questions. Ground truth only splits the rows.

`uv run python experiments/forms-tour/narrow.py WORLDS TRACE EVALUATE... [N]`
"""

import collections
import json
import random
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "subject-net"))

from docta_train.predictor import Predictor  # noqa: E402
from judged import gathered  # noqa: E402
from probe import naming  # noqa: E402

sys.path.insert(0, str(Path(__file__).parent))
from blocks import questions  # noqa: E402


def warned(gold, traces):
    """Two-hop questions with a warning, the bridge it names, what was read."""
    for t in map(json.loads, Path(traces).read_text().splitlines()):
        asked = gold.get((t["world_id"], t["question_id"]))
        said = [s["warning"] for s in t["states"] if s.get("warning")]
        about = re.search(r"about (.+?): ", said[-1]) if asked and said else None
        if about:
            yield asked, t["question"], set(about.group(1).split()), gathered(t)


def main(worlds, traces, *rest):
    n = int(rest[-1]) if rest[-1].isdigit() else 400
    cores = [p for p in rest if not p.isdigit()]
    rows = collections.defaultdict(list)
    for asked, q, bridge, read in warned(questions(worlds), traces):
        rows["answerable" if asked["answerable"] else "no source answers"].append(
            (q, naming(read, bridge), read)
        )
    for label, cases in sorted(rows.items()):
        sample = random.Random(0).sample(cases, min(n, len(cases)))
        for path in cores:
            core = Predictor(Path(path))
            narrow = sum(core.prob_enough(q, about) >= 0.5 for q, about, _ in sample if about)
            wide = sum(core.prob_enough(q, read) >= 0.5 for q, _, read in sample)
            print(f"{label} ({len(sample)}), {path.split('/runs/')[1]}:")
            print(f"  enough on the bridge and its link {narrow}, on everything read {wide}")


if __name__ == "__main__":
    main(*sys.argv[1:])
