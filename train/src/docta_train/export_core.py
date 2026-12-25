"""A trained Evaluate or Read core written for the Rust engine.

PyTorch saves a pickle, which only Python reads safely. The engine reads a
format of ours instead: one line of JSON (the core's shape, its vocabulary,
each tensor's name and size, and the token ids the sentence mask counts
on), then every value as a little-endian `f32`, tensors in the order named.

`python -m docta_train.export_core CHECKPOINT OUT`
"""

import json
import pickle
import sys
from dataclasses import asdict
from pathlib import Path

import torch

from docta_train.model import Config
from docta_train.words import BODY, PAD, SPECIAL, SRC, STOP

FORMAT = "docta-core-v2"
# Evaluate, and Read: the same encoder with one score per token and a
# second pointer (`bridge`).
KINDS = ("evaluate", "read")
# The ids the engine's sentence mask and overlap flag are built on: written
# with the weights so the engine never carries its own copy of them.
MARKS = {"pad": PAD, "src": SRC, "body": BODY, "stop": STOP, "words_from": len(SPECIAL)}


def export(checkpoint: Path, out: Path) -> None:
    saved = torch.load(checkpoint, weights_only=True)
    kind = saved.get("kind", "evaluate")
    if kind not in KINDS:
        raise ValueError(f"{checkpoint}: a {kind} core is not one the engine serves")
    state = {name: tensor.to(torch.float32).cpu() for name, tensor in saved["state"].items()}
    head = {
        "format": FORMAT,
        "kind": kind,
        # Through Config, so a core saved before a setting existed carries
        # its default, as it does when PyTorch loads it.
        "config": asdict(Config(**saved["config"])),
        "marks": MARKS,
        # In id order: the engine makes the tokens itself (words.py).
        "vocab": list(saved["vocab"]),
        "tensors": [{"name": n, "shape": list(t.shape)} for n, t in state.items()],
    }
    with out.open("wb") as file:
        file.write(json.dumps(head).encode() + b"\n")
        for tensor in state.values():
            # numpy's "<f4" fixes the byte order whatever machine exports.
            file.write(tensor.numpy().astype("<f4").tobytes())


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: python -m docta_train.export_core CHECKPOINT OUT", file=sys.stderr)
        return 2
    try:
        export(Path(argv[0]), Path(argv[1]))
    except (OSError, ValueError, KeyError, TypeError, pickle.UnpicklingError) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
