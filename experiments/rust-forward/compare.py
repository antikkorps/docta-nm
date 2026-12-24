"""The Rust engine against PyTorch on a trained Evaluate core.

Draws N examples by a fixed seed, gives the same token ids to both, and
prints the largest difference of logits, the decisions that differ and the
time each takes an example, on one thread. The engine's time counts its
start and the reading of the ids as text, which PyTorch's does not.

`uv run python experiments/rust-forward/compare.py CHECKPOINT EXAMPLES.jsonl ENGINE [N]
[--break nudge|global]`

`--break` is the calibration: the engine is given a core changed on purpose
(one weight moved by 0.01, or the local heads read as global ones), and the
comparison must show it.
"""

import argparse
import json
import random
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import torch
from docta_train.evaluate_data import read_examples
from docta_train.export_core import export
from docta_train.model import pad_batch
from docta_train.predictor import Predictor
from docta_train.reading import readable


def drawn(core: Predictor, path: Path, n: int) -> tuple[list[list[int]], list[str]]:
    """Token ids of `n` examples, read whole as the loop serves them, and
    the same examples as the text the engine can be asked with."""
    examples = list(read_examples(path))
    random.Random(0).shuffle(examples)
    ids, texts = [], []
    for example in examples[:n]:
        excerpts = readable(example.question, example.excerpts, core.config.max_len)
        ids.append(core.vocab.encode(example.question, excerpts))
        said = [{"title": h.title, "body": h.body} for h in example.excerpts]
        texts.append(json.dumps({"question": example.question, "excerpts": said}))
    return ids, texts


def broken(core_file: Path, how: str) -> None:
    """Changes the exported core so the engine must disagree with PyTorch."""
    head, _, values = core_file.read_bytes().partition(b"\n")
    told = json.loads(head)
    if how == "global":
        told["config"]["local_heads"] = 0
    else:
        # The first value of the first layer's feed-forward weight.
        sizes = [t["shape"] for t in told["tensors"]]
        names = [t["name"] for t in told["tensors"]]
        before = names.index("encoder.layers.0.linear1.weight")
        at = 4 * sum(torch.Size(s).numel() for s in sizes[:before])
        moved = struct.unpack_from("<f", values, at)[0] + 0.01
        values = values[:at] + struct.pack("<f", moved) + values[at + 4 :]
    core_file.write_bytes(json.dumps(told).encode() + b"\n" + values)


def by_pytorch(core: Predictor, ids: list[list[int]]) -> tuple[list[float], float]:
    torch.set_num_threads(1)
    start = time.perf_counter()
    with torch.no_grad():
        logits = [core.model(*pad_batch([seq])).item() for seq in ids]
    return logits, time.perf_counter() - start


def by_engine(engine: str, core_file: Path, lines: list[str]) -> tuple[list[float], float]:
    asked = "".join(line + "\n" for line in lines)
    start = time.perf_counter()
    run = subprocess.run(
        [engine, "evaluate", str(core_file)], input=asked, capture_output=True, text=True
    )
    spent = time.perf_counter() - start
    if run.returncode != 0:
        raise SystemExit(f"engine failed: {run.stderr.strip()}")
    return [float(line) for line in run.stdout.split()], spent


def asked(argv: list[str]) -> argparse.Namespace:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("checkpoint")
    p.add_argument("examples")
    p.add_argument("engine")
    p.add_argument("n", type=int, nargs="?", default=2000)
    # A choice, so a mistyped calibration cannot run as the plain measure.
    p.add_argument("--break", dest="how", choices=("nudge", "global"))
    # The engine is given the text and makes the tokens itself.
    p.add_argument("--text", action="store_true")
    return p.parse_args(argv)


def main(argv: list[str]) -> None:
    args = asked(argv)
    checkpoint, examples, engine, n, how = (
        args.checkpoint, args.examples, args.engine, args.n, args.how,
    )  # fmt: skip
    core = Predictor(Path(checkpoint))
    ids, texts = drawn(core, Path(examples), n)
    lines = texts if args.text else [json.dumps(seq) for seq in ids]
    with tempfile.TemporaryDirectory() as folder:
        core_file = Path(folder) / "core.bin"
        export(Path(checkpoint), core_file)
        if how:
            broken(core_file, how)
        ours, engine_time = by_engine(engine, core_file, lines)
    theirs, torch_time = by_pytorch(core, ids)
    largest = max(abs(a - b) for a, b in zip(ours, theirs, strict=True))
    differ = sum((a > 0) != (b > 0) for a, b in zip(ours, theirs, strict=True))
    tokens = sorted(len(seq) for seq in ids)
    name = f"{checkpoint}{' broken: ' + how if how else ''}{' from text' if args.text else ''}"
    print(f"{name}: {len(ids)} examples, {tokens[len(tokens) // 2]} tokens median")
    print(f"  longest {tokens[-1]} tokens")
    print(f"  largest difference of logits {largest:.2e}; decisions that differ {differ}")
    each = 1000 / len(ids)
    print(f"  ms an example: PyTorch {each * torch_time:.2f}, engine {each * engine_time:.2f}")


if __name__ == "__main__":
    main(sys.argv[1:])
