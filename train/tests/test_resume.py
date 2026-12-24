"""Resuming a run: more epochs on our own weights, as if never interrupted."""

import json

import pytest
from docta_train.fit import fit
from test_fit import TINY, examples


def run(out, epochs, resume=False, n_train=32, lr=3e-3, config=TINY):
    return fit(
        examples("train", n_train), examples("val", 8), out, config,
        epochs=epochs, batch=8, lr=lr, seed=1, resume=resume,
    )  # fmt: skip


def logged(out):
    lines = (out / "log.jsonl").read_text().splitlines()
    return [{k: v for k, v in json.loads(line).items() if k != "minutes"} for line in lines]


def test_two_epochs_then_one_more_equals_three_at_once(tmp_path):
    at_once = run(tmp_path / "a", 3)
    run(tmp_path / "b", 2)
    resumed = run(tmp_path / "b", 1, resume=True)
    assert resumed["best"] == at_once["best"]
    assert logged(tmp_path / "b") == logged(tmp_path / "a")
    assert [line["epoch"] for line in logged(tmp_path / "b")] == [1, 2, 3]


def test_resume_keeps_the_learning_rate_unless_told_otherwise(tmp_path):
    at_once = run(tmp_path / "a", 3)
    run(tmp_path / "b", 2)
    assert run(tmp_path / "b", 1, resume=True, lr=None)["best"] == at_once["best"]
    run(tmp_path / "c", 2)
    run(tmp_path / "c", 1, resume=True, lr=1e-5)
    # The last epoch, not the best: a tiny run may peak before the rate changes.
    assert logged(tmp_path / "c")[-1] != logged(tmp_path / "a")[-1]


def test_resume_carries_torch_randomness_on(tmp_path):
    noisy = TINY.__class__(**{**TINY.__dict__, "dropout": 0.1})
    at_once = run(tmp_path / "a", 3, config=noisy)
    run(tmp_path / "b", 2, config=noisy)
    assert run(tmp_path / "b", 1, resume=True, config=noisy)["best"] == at_once["best"]


def test_resume_refuses_another_core(tmp_path):
    run(tmp_path, 1)
    wider = TINY.__class__(**{**TINY.__dict__, "ff": 32})
    with pytest.raises(ValueError, match="without --resume"):
        run(tmp_path, 1, resume=True, config=wider)


def test_resume_refuses_a_broken_checkpoint_clearly(tmp_path):
    (tmp_path / "last.pt").write_bytes(b"cut short")
    with pytest.raises(ValueError, match="without --resume"):
        run(tmp_path, 1, resume=True)


def test_resume_refuses_other_data(tmp_path):
    run(tmp_path, 1)
    with pytest.raises(ValueError, match="without --resume"):
        run(tmp_path, 1, resume=True, n_train=24)


def test_resume_needs_a_run_to_continue(tmp_path):
    with pytest.raises(ValueError, match="nothing to resume"):
        run(tmp_path, 1, resume=True)


