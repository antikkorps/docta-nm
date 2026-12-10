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
    run(tmp_path, 3, decay=True, clip=1.0)  # 32 examples by 8: 4 steps an epoch
    saved = torch.load(tmp_path / "last.pt", weights_only=True)["warmup"]
    assert saved["decay_until"] == 12 and saved["clip"] == 1.0


def test_a_resume_keeps_its_own_recipe_whatever_it_is_asked(tmp_path):
    run(tmp_path, 3, decay=True, clip=1.0)
    run(tmp_path, 1, resume=True, decay=False, clip=0.5)
    saved = torch.load(tmp_path / "last.pt", weights_only=True)["warmup"]
    assert saved["decay_until"] == 12 and saved["clip"] == 1.0


def test_the_cli_passes_clip_and_decay(tmp_path, monkeypatch):
    from test_fit import run_cli

    seen = run_cli(tmp_path, monkeypatch, "--clip", "1.0", "--decay")
    assert seen["clip"] == 1.0 and seen["decay"] is True
    seen = run_cli(tmp_path, monkeypatch)
    assert seen["clip"] == 0.0 and seen["decay"] is False


def test_off_the_warmup_is_bit_for_bit_the_one_run_a_trained_with():
    w = Warmup(lr=1e-3, steps=4000)
    assert [w.next() for _ in range(4100)] == [1e-3 * min(1.0, d / 4000) for d in range(1, 4101)]


def test_decay_shorter_than_the_warmup_is_refused_not_ignored(tmp_path):
    import pytest

    with pytest.raises(ValueError, match="--decay"):
        run(tmp_path, 1, decay=True)  # 4 steps against a warmup of 10


def test_a_run_saved_before_the_recipe_resumes_with_it_off(tmp_path):
    run(tmp_path, 3)
    saved = torch.load(tmp_path / "last.pt", weights_only=True)
    for key in ("decay_until", "clip"):
        del saved["warmup"][key]
    torch.save(saved, tmp_path / "last.pt")
    run(tmp_path, 1, resume=True, decay=True, clip=0.5)
    after = torch.load(tmp_path / "last.pt", weights_only=True)["warmup"]
    assert after["decay_until"] == 0 and after["clip"] == 0.0


def test_the_log_says_how_large_the_gradient_was_and_how_often_the_clip_bit(tmp_path):
    # Without it, a run with --clip cannot tell whether clipping ever acted.
    import json

    run(tmp_path, 3, clip=1e-6)
    line = json.loads((tmp_path / "log.jsonl").read_text().splitlines()[-1])
    assert line["grad_norm_mean"] > 1e-6 and line["grad_norm_max"] >= line["grad_norm_mean"]
    assert line["clipped_share"] == 1.0
    run(tmp_path / "off", 1)
    line = json.loads((tmp_path / "off" / "log.jsonl").read_text())
    assert line["grad_norm_mean"] > 0 and line["clipped_share"] == 0.0


def test_keep_epochs_saves_a_servable_core_at_every_epoch(tmp_path):
    # To follow a held-out score epoch by epoch (delex-val's AUC) after the run.
    from docta_train.predictor import Predictor

    run(tmp_path, 2, keep_epochs=True)
    assert Predictor(tmp_path / "epoch-1.pt") and Predictor(tmp_path / "epoch-2.pt")
    run(tmp_path / "off", 1)
    assert not list((tmp_path / "off").glob("epoch-*.pt"))


def test_the_cli_keeps_epochs_when_asked(tmp_path, monkeypatch):
    from test_fit import run_cli

    assert run_cli(tmp_path, monkeypatch, "--keep-epochs")["keep_epochs"] is True
    assert run_cli(tmp_path, monkeypatch)["keep_epochs"] is False
