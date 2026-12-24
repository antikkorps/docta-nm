"""Writes the engine's test fixture: a tiny core of random weights, and what
PyTorch answers on sequences shaped like the loop's (a question, then
sources with a title and sentences). No trained core is needed, so the
engine's tests run anywhere.

`uv run python experiments/rust-forward/fixture.py engine/tests/fixtures`
"""

import json
import random
import sys
from pathlib import Path

import torch
from docta_train.export_core import export
from docta_train.model import Config, CoreEvaluate, pad_batch
from docta_train.words import BODY, SPECIAL, SRC, STOP

CLS = SPECIAL.index("<cls>")
VOCAB = 40
CONFIG = Config(d_model=16, layers=2, heads=4, ff=32, max_len=64, local_heads=2, overlap=True)


def sequence(rng: random.Random) -> list[int]:
    """A question, then one to three sources; words may repeat across them,
    and marks fall among the words too, so the sentence mask meets odd shapes."""
    word = lambda: rng.randrange(2, VOCAB)  # noqa: E731
    ids = [CLS] + [word() for _ in range(rng.randrange(3, 8))]
    for _ in range(rng.randrange(1, 4)):
        ids += [SRC] + [word() for _ in range(rng.randrange(1, 4))] + [BODY]
        for _ in range(rng.randrange(1, 3)):
            ids += [word() for _ in range(rng.randrange(2, 7))] + [STOP]
    return ids[: CONFIG.max_len]


def main(out: Path) -> None:
    torch.manual_seed(11)
    model = CoreEvaluate(CONFIG, VOCAB).eval()
    state = {"config": CONFIG.__dict__, "vocab": ["w"] * VOCAB, "state": model.state_dict()}
    torch.save(state, out / "tiny.pt")
    export(out / "tiny.pt", out / "tiny.core")
    (out / "tiny.pt").unlink()
    rng = random.Random(7)
    with (out / "tiny.jsonl").open("w") as file, torch.no_grad():
        for _ in range(40):
            ids = sequence(rng)
            logit = model(*pad_batch([ids])).item()
            file.write(json.dumps({"ids": ids, "logit": logit}) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