def test_cli_passes_resume_on(tmp_path, monkeypatch):
    from docta_train import fit as fit_module
    from docta_train.evaluate_data import write_examples

    write_examples(examples("train", 4), tmp_path / "train.jsonl")
    write_examples(examples("val", 2), tmp_path / "val.jsonl")
    seen = {}
    monkeypatch.setattr(fit_module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(fit_module, "fit", lambda *a, **kw: seen.update(kw) or {})
    out = ["--out", str(tmp_path / "out")]  # never the real models/ directory
    fit_module.main(["--data", str(tmp_path), *out, "--no-balance", "--resume"])
    assert seen["resume"] is True


def test_cli_resume_without_a_run_says_so(tmp_path, capsys):
    from docta_train import fit as fit_module
    from docta_train.evaluate_data import write_examples

    write_examples(examples("train", 4), tmp_path / "train.jsonl")
    write_examples(examples("val", 2), tmp_path / "val.jsonl")
    args = ["--data", str(tmp_path), "--out", str(tmp_path / "out"), "--no-balance", "--resume"]
    assert fit_module.main(args) == 1
    assert "nothing to resume" in capsys.readouterr().err


def test_cli_reports_a_refused_resume(tmp_path, monkeypatch, capsys):
    from docta_train import fit as fit_module
    from docta_train.evaluate_data import write_examples

    write_examples(examples("train", 4), tmp_path / "train.jsonl")
    write_examples(examples("val", 2), tmp_path / "val.jsonl")
    monkeypatch.setattr(fit_module, "protect_machine", lambda **kw: None)
    args = ["--data", str(tmp_path), "--out", str(tmp_path / "core"), "--no-balance", "--resume"]
    assert fit_module.main(args) == 1
    assert "nothing to resume" in capsys.readouterr().err


def test_resume_refuses_another_vocabulary(tmp_path):
    from docta_train.words import Vocab

    run(tmp_path, 1)
    other = Vocab(Vocab.build(examples("train", 32)).words + ("amber",))
    with pytest.raises(ValueError, match="without --resume"):
        fit(examples("train", 32), examples("val", 8), tmp_path, TINY, epochs=1, batch=8,
            lr=3e-3, seed=1, resume=True, vocab=other)  # fmt: skip


def test_resume_refuses_a_run_saved_before_word_tokens(tmp_path):
    import torch

    run(tmp_path, 1)
    saved = torch.load(tmp_path / "last.pt", weights_only=True)
    del saved["vocab"]
    torch.save(saved, tmp_path / "last.pt")
    with pytest.raises(ValueError, match="without --resume"):
        run(tmp_path, 1, resume=True)


def test_resume_keeps_the_length_the_run_was_built_for(tmp_path):
    # Positions are weights: a resumed core cannot grow a longer reach.
    import argparse

    from docta_train.fit_args import config_of

    run(tmp_path, 1)
    args = argparse.Namespace(
        dropout=None, overlap=False, name_runs=False, resume=True, out=tmp_path
    )
    assert config_of(args).max_len == TINY.max_len


def test_resume_refuses_a_core_with_a_setting_this_code_no_longer_has(tmp_path):
    import argparse

    import torch
    from docta_train.checkpoint import ResumeError
    from docta_train.fit_args import config_of

    torch.save({"config": {**TINY.__dict__, "gone": 1}}, tmp_path / "last.pt")
    args = argparse.Namespace(
        dropout=None, overlap=False, name_runs=False, resume=True, out=tmp_path
    )
    with pytest.raises(ResumeError, match="without --resume"):
        config_of(args)


def test_resume_refuses_data_of_the_same_size_and_words_but_another_content(tmp_path):
    """One label flipped: the counts and the vocabulary cannot see it."""
    import dataclasses

    train, val = examples("train", 32), examples("val", 8)
    go = lambda data, resume: fit(  # noqa: E731
        data, val, tmp_path, TINY, epochs=1, batch=8, lr=3e-3, seed=1, resume=resume
    )
    go(train, False)
    flipped = [dataclasses.replace(train[0], label=not train[0].label), *train[1:]]
    with pytest.raises(ValueError, match="other data"):
        go(flipped, True)
    reordered = [train[1], train[0], *train[2:]]
    with pytest.raises(ValueError, match="other data"):
        go(reordered, True)
    assert go(train, True)["best"] is not None


def test_a_run_saved_before_the_content_was_recorded_still_resumes(tmp_path):
    import torch

    run(tmp_path, 1)
    saved = torch.load(tmp_path / "last.pt", weights_only=True)
    assert len(saved["data"].pop("content")) == 64
    torch.save(saved, tmp_path / "last.pt")
    assert run(tmp_path, 1, resume=True)["best"] is not None
    with pytest.raises(ValueError, match="other data"):
        run(tmp_path, 1, resume=True, n_train=16)
