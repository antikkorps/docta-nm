"""Trains the Evaluate core: `python -m docta_train.fit --data data/evaluate`.

Writes OUT/model.pt (the epoch with the best val accuracy), OUT/last.pt (to resume)
and OUT/log.jsonl. `--resume` adds `--epochs` more to the run in OUT.
"""

import argparse
import hashlib
import json
import math
import random
import sys
import time
from collections.abc import Sequence
from pathlib import Path
from typing import TextIO

import torch

from docta_train import checkpoint, training
from docta_train.evaluate_data import Example, read_examples
from docta_train.fit_args import DEFAULT_LR, build_parser, config_of
from docta_train.guard import protect_machine
from docta_train.model import Config, whole
from docta_train.shortcut import balance, shape, shape_accuracy
from docta_train.training import Batch, EmptySplit, over_budget, require, run_epoch, validate
from docta_train.words import Vocab

Data = list[tuple[list[int], float]]


def encoded(examples: Sequence[Example], vocab: Vocab, max_len: int) -> Data:
    ids = whole([vocab.encode(e.question, e.excerpts) for e in examples], max_len)
    return [(i, float(e.label)) for i, e in zip(ids, examples, strict=True)]


def content(*splits: Sequence[Example]) -> str:
    """A digest of the examples as given, in their order."""
    digest = hashlib.sha256()
    for split in splits:
        for example in split:
            digest.update(repr(example).encode("utf-8"))
        digest.update(b"\x00")
    return digest.hexdigest()


def batches(data: Data, size: int, rng: random.Random | None = None) -> list[Batch]:
    """Fixed-size batches, shuffled by `rng` when given (training)."""
    order = list(range(len(data)))
    if rng is not None:
        rng.shuffle(order)
    chunks = [order[i : i + size] for i in range(0, len(order), size)]
    return [([data[i][0] for i in c], torch.tensor([data[i][1] for i in c])) for c in chunks]


def fit(
    train: Sequence[Example],
    val: Sequence[Example],
    out: Path,
    config: Config,
    epochs: int,
    batch: int,
    lr: float | None,
    seed: int,
    max_minutes: float | None = None,
    resume: bool = False,
    vocab: Vocab | None = None,
    warmup: int = 0,
    decay: bool = False,
    clip: float = 0.0,
    keep_epochs: bool = False,
    weight_decay: float = checkpoint.DEFAULT_WEIGHT_DECAY,
    device: str = "cpu",
) -> dict:
    """Trains from scratch, or `epochs` more on OUT/last.pt with `resume`;
    keeps the epoch with the best validation accuracy in OUT/model.pt. `lr`
    None means the default when fresh, the run's own when resumed. `vocab`
    defaults to the one learned from `train`. `decay` brings a fresh run's
    rate down by its last epoch; a resume keeps its own recipe.
    `keep_epochs` also saves OUT/epoch-N.pt each epoch."""
    checkpoint.device_of(device)  # refused before anything is written
    require(train, "train")
    require(val, "val")
    out.mkdir(parents=True, exist_ok=True)
    # Sizes and vocabulary cannot see a changed label or order: the content can.
    data = {"seed": seed, "batch": batch, "train": len(train), "val": len(val),
            "content": content(train, val)}  # fmt: skip
    steps = math.ceil(len(train) / batch)  # an epoch's steps, as batches() cuts it
    vocab = vocab or Vocab.build(train)  # from train only: val stays unseen
    vocab = Vocab(vocab.words, config.name_runs)
    if resume:
        run = checkpoint.resume(out / "last.pt", config, vocab, lr, data, device)
    else:
        run = fresh_run(config, vocab, lr, seed, warmup, decay, clip, epochs * steps,
                        weight_decay, device)  # fmt: skip
    train_data = encoded(train, vocab, config.max_len)
    val_data = (encoded(val, vocab, config.max_len), [shape(e.question) for e in val])
    with (out / "log.jsonl").open("a" if resume else "w", encoding="utf-8") as log:
        keep = out if keep_epochs else None
        train_epochs(run, train_data, val_data, batch, epochs, out, data, log, max_minutes, keep)
    return {"best": run.best, "parameters": sum(p.numel() for p in run.model.parameters())}


def train_epochs(
    run: checkpoint.Run, train_data: Data, val_data: tuple[Data, list[str]], batch: int,
    epochs: int, out: Path, data: dict, log: TextIO, max_minutes: float | None,
    keep: Path | None = None,
) -> None:  # fmt: skip
    """Saves and logs each epoch; stops early only on the time budget."""
    start = time.monotonic()
    for _ in range(epochs):
        began = time.monotonic()
        metrics = next_epoch(run, train_data, *val_data, batch)
        # Best, then last, then the log: a run killed in between resumes from
        # an epoch whose best is already saved and whose line is not yet logged.
        if run.best is metrics:
            checkpoint.save_best(run, metrics, out / "model.pt")
        checkpoint.save_last(run, out / "last.pt", data)
        if keep is not None:
            checkpoint.save_best(run, metrics, keep / f"epoch-{run.epoch}.pt")
        log.write(json.dumps({**metrics, "minutes": (time.monotonic() - start) / 60}) + "\n")
        log.flush()
        now = time.monotonic()
        if over_budget(now - start, now - began, max_minutes):
            break


