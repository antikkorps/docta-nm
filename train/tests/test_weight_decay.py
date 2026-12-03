"""Weight decay: a stronger penalty as a regularisation arm, the default
left exactly as every earlier run trained."""

import torch
from test_schedule import run


def decay_of(out):
    return torch.load(out / "last.pt", weights_only=True)["optimiser"]["param_groups"][0][
        "weight_decay"
    ]


def test_without_the_option_the_optimiser_keeps_adamw_s_own_default(tmp_path):
    # Every reference so far trained with AdamW's 0.01: it must stay comparable.
    run(tmp_path, 1)
    assert decay_of(tmp_path) == 0.01


def test_a_fresh_run_trains_and_saves_the_decay_asked(tmp_path):
    run(tmp_path, 1, weight_decay=0.1)
    assert decay_of(tmp_path) == 0.1


def test_a_resume_keeps_its_own_decay(tmp_path):
    run(tmp_path, 1, weight_decay=0.1)
    run(tmp_path, 1, resume=True, weight_decay=0.5)
    assert decay_of(tmp_path) == 0.1


def test_the_cli_passes_the_weight_decay(tmp_path, monkeypatch):
    from test_fit import run_cli

    assert run_cli(tmp_path, monkeypatch, "--weight-decay", "0.1")["weight_decay"] == 0.1
    assert run_cli(tmp_path, monkeypatch)["weight_decay"] == 0.01
