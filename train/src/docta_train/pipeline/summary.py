"""The loop's scores over the seeds: median (lowest–highest), never one seed alone."""

import json
from pathlib import Path
from statistics import median

MEASURES = (
    ("accuracy", lambda m: m["overall"]["accuracy"]),
    ("justified", lambda m: m["overall"]["justified_accuracy"]),
    ("chain", lambda m: m["by_primitive"]["chain"]["accuracy"]),
    ("abst F1", lambda m: m["overall"]["abstention_f1"]),
)


def _cell(values: list[float]) -> str:
    v = [100 * x for x in values]
    return f"{median(v):.1f} ({min(v):.1f}–{max(v):.1f})"


def _row(root: Path, split: str, seeds: tuple[int, ...]) -> str:
    found = []
    for k in seeds:
        path = root / "loop" / split / f"s{k}" / "scores.json"
        if path.exists():
            found.append(json.loads(path.read_text())["models"]["core_read"])
    if not found:
        return f"{split:<6} no seed finished"
    cells = "  ".join(f"{name} {_cell([get(m) for m in found])}" for name, get in MEASURES)
    return f"{split:<6} {cells}  seeds {len(found)}/{len(seeds)}"


def table(root: Path, splits: tuple[str, ...], seeds: tuple[int, ...]) -> str:
    return "\n".join(_row(root, split, seeds) for split in splits)