def fresh_run(
    config: Config, vocab: Vocab, lr: float | None, seed: int,
    warmup: int, decay: bool, clip: float, total: int,
    weight_decay: float = checkpoint.DEFAULT_WEIGHT_DECAY, device: str = "cpu",
) -> checkpoint.Run:  # fmt: skip
    """`decay` ends on the run's last step; a run no longer than its warmup
    would never decay, so it is refused rather than trained flat unawares."""
    if decay and total <= warmup:
        raise ValueError(f"--decay needs more steps than the warmup ({total} <= {warmup})")
    lr = DEFAULT_LR if lr is None else lr
    return checkpoint.fresh(
        config, vocab, lr, seed, warmup, total if decay else 0, clip, weight_decay, device
    )


def next_epoch(
    run: checkpoint.Run, train_data: Data, val_data: Data, shapes: Sequence[str], batch: int
) -> dict:
    """One epoch of training then validation; `run` moves to it."""
    run.epoch += 1
    norms: list[float] = []
    loss = run_epoch(
        run.model, run.optimiser, batches(train_data, batch, run.rng), run.warmup, norms
    )
    metrics = {"epoch": run.epoch, "train_loss": loss} | training.norm_stats(norms, run.warmup.clip)
    metrics |= validate(run.model, batches(val_data, batch), shapes)
    if better(metrics, run.best):
        run.best = metrics
    return metrics


def better(metrics: dict, best: dict | None) -> bool:
    """Accuracy is the score reported, so it picks the epoch kept. The loss
    only breaks ties: an overconfident core's loss can rise while it gets
    more answers right (palier 1, seed 2: 55% at the lowest loss, 71% later)."""
    if best is None:
        return True
    key = (metrics["val_accuracy"], -metrics["val_loss"])
    return key > (best["val_accuracy"], -best["val_loss"])


def load(args: argparse.Namespace) -> tuple[list[Example], list[Example], dict[str, float], Vocab]:
    """Train and val as trained on, and what guessing from the shape scores
    before and after balancing: above that line, the core reads. Caps apply
    first, so balancing is never undone by a cut and both scores see the same
    examples. The vocabulary is learned before balancing, which picks by label."""
    train = list(read_examples(args.data / "train.jsonl"))[: args.max_train]
    val = list(read_examples(args.data / "val.jsonl"))[: args.max_val]
    require(train, "train")
    require(val, "val")
    shortcut = {"unbalanced": shape_accuracy(train, val)}
    vocab = Vocab.build(train, args.min_worlds)
    if not args.no_balance:
        train, val = balance(train, args.seed), balance(val, args.seed)
    return train, val, shortcut | {"trained_on": shape_accuracy(train, val)}, vocab


def announce(shortcut: dict[str, float], train: Sequence[Example], val: Sequence[Example]) -> None:
    # Printed before hours of training, so a run can be judged from its first log line.
    print(
        f"shape alone on val: {shortcut['unbalanced']:.3f} unbalanced, "
        f"{shortcut['trained_on']:.3f} as trained on ({len(train)} train, {len(val)} val)",
        file=sys.stderr,
    )


def main(argv: list[str]) -> int:
    args = build_parser().parse_args(argv)
    protect_machine(max_gb=args.max_gb, threads=args.threads)
    try:
        checkpoint.device_of(args.device)  # before the minutes spent loading
        train, val, shortcut, vocab = load(args)
    except EmptySplit as e:  # no data: balancing is not the cause
        print(f"error: {e}", file=sys.stderr)
        return 1
    except OSError as e:
        print(f"error: {e} (run `just evaluate-data` first)", file=sys.stderr)
        return 1
    except ValueError as e:
        print(f"error: {e} (balancing drops shapes with one label; see --no-balance)",
              file=sys.stderr)  # fmt: skip
        return 1
    announce(shortcut, train, val)
    try:
        report = fit(
            train, val, args.out, config_of(args), args.epochs, args.batch,
            args.lr, args.seed, args.max_minutes,
            resume=args.resume, vocab=vocab, warmup=args.warmup,
            decay=args.decay, clip=args.clip, keep_epochs=args.keep_epochs,
            weight_decay=args.weight_decay, device=args.device,
        )  # fmt: skip
    except (OSError, ValueError) as e:  # --out unwritable, a ResumeError, examples too long
        print(f"error: {e}", file=sys.stderr)
        return 1
    print(json.dumps(report | {"shape_accuracy": shortcut}, indent=2), file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
