"""Runs the plan: a marker per finished step, so a rerun resumes where it stopped.

A shared (data) step failing stops everything: every core depends on it. A
seed's step failing alerts, and only that seed's later steps are skipped, so
one bad seed never costs the other four a night. A step whose log stops
moving and whose processes use no CPU is reported stalled, then stopped
with every process it started.
"""

import os
import signal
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


def _cpu(group: int) -> float:
    """CPU seconds used so far by every process of a step's group."""
    out = subprocess.run(["ps", "-A", "-o", "pgid=,time="], capture_output=True, text=True).stdout
    total = 0.0
    for line in out.splitlines():
        pgid, _, used = line.strip().partition(" ")
        if pgid == str(group):
            days, _, clock = used.strip().rpartition("-")
            parts = [float(x) for x in clock.split(":")]
            seconds = sum(v * 60**i for i, v in enumerate(reversed(parts)))
            total += seconds + 86400 * int(days or 0)
    return total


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
        warned, last, cpu = False, time.time(), _cpu(proc.pid)
        while proc.poll() is None:
            time.sleep(self.poll)
            now, used = time.time(), _cpu(proc.pid)
            # Fits log once an epoch and run_core only at the end: CPU time
            # moving is progress too.
            if used > cpu or step.log.stat().st_mtime > last:
                last, cpu = now, used
            quiet = now - last
            if quiet > self.kill_after:
                os.killpg(proc.pid, signal.SIGKILL)  # uv's child too, not uv alone
                proc.wait()
                return -9
            if quiet > self.stall and not warned:
                self.notify(f"{step.name} stalled: no log line nor CPU for {quiet / 60:.0f} min")
                warned = True
        return proc.returncode

    def _command(self, step: Step, argv: tuple[str, ...]) -> int:
        with step.log.open("a") as log:
            log.write(f"$ {' '.join(argv)}\n")
            log.flush()
            proc = subprocess.Popen(
                argv, stdout=log, stderr=subprocess.STDOUT, start_new_session=True
            )
            return self._watch(proc, step)

    def _once(self, step: Step) -> bool:
        for i, argv in enumerate(step.commands):
            if i == 0 and step.resume is not None:
                argv = resumed(argv, step.resume, self.epoch_of)
                if argv is None:
                    continue
            if self._command(step, argv) != 0:
                return False
        missing = [str(p) for p in step.outputs if not p.exists()]
        if missing:
            with step.log.open("a") as log:
                log.write(f"exited cleanly without {', '.join(missing)}\n")
        return not missing

    def _attempt(self, step: Step) -> bool:
        step.log.parent.mkdir(parents=True, exist_ok=True)
        return any(self._once(step) for _ in range(self.tries))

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
