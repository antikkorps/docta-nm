"""Training steps and validation for the Evaluate core. Deterministic on the
CPU; a model placed on a GPU trains there, each batch following it."""

import math
from collections.abc import Iterable, Sequence
from dataclasses import dataclass

import torch
from torch import nn

from docta_train.model import CoreEvaluate, pad_batch

Batch = tuple[Sequence[list[int]], torch.Tensor]  # (token ids, 0/1 labels)
LOSS = nn.BCEWithLogitsLoss()


FLOOR = 0.1  # a decayed rate ends at this share of its peak, then holds


@dataclass
class Warmup:
    """The recipe of each step: a straight climb over the first `steps` ones,
    then `lr`. Without it a high rate locks a fresh transformer on one
    constant answer (seen at 1e-3: two epochs at 50%). With `decay_until`, the
    rate then falls along a cosine to a tenth by that step and holds there;
    with `clip`, each step's gradient norm is bounded. Both target whole
    question shapes flipping between epochs (run A); off, nothing changes.
    Saved with the run, so a resume keeps its own recipe."""

    lr: float
    steps: int
    done: int = 0  # steps taken so far, across epochs and resumes
    decay_until: int = 0
    clip: float = 0.0

    def next(self) -> float:
        self.done += 1
        # Off, this is bit for bit the climb run A trained with.
        climbed = self.lr * min(1.0, self.done / self.steps) if self.steps else self.lr
        if self.decay_until <= self.steps or self.done <= self.steps:
            return climbed
        progress = min(1.0, (self.done - self.steps) / (self.decay_until - self.steps))
        return self.lr * (FLOOR + (1 - FLOOR) * 0.5 * (1 + math.cos(math.pi * progress)))


def decay_end(answered: int, epochs: int, batch: int, warmup: int) -> int:
    """The run's last step, where the rate reaches a tenth (Evaluate's --decay).
    A run no longer than its warmup would never decay: refused, not trained
    flat unawares."""
    total = epochs * math.ceil(answered / batch)  # an epoch steps over answered items only
    if total <= warmup:
        raise ValueError(f"--decay needs more steps than the warmup ({total} <= {warmup})")
    return total


def over_budget(elapsed: float, last_epoch: float, max_minutes: float | None) -> bool:
    """Whether another epoch as long as the last one would end past the budget
    (seconds). An epoch is never cut half-way: --resume goes on from a whole
    one, exactly as if the run had never stopped."""
    return max_minutes is not None and elapsed + last_epoch > max_minutes * 60


class EmptySplit(ValueError):
    """A split with nothing to learn or measure from: no data, not a setting."""


def require(examples: Sequence, split: str) -> None:
    """An empty split would end its first epoch on a division by zero, after
    the minutes spent loading: refuse it at once, saying how to get data."""
    if not examples:
        raise EmptySplit(
            f"no {split} example: generate more worlds (`just gen 42 1000`) and rebuild "
            "the data; caps (--max-train, --max-val) and balancing can also empty a split"
        )


# MPS keeps one compiled graph per batch width: ~150 widths grew its memory
# past the machine's (7.8 GB after 1,000 steps and rising; 3.2 GB flat with
# widths rounded to 64, issue #123). Padding is masked: no prediction moves.
WIDTH_STEP = 64


def padded_for(model: CoreEvaluate, sequences: Sequence[list[int]]) -> tuple[torch.Tensor, ...]:
    """The padded batch, still on the CPU: rounded to WIDTH_STEP when the
    model sits on a GPU, exactly as before on the CPU."""
    if next(model.parameters()).device.type == "cpu":
        return pad_batch(sequences)
    return pad_batch(sequences, WIDTH_STEP, model.config.max_len)


def placed(model: CoreEvaluate, sequences: Sequence[list[int]]) -> tuple[torch.Tensor, ...]:
    """The padded batch, on the device the model is on: batches are built on
    the CPU whatever trains, so a run differs only by where it computes."""
    device = next(model.parameters()).device
    return tuple(t.to(device) for t in padded_for(model, sequences))


