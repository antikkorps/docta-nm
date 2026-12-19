"""Command-line options of `python -m docta_train.fit_read`."""

import argparse
from pathlib import Path

from docta_train import checkpoint
from docta_train.fit_args import DEFAULT_WARMUP, within


def parse_args(argv: list[str]) -> argparse.Namespace:
    p = argparse.ArgumentParser(prog="python -m docta_train.fit_read")
    p.add_argument("--data", type=Path, default=Path("data/read"))
    p.add_argument("--out", type=Path, default=Path("models/core_read"))
    p.add_argument("--epochs", type=int, default=2)
    p.add_argument("--batch", type=int, default=32)
    p.add_argument("--lr", type=float, default=1e-3)
    p.add_argument("--warmup", type=within(int, 0, float("inf")), default=DEFAULT_WARMUP)
    p.add_argument("--dropout", type=within(float, 0, 0.99), default=0.1)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--max-train", type=int, help="cap the training examples read")
    p.add_argument(
        "--max-minutes",
        type=float,
        help="start no epoch that would likely end past this budget (the first always runs)",
    )
    p.add_argument(
        "--overlap",
        action="store_true",
        help="flag excerpt words the question also holds (kept by the checkpoint)",
    )
    p.add_argument(
        "--decay",
        action="store_true",
        help="cosine fall of the rate to a tenth by the last step, after the warmup",
    )
    p.add_argument(
        "--date-roles",
        action="store_true",
        help="read the numbers of a date as its day and its year (kept by the vocabulary)",
    )
    p.add_argument(
        "--asked-role",
        action="store_true",
        help="read the option a comparison asks about as one token, wherever it is named "
        "(kept by the vocabulary)",
    )
    p.add_argument(
        "--hide-words",
        type=within(float, 0, 1),
        default=0.0,
        help="in training, read each plain word of an excerpt as unknown with this probability",
    )
    p.add_argument(
        "--hide-sentences",
        type=within(float, 0, 1),
        default=0.0,
        help="in training, read all the plain words of a sentence as unknown, "
        "with this probability",
    )
    p.add_argument("--max-gb", type=float, default=6.0, help="address-space cap (Linux only)")
    p.add_argument("--threads", type=int, default=2, help="CPU threads left to training")
    p.add_argument("--device", choices=checkpoint.DEVICES, default="cpu",
                   help="where to train; the saved core is a CPU one")  # fmt: skip
    return p.parse_args(argv)
