"""Runs the trained core on a split, next to the fake models' predictions.

`python -m docta_train.run_core data/test.jsonl --checkpoint models/core_evaluate/model.pt`
"""

import argparse
import os
import sys
from pathlib import Path

import psycopg
from docta_orchestrator.baseline import questions_of, run_models
from docta_orchestrator.protocol import VARIANTS, run_on_split
from docta_orchestrator.search import search
from docta_orchestrator.sourcier import Store, Unanswered, known

from docta_train.bridge_model import CoreBridgeModel
from docta_train.confront_core import (
    ConfrontedBridgeModel,
    ConfrontedNetModel,
    ConfrontedReadModel,
    ReadConfrontedBridgeModel,
    ReadConfrontedModel,
    ReadConfrontedNetModel,
)
from docta_train.core_model import CoreChainModel, CoreEvaluateModel
from docta_train.net_model import CoreNetModel
from docta_train.predictor import Predictor
from docta_train.read_model import CoreReadModel
from docta_train.reader import ReadPredictor


def parse_args(argv: list[str]) -> argparse.Namespace:
    p = argparse.ArgumentParser(prog="python -m docta_train.run_core")
    p.add_argument("split", type=Path)
    p.add_argument("--checkpoint", type=Path, default=Path("models/core_evaluate/model.pt"))
    p.add_argument("--out", type=Path, default=Path("predictions"))
    p.add_argument("--traces", type=Path, default=Path("data/traces"))
    p.add_argument("--threshold", type=float, default=0.5)
    p.add_argument("--reader", type=Path, default=Path("models/core_read/model.pt"),
                   help="a Read core; with it, the three models that read run")  # fmt: skip
    p.add_argument("--confront", nargs="?", const="rule", choices=("rule", "read"),
                   help="the models that read weigh disagreeing sources, read by "
                        "templates (rule) or by the cores (read)")  # fmt: skip
    p.add_argument("--human", type=Path,
                   help="run the human-correction protocol into this directory")  # fmt: skip
    p.add_argument("--sourcier", nargs=argparse.REMAINDER, metavar="PROGRAM STORES [OPTION...]",
                   help="last: search Sourcier stores, one a world under STORES, in place "
                        "of the database; the options are the stores' limits")  # fmt: skip
    return p.parse_args(argv)


def stores(program: str, folder: str, *options: str):
    """A world's search in its Sourcier store, with what its filler said."""

    def search_for(world_id: str):
        directory = Path(folder) / world_id
        return Store(Path(program), directory, options, known(directory)).search

    return search_for


READ_MODELS = ("core_read", "core_bridge", "core_net")  # the models that need a Read core


def build_models(args: argparse.Namespace) -> list:
    core = Predictor(args.checkpoint)
    models = [CoreEvaluateModel(core, args.threshold), CoreChainModel(core, args.threshold)]
    if args.reader.exists():
        reader = ReadPredictor(args.reader)
        reading = {"rule": (ConfrontedReadModel, ConfrontedBridgeModel, ConfrontedNetModel),
                   "read": (ReadConfrontedModel, ReadConfrontedBridgeModel, ReadConfrontedNetModel),
                   None: (CoreReadModel, CoreBridgeModel, CoreNetModel)}[args.confront]  # fmt: skip
        models += [model(core, reader, args.threshold) for model in reading]
    else:
        # Every core_*.jsonl (or protocol file) is scored: an old run must not
        # pass for this one.
        stale = (
            [args.human / f"{m}.{v}.jsonl" for m in READ_MODELS for v in VARIANTS]
            if args.human
            else [args.out / f"{m}.jsonl" for m in READ_MODELS]
        )
        for path in stale:
            path.unlink(missing_ok=True)
    return models


def unusable(args: argparse.Namespace, url: str | None) -> str | None:
    """Why the run has nothing to search, if so."""
    if args.sourcier is not None and len(args.sourcier) < 2:
        return "--sourcier takes the program, then the folder of stores"
    if args.sourcier is not None and args.human:
        return "--human searches the database: it cannot be asked with --sourcier"
    if not url and args.sourcier is None:
        return "DATABASE_URL is not set (see .env.example)"
    return None


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    url = os.environ.get("DATABASE_URL")
    if why := unusable(args, url):
        print(f"error: {why}", file=sys.stderr)
        return 2
    try:
        if args.human and args.split.is_dir():
            # The protocol plays a person who knows a chain's bridge: the
            # worlds have one per question, real text has no such record.
            raise ValueError(f"{args.split}: the human protocol needs a world split")
        models = build_models(args)
        if args.human:
            # The chain models only: the protocol corrects a bridge mid-way.
            run_on_split(args.split, models[1:], args.human)
            return 0
        questions = questions_of(args.split)
        if args.sourcier is not None:
            run_models(questions, models, stores(*args.sourcier), args.out, args.traces)
            return 0
        # Never empty here: unusable() refused a run with neither search.
        with psycopg.connect(url or "", autocommit=True) as conn:
            search_for = lambda wid: lambda q: search(conn, wid, q)  # noqa: E731
            run_models(questions, models, search_for, args.out, args.traces)
    except (OSError, ValueError, Unanswered, psycopg.Error) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
