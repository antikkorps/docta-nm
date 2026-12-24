"""What a training run needs to stop and go on: weights, optimiser, shuffling.

OUT/model.pt holds the best epoch, for serving. OUT/last.pt holds the last one
with everything a resumed run needs to continue exactly as if it never
stopped, so a promising run can get more epochs instead of starting over.
"""

import os
import pickle
import random
from dataclasses import asdict, dataclass
from pathlib import Path

import torch

from docta_train.model import Config, CoreEvaluate
from docta_train.training import Warmup
from docta_train.words import Vocab

RERUN = "rerun without --resume"
DEVICES = ("cpu", "mps", "cuda")


def device_of(name: str) -> torch.device:
    """The device to train on, refused when this machine lacks it: a run
    silently falling back to the CPU would take hours longer than planned."""
    there = {"cpu": True, "mps": torch.backends.mps.is_available(),
             "cuda": torch.cuda.is_available()}  # fmt: skip
    if not there.get(name):
        raise ValueError(f"--device {name}: not available on this machine")
    return torch.device(name)


def on_cpu(value):
    """`value` with every tensor in it on the CPU (the same objects when
    they already are): what a checkpoint holds, whatever trained it."""
    if torch.is_tensor(value):
        return value.cpu()
    if isinstance(value, dict):
        return {key: on_cpu(v) for key, v in value.items()}
    if isinstance(value, list):
        return [on_cpu(v) for v in value]
    return value


def cpu_state(model: torch.nn.Module) -> dict[str, torch.Tensor]:
    """Weights as every tool reads them: a checkpoint never depends on the
    device that trained it, and the core is served on the CPU."""
    return on_cpu(dict(model.state_dict()))


class ResumeError(ValueError):
    """A resume that cannot continue the saved run."""


@dataclass
class Run:
    model: CoreEvaluate
    optimiser: torch.optim.Optimizer
    rng: random.Random  # shuffles training batches
    vocab: Vocab
    warmup: Warmup  # holds the learning rate and how far its climb got
    epoch: int = 0  # last finished epoch
    best: dict | None = None


# AdamW's own default: every run before --weight-decay trained with it. A
# resume needs none: the optimiser's saved state carries the run's own.
DEFAULT_WEIGHT_DECAY = 0.01


def fresh(config: Config, vocab: Vocab, lr: float, seed: int, warmup: int = 0,
          decay_until: int = 0, clip: float = 0.0,
          weight_decay: float = DEFAULT_WEIGHT_DECAY, device: str = "cpu") -> Run:  # fmt: skip
    torch.manual_seed(seed)
    # Drawn on the CPU then moved: a seed starts from the same weights anywhere.
    model = CoreEvaluate(config, len(vocab.words)).to(device_of(device))
    optimiser = torch.optim.AdamW(model.parameters(), lr=lr, weight_decay=weight_decay)
    return Run(
        model, optimiser, random.Random(seed), vocab, Warmup(lr, warmup, 0, decay_until, clip)
    )


def save_best(run: Run, metrics: dict, path: Path) -> None:
    """The vocabulary goes with the weights: they mean nothing without it."""
    torch.save(
        {
            "config": asdict(run.model.config),
            "vocab": list(run.vocab.words),
            "state": cpu_state(run.model),
            "metrics": metrics,
        },
        path,
    )


def save_last(run: Run, path: Path, data: dict) -> None:
    """`data` names what was trained on, so a resume on other data is refused.
    Written aside then renamed: a run killed mid-write keeps its previous last.pt."""
    state = {
        "config": asdict(run.model.config),
        "vocab": list(run.vocab.words),
        "state": cpu_state(run.model),
        "optimiser": on_cpu(run.optimiser.state_dict()),
        "warmup": asdict(run.warmup),
        "rng": run.rng.getstate(),
        "torch_rng": torch.get_rng_state(),  # dropout draws from it
        "epoch": run.epoch,
        "best": run.best,
        "data": data,
    }
    partial = path.with_suffix(".partial")
    torch.save(state, partial)
    os.replace(partial, path)


def load_last(path: Path) -> dict:
    if not path.exists():
        raise ResumeError(f"nothing to resume: no {path}")
    try:
        return torch.load(path, weights_only=True, map_location="cpu")
    except (pickle.UnpicklingError, RuntimeError, EOFError) as e:
        raise ResumeError(f"{path} cannot be read ({e.__class__.__name__}): {RERUN}") from e


def resume(path: Path, config: Config, vocab: Vocab, lr: float | None, data: dict,
           device: str = "cpu") -> Run:  # fmt: skip
    """The run saved at `path`; `lr` replaces its learning rate when given.
    Exact on the CPU; on a GPU dropout draws from the device's own generator,
    so a resumed run is a continuation, not a bit-for-bit one."""
    saved = load_last(path)
    try:
        # A setting added since the run was saved takes its default, so the
        # comparison sees the run's core, not its age.
        theirs = asdict(Config(**(saved.get("config") or {})))
    except TypeError as e:
        raise ResumeError(f"{path}: {e}: {RERUN}") from e
    # A run saved before the content was recorded is compared on the rest.
    said = saved.get("data") or {}
    data = {key: value for key, value in data.items() if key in said or key != "content"}
    if [theirs, saved.get("vocab"), said] != [asdict(config), list(vocab.words), data]:
        raise ResumeError(f"{path} was trained with another core or other data: {RERUN}")
    if "warmup" not in saved:
        raise ResumeError(f"{path} was saved by an earlier version: {RERUN}")
    model = CoreEvaluate(config, len(vocab.words))
    model.load_state_dict(saved["state"])
    model.to(device_of(device))  # before the optimiser: its state follows the weights
    optimiser = torch.optim.AdamW(model.parameters())
    optimiser.load_state_dict(saved["optimiser"])
    warmup = Warmup(**saved["warmup"])
    warmup.lr = warmup.lr if lr is None else lr
    rng = random.Random()
    rng.setstate(saved["rng"])
    # A GPU's generator is not saved: seeded here from the run, two resumes of
    # one checkpoint draw the same dropout. The CPU's is restored just after.
    torch.manual_seed(saved["data"]["seed"] * 1000 + saved["epoch"])
    torch.set_rng_state(saved["torch_rng"])
    return Run(model, optimiser, rng, vocab, warmup, saved["epoch"], saved["best"])
