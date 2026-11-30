"""Gradient clipping and a decaying rate: whether a steadier recipe stops
whole question shapes flipping between epochs."""

import math

import torch
from docta_train.model import CoreEvaluate
from docta_train.training import Warmup, run_epoch
from test_fit import TINY
from test_model import VOCAB, toy_batches
from test_schedule import run


def test_after_warmup_the_rate_falls_along_a_cosine_to_a_tenth_then_holds():
    w = Warmup(lr=1.0, steps=2, decay_until=6)
    rates = [w.next() for _ in range(8)]
    assert rates[:2] == [0.5, 1.0]
    assert math.isclose(rates[3], 0.1 + 0.9 * 0.5 * (1 + math.cos(math.pi * 2 / 4)))
    assert math.isclose(rates[5], 0.1) and rates[6:] == [rates[5]] * 2


def test_without_decay_the_rate_holds_as_before():
    w = Warmup(lr=1.0, steps=2)
    assert [w.next() for _ in range(5)] == [0.5, 1.0, 1.0, 1.0, 1.0]


def test_clipping_bounds_each_step_norm_only_when_asked(monkeypatch):
    seen = []
    real = torch.nn.utils.clip_grad_norm_
    monkeypatch.setattr(torch.nn.utils, "clip_grad_norm_",
                        lambda params, norm: seen.append(norm) or real(params, norm))  # fmt: skip
    model = CoreEvaluate(TINY, VOCAB)
    optimiser = torch.optim.AdamW(model.parameters())
    run_epoch(model, optimiser, toy_batches(), Warmup(lr=1e-3, steps=0, clip=0.5))
    assert seen and set(seen) == {0.5}
    seen.clear()
    run_epoch(model, optimiser, toy_batches(), Warmup(lr=1e-3, steps=0))
    assert seen == []


def test_a_fresh_run_decays_over_all_its_epochs_and_saves_its_recipe(tmp_path):
    run(tmp_path, 2, decay=True, clip=1.0)  # 32 examples by 8: 4 steps an epoch
    saved = torch.load(tmp_path / "last.pt", weights_only=True)["warmup"]
    assert saved["decay_until"] == 8 and saved["clip"] == 1.0


def test_a_resume_keeps_its_own_recipe(tmp_path):
    run(tmp_path, 1, decay=True, clip=1.0)
    run(tmp_path, 1, resume=True)
    saved = torch.load(tmp_path / "last.pt", weights_only=True)["warmup"]
    assert saved["decay_until"] == 4 and saved["clip"] == 1.0


def test_the_cli_passes_clip_and_decay(tmp_path, monkeypatch):
    from test_fit import run_cli

    seen = run_cli(tmp_path, monkeypatch, "--clip", "1.0", "--decay")
    assert seen["clip"] == 1.0 and seen["decay"] is True
    seen = run_cli(tmp_path, monkeypatch)
    assert seen["clip"] == 0.0 and seen["decay"] is False
