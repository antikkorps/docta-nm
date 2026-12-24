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
from docta_orchestrator.search import Hit
from docta_train.export_core import export
from docta_train.model import Config, CoreEvaluate, pad_batch
from docta_train.reading import readable
from docta_train.words import BODY, SPECIAL, SRC, STOP, Vocab
from token_cases import CASES, VOCABS

CLS = SPECIAL.index("<cls>")
# The cores read the richest vocabulary of the token cases, so the same
# hand-written texts can be asked of them from end to end.
WORDS = VOCABS[2][1]
VOCAB = len(WORDS)
# Two shapes, so no branch of the pass goes unchecked: the flag and local
# heads on, then both off with heads wide enough for the engine's wide sums
# and a feed-forward width that is not a multiple of eight.
CORES = {
    "tiny": Config(d_model=16, layers=2, heads=4, ff=32, max_len=64, local_heads=2, overlap=True),
    "plain": Config(d_model=32, layers=1, heads=2, ff=20, max_len=48, local_heads=0),
}
# Shapes the drawn sequences never take: one token, no source, a mark alone.
ODD = ([CLS], [SRC], [STOP], [CLS, 9, 9, 12], [CLS, 9, BODY, 9, STOP, 9], [CLS, CLS, 9, SRC, 9])


def sequence(rng: random.Random, max_len: int) -> list[int]:
    """A question, then one to three sources; words may repeat across them,
    and marks fall among the words too, so the sentence mask meets odd
    shapes. Never <pad>: the engine reads one sequence whole."""
    word = lambda: rng.randrange(1, VOCAB)  # noqa: E731
    ids = [CLS] + [word() for _ in range(rng.randrange(3, 8))]
    for _ in range(rng.randrange(1, 4)):
        ids += [SRC] + [word() for _ in range(rng.randrange(1, 4))] + [BODY]
        for _ in range(rng.randrange(1, 3)):
            ids += [word() for _ in range(rng.randrange(2, 7))] + [STOP]
    return ids[:max_len]


def write(out: Path, name: str, config: Config) -> None:
    model = CoreEvaluate(config, VOCAB).eval()
    state = {"config": config.__dict__, "vocab": list(WORDS), "state": model.state_dict()}
    torch.save(state, out / f"{name}.pt")
    export(out / f"{name}.pt", out / f"{name}.core")
    (out / f"{name}.pt").unlink()
    rng = random.Random(7)
    full = [rng.randrange(1, VOCAB) for _ in range(config.max_len)]
    asked = [*ODD, full, *(sequence(rng, config.max_len) for _ in range(40))]
    with (out / f"{name}.jsonl").open("w") as file, torch.no_grad():
        for ids in asked:
            logit = model(*pad_batch([list(ids)])).item()
            file.write(json.dumps({"ids": list(ids), "logit": logit}) + "\n")
    texts(out, name, config, model)


def texts(out: Path, name: str, config: Config, model: CoreEvaluate) -> None:
    """Each hand-written case as the engine is asked it: the ids of the
    excerpts that fit whole, and PyTorch's logit on them."""
    vocab = Vocab(WORDS, config.name_runs)
    with (out / f"{name}-text.jsonl").open("w", encoding="utf-8") as file, torch.no_grad():
        for question, excerpts in CASES:
            hits = [Hit("s", title, body, 0.5) for title, body in excerpts]
            ids = vocab.encode(question, readable(question, hits, config.max_len))
            row = {"question": question,
                   "excerpts": [{"title": t, "body": b} for t, b in excerpts],
                   "ids": ids, "logit": model(*pad_batch([ids])).item()}  # fmt: skip
            file.write(json.dumps(row, ensure_ascii=False) + "\n")


def tokens(out: Path) -> None:
    """What `words.py` makes of each hand-written case, for each vocabulary."""
    with (out / "tokens.jsonl").open("w", encoding="utf-8") as file:
        for name, words, runs in VOCABS:
            vocab = Vocab(words, runs)
            for question, excerpts in CASES:
                hits = [Hit("s", title, body, 0.5) for title, body in excerpts]
                row = {"vocab": name, "question": question,
                       "excerpts": [{"title": t, "body": b} for t, b in excerpts],
                       "ids": vocab.encode(question, hits)}  # fmt: skip
                file.write(json.dumps(row, ensure_ascii=False) + "\n")
    told = {name: {"words": words, "name_runs": runs} for name, words, runs in VOCABS}
    (out / "vocabs.json").write_text(json.dumps(told, ensure_ascii=False), encoding="utf-8")


def main(out: Path) -> None:
    torch.manual_seed(11)
    for name, config in CORES.items():
        write(out, name, config)
    tokens(out)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
