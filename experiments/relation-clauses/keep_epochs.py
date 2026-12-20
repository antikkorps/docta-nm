"""Runs fit_read unchanged, and also keeps each epoch's core as OUT/epoch-N.pt (a reading aid)."""

import sys
from pathlib import Path

from docta_train import fit_read

seen = {"epoch": 0}
_prepared, _validate = fit_read.prepared, fit_read.validate


def prepared(*a, **k):
    out = _prepared(*a, **k)
    seen["vocab"] = out[1]
    return out


def validate(model, *a, **k):
    metrics = _validate(model, *a, **k)
    seen["epoch"] += 1
    fit_read.save(model, seen["vocab"], metrics, seen["out"] / f"epoch-{seen['epoch']}.pt")
    return metrics


argv = sys.argv[1:]
seen["out"] = Path(argv[argv.index("--out") + 1])
fit_read.prepared, fit_read.validate = prepared, validate
raise SystemExit(fit_read.main(argv))
