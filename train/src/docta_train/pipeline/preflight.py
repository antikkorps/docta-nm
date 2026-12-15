"""Checks before a run that lasts a night and a day: each found now, not at 3 a.m."""

import shutil
from collections.abc import Callable
from pathlib import Path


def problems(
    root: Path,
    min_gb: float,
    git_status: Callable[[], str],
    reach_db: Callable[[], str | None],
) -> list[str]:
    found = []
    root.mkdir(parents=True, exist_ok=True)
    free = shutil.disk_usage(root).free / 1e9
    if free < min_gb:
        found.append(f"{free:.0f} GB free under {root}, {min_gb:.0f} needed")
    # The run is tied to one commit: an edit during the run would train a mix.
    if git_status().strip():
        found.append("uncommitted changes in the repo: commit or stash them first")
    if (error := reach_db()) is not None:
        found.append(f"database unreachable: {error}")
    return found
