"""Runs the plan: a marker per finished step, so a rerun resumes where it stopped.

A shared (data) step failing stops everything: every core depends on it. A
seed's step failing alerts, and only that seed's later steps are skipped, so
one bad seed never costs the other four a night. A step whose log stops
moving is reported stalled, then stopped.
"""

import subprocess
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

from docta_train.pipeline.plan import Step


@dataclass
class Report:
    failed: list[str] = field(default_factory=list)
    skipped: list[str] = field(default_factory=list)
    stopped: bool = False


def _epoch(folder: Path) -> int:
    import torch  # only when a fit resumes: planning and tests stay light

    return int(torch.load(folder / "last.pt", weights_only=True)["epoch"])


def resumed(argv: tuple[str, ...], folder: Path, epoch_of=_epoch) -> tuple[str, ...] | None:
    """The fit's argv to finish from its last checkpoint; None when nothing is left."""
    if not (folder / "last.pt").exists():
        return argv
    i = argv.index("--epochs") + 1
    left = int(argv[i]) - epoch_of(folder)
    if left <= 0:
        return None
    return (*argv[:i], str(left), *argv[i + 1 :], "--resume")


@dataclass
class Runner:
    notify: Callable[[str], None]
    poll: float = 30.0
    stall: float = 60 * 60.0  # a fit logs once an epoch (about 30 min on the Mac GPU)
    kill_after: float = 3 * 60 * 60.0
    tries: int = 3
    epoch_of: Callable[[Path], int] = _epoch

    def _watch(self, proc: subprocess.Popen, step: Step) -> int:
        warned = False
        while proc.poll() is None:
            time.sleep(self.poll)
            quiet = time.time() - step.log.stat().st_mtime
            if quiet > self.kill_after:
                proc.kill()
                proc.wait()
                return -9
            if quiet > self.stall and not warned:
                self.notify(f"{step.name} stalled: log silent for {quiet / 60:.0f} min")
                warned = True
        return proc.returncode

    def _command(self, step: Step, argv: tuple[str, ...]) -> int:
        with step.log.open("a") as log:
            log.write(f"$ {' '.join(argv)}\n")
            log.flush()
            proc = subprocess.Popen(argv, stdout=log, stderr=subprocess.STDOUT)
            return self._watch(proc, step)

    def _once(self, step: Step) -> bool:
        for i, argv in enumerate(step.commands):
            if i == 0 and step.resume is not None:
                argv = resumed(argv, step.resume, self.epoch_of)
                if argv is None:
                    continue
            if self._command(step, argv) != 0:
                return False
        return True

    def _attempt(self, step: Step) -> bool:
        step.log.parent.mkdir(parents=True, exist_ok=True)
        tries = self.tries if step.resume is not None else 1
        return any(self._once(step) for _ in range(tries))

    def run(self, steps: list[Step]) -> Report:
        report = Report()
        lost = set()
        for step in steps:
            if step.done.exists():
                continue
            if lost & set(step.needs):
                report.skipped.append(step.name)
                lost.add(step.name)
                continue
            if self._attempt(step):
                step.done.parent.mkdir(parents=True, exist_ok=True)
                step.done.touch()
                continue
            report.failed.append(step.name)
            lost.add(step.name)
            self.notify(f"{step.name} failed (log: {step.log})")
            if step.seed is None:
                report.stopped = True
                break
        return report