def run_epoch(
    model: CoreEvaluate,
    optimiser: torch.optim.Optimizer,
    batches: Iterable[Batch],
    warmup: Warmup | None = None,
    norms: list[float] | None = None,
) -> float:
    """One optimiser step per batch; returns the mean loss. The optimiser is
    passed in so AdamW's moments carry over from one epoch to the next."""
    model.train()
    losses = []
    for sequences, labels in batches:
        if warmup is not None:
            for group in optimiser.param_groups:
                group["lr"] = warmup.next()
        inputs = placed(model, sequences)
        loss = LOSS(model(*inputs), labels.float().to(inputs[0].device))
        optimiser.zero_grad()
        loss.backward()
        if warmup is not None and warmup.clip:
            norm = torch.nn.utils.clip_grad_norm_(model.parameters(), warmup.clip)
        elif norms is not None:
            norm = grad_norm(model)
        if norms is not None:
            norms.append(float(norm))
        optimiser.step()
        losses.append(loss.item())
    return sum(losses) / len(losses)


def grad_norm(model: nn.Module) -> torch.Tensor:
    """The norm clipping would see, read without touching the gradients, so a
    run without --clip trains exactly as before."""
    grads = [p.grad.detach().norm(2) for p in model.parameters() if p.grad is not None]
    return torch.stack(grads).norm(2)


def norm_stats(norms: Sequence[float], clip: float) -> dict[str, float]:
    """Whether --clip ever acted: the share of steps it cut down."""
    return {
        "grad_norm_mean": sum(norms) / len(norms),
        "grad_norm_max": max(norms),
        "clipped_share": sum(n > clip for n in norms) / len(norms) if clip else 0.0,
    }


def train_steps(model: CoreEvaluate, batches: Iterable[Batch], lr: float) -> float:
    """A fresh AdamW run over `batches`, for tests and quick experiments."""
    return run_epoch(model, torch.optim.AdamW(model.parameters(), lr=lr), batches)


@torch.no_grad()
def judged(
    model: CoreEvaluate, batches: Iterable[Batch]
) -> tuple[float, torch.Tensor, torch.Tensor]:
    """Mean loss, then what the core said and what was true, in batch order."""
    model.eval()
    total, said, truth = 0.0, [], []
    for sequences, labels in batches:
        logits = model(*placed(model, sequences)).cpu()  # scores are counted on the CPU
        total += LOSS(logits, labels.float()).item() * len(labels)
        said.append(logits > 0)
        truth.append(labels > 0.5)
    said, truth = torch.cat(said), torch.cat(truth)
    return total / len(truth), said, truth


def validate(
    model: CoreEvaluate, batches: Iterable[Batch], shapes: Sequence[str] | None = None
) -> dict:
    """Loss, accuracy, and precision/recall of the "enough" class. With the
    question shape of each example, in batch order, accuracy per shape too: it
    shows which kind of reasoning fails, which one overall score hides."""
    loss, said, truth = judged(model, batches)
    tp, fp, fn = ((a & b).sum().item() for a, b in ((said, truth), (said, ~truth), (~said, truth)))
    metrics = {
        "val_loss": loss,
        "val_accuracy": (said == truth).sum().item() / len(truth),
        "val_precision": tp / (tp + fp) if tp + fp else None,
        "val_recall": tp / (tp + fn) if tp + fn else None,
    }
    if shapes is not None:
        metrics["val_by_shape"] = by_shape((said == truth).tolist(), shapes)
    return metrics


def by_shape(right: Sequence[bool], shapes: Sequence[str]) -> dict[str, float]:
    """Share of right answers per question shape, shapes in sorted order."""
    counts: dict[str, list[int]] = {}
    for ok, key in zip(right, shapes, strict=True):
        tally = counts.setdefault(key, [0, 0])
        tally[0] += ok
        tally[1] += 1
    return {key: r / n for key, (r, n) in sorted(counts.items())}
