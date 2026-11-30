"""A whole name as one rank: the setting travels with the core it trained."""

from dataclasses import replace

from docta_train.fit import fit
from docta_train.predictor import Predictor
from test_fit import TINY, examples, run_cli


def test_a_core_trained_on_name_runs_is_served_reading_them(tmp_path):
    fit(examples("train", 32), examples("val", 8), tmp_path, replace(TINY, name_runs=True),
        epochs=1, batch=8, lr=3e-3, seed=0)  # fmt: skip
    assert Predictor(tmp_path / "model.pt").vocab.name_runs


def test_a_core_trained_without_them_is_served_without(tmp_path):
    fit(examples("train", 32), examples("val", 8), tmp_path, TINY,
        epochs=1, batch=8, lr=3e-3, seed=0)  # fmt: skip
    assert not Predictor(tmp_path / "model.pt").vocab.name_runs


def test_the_cli_turns_name_runs_on(tmp_path, monkeypatch):
    out, config, *_ = run_cli(tmp_path, monkeypatch, "--name-runs")["args"]
    assert config.name_runs
    out, config, *_ = run_cli(tmp_path, monkeypatch)["args"]
    assert not config.name_runs


def test_a_resume_cannot_switch_name_runs_on_midway(tmp_path):
    import argparse

    import pytest
    import torch
    from docta_train.checkpoint import ResumeError
    from docta_train.fit_args import config_of

    torch.save({"config": TINY.__dict__}, tmp_path / "last.pt")
    args = argparse.Namespace(dropout=None, overlap=False, name_runs=True, resume=True,
                              out=tmp_path)  # fmt: skip
    with pytest.raises(ResumeError, match="without --name-runs"):
        config_of(args)


def test_fit_trains_on_the_tokens_it_will_be_served(tmp_path, monkeypatch):
    from docta_train import fit as fit_module

    seen, real = [], fit_module.encoded
    monkeypatch.setattr(
        fit_module, "encoded", lambda ex, v, n: seen.append(v.name_runs) or real(ex, v, n)
    )
    fit(examples("train", 16), examples("val", 4), tmp_path, replace(TINY, name_runs=True),
        epochs=1, batch=8, lr=3e-3, seed=0)  # fmt: skip
    assert seen == [True, True]
