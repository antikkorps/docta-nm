"""--decay for the Read core: the cosine fall Evaluate's runs end on (the rate
down to a tenth by the last step), offered to Read to steady its late
epochs. Off by default: every earlier Read run is unchanged."""

import pytest
from docta_train.fit_read import fit_read, prepared
from docta_train.read_data import write_reads
from test_fit import TINY
from test_fit_read import examples

TRAIN, VAL = examples("train", 64), examples("val", 16)


def test_the_cli_passes_the_flag_and_leaves_it_off_by_default(tmp_path, monkeypatch):
    from docta_train import fit_read as module

    write_reads(examples("train", 4), tmp_path / "train.jsonl")
    write_reads(examples("val", 2), tmp_path / "val.jsonl")
    seen = []
    monkeypatch.setattr(module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(module, "fit_read", lambda *a, **kw: seen.append(kw["decay"]) or {})
    assert module.main(["--data", str(tmp_path)]) == 0
    assert module.main(["--data", str(tmp_path), "--decay"]) == 0
    assert seen == [False, True]


def test_without_the_flag_the_rate_never_falls(tmp_path, monkeypatch):
    # Through fit_read, the way every run goes: the flag off asks for no fall.
    from docta_train import fit_read as module

    seen = []
    real = module.prepared
    monkeypatch.setattr(
        module, "prepared", lambda *a, **kw: seen.append(kw["until"]) or real(*a, **kw)
    )
    fit_read(TRAIN, VAL, tmp_path, TINY, epochs=1, batch=16, lr=3e-3, seed=0)
    assert seen == [None]
    run, *_ = prepared(TRAIN, VAL, TINY, 3e-3, seed=0, warmup=2)
    assert run["warmup"].decay_until == 0


def test_with_the_flag_the_rate_reaches_a_tenth_on_the_last_step():
    # 64 examples in batches of 16: 4 steps an epoch, 12 over three epochs.
    run, *_ = prepared(TRAIN, VAL, TINY, 3e-3, seed=0, warmup=2, until=(3, 16))
    schedule = run["warmup"]
    assert schedule.decay_until == 12
    rates = [schedule.next() for _ in range(12)]
    assert rates[1] == pytest.approx(3e-3)  # the climb ends as before
    assert rates[-1] == pytest.approx(3e-4)
    assert rates[1:] == sorted(rates[1:], reverse=True)


def test_a_run_no_longer_than_its_warmup_is_refused_before_anything_is_written(tmp_path):
    with pytest.raises(ValueError, match="--decay needs more steps than the warmup"):
        fit_read(TRAIN, VAL, tmp_path / "out", TINY, epochs=1, batch=16, lr=3e-3,
                 seed=0, warmup=4, decay=True)  # fmt: skip
    assert not (tmp_path / "out").exists()
