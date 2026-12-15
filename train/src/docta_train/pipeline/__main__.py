"""`python -m docta_train.pipeline recipes/loop.toml` (`just retrain-all`).

Rebuilds the data, checks it against the recorded sums, trains every core on
every seed and measures the loop. Rerun the same command to resume: finished
steps are skipped and fits restart from their last checkpoint.
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

from docta_train.pipeline import notify
from docta_train.pipeline.plan import plan
from docta_train.pipeline.preflight import problems
from docta_train.pipeline.recipe import load
from docta_train.pipeline.run import Runner
from docta_train.pipeline.summary import table


def _args(argv: list[str]) -> argparse.Namespace:
    p = argparse.ArgumentParser(prog="python -m docta_train.pipeline")
    p.add_argument("recipe", type=Path)
    p.add_argument("--root", type=Path, help="default runs/<recipe name>")
    p.add_argument("--database", default="docta_retrain", help="a database of its own")
    p.add_argument("--min-gb", type=float, default=40.0)
    p.add_argument("--stall-minutes", type=float, default=60.0)
    p.add_argument("--dry-run", action="store_true", help="list the steps, run none")
    return p.parse_args(argv)


def _git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def same_run(root: Path, info: dict) -> str | None:
    """None when this run may go on; why not, when the commit or recipe changed.

    Finished steps are skipped on a rerun: under another commit or recipe they
    would mix old data or cores with new code.
    """
    path = root / "run.json"
    if not path.exists():
        root.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(info, indent=2) + "\n")
        return None
    first = json.loads(path.read_text())
    keys = ("commit", "recipe_sha256")
    if any(first[k] != info[k] for k in keys):
        was = ", ".join(f"{k} {first[k]}" for k in keys)
        return f"{root} was started under {was}: start a new --root, or delete it"
    return None


def _keep_awake() -> None:
    if sys.platform == "darwin":
        # Idle sleep froze a night of runs once: keep the Mac awake while we live.
        subprocess.Popen(["caffeinate", "-i", "-s", "-w", str(os.getpid())])


def main(argv: list[str]) -> int:
    a = _args(argv)
    recipe = load(a.recipe)
    root = a.root or Path("runs") / recipe.name
    steps = plan(recipe, root, a.recipe)
    if a.dry_run:
        for s in steps:
            print(f"{s.name:<16} {'done' if s.done.exists() else 'to run'}")
        return 0
    url = notify.database(os.environ.get("DATABASE_URL", ""), a.database)
    alert = notify.Alerts(root / "alerts.log")
    found = problems(root, a.min_gb, lambda: _git("status", "--porcelain"),
                     lambda: notify.reach(url))  # fmt: skip
    info = {"commit": _git("rev-parse", "HEAD").strip(),
            "recipe_sha256": hashlib.sha256(a.recipe.read_bytes()).hexdigest(),
            "started": time.strftime("%Y-%m-%d %H:%M")}  # fmt: skip
    if not found and (changed := same_run(root, info)):
        found.append(changed)
    if found:
        alert("preflight: " + "; ".join(found))
        return 1
    _keep_awake()
    os.environ["DATABASE_URL"] = url
    stall = a.stall_minutes * 60
    report = Runner(notify=alert, stall=stall, kill_after=3 * stall).run(steps)
    summary = table(root, recipe.loop.splits, recipe.seeds)
    (root / "summary.txt").write_text(summary + "\n")
    print(summary)
    failed, skipped = report.failed or "none", report.skipped or "none"
    alert(f"retrain-all ended: failed {failed}, skipped {skipped}")
    return 1 if report.failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
