"""--overlap for the Read core: the flag that cured Evaluate's wording-template
pairing (PR #86), offered to Read; off by default, kept by its checkpoint."""

from dataclasses import replace

import torch
from docta_train.read_data import write_reads
from docta_train.reader import ReadPredictor
from test_fit import TINY
from test_fit_read import BRASK, NOISE, examples


def test_the_cli_passes_the_flag_and_leaves_it_off_by_default(tmp_path, monkeypatch):
    from docta_train import fit_read as module

    write_reads(examples("train", 4), tmp_path / "train.jsonl")
    write_reads(examples("val", 2), tmp_path / "val.jsonl")
    seen = []
    monkeypatch.setattr(module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(module, "fit_read", lambda *a, **kw: seen.append(a[3].overlap) or {})
    assert module.main(["--data", str(tmp_path)]) == 0
    assert module.main(["--data", str(tmp_path), "--overlap"]) == 0
    assert seen == [False, True]


def test_a_core_trained_with_the_flag_keeps_it_and_the_reader_serves_it(tmp_path):
    from docta_train import fit_read as module

    report = module.fit_read(
        examples("train", 64), examples("val", 16), tmp_path, replace(TINY, overlap=True),
        epochs=12, batch=16, lr=3e-3, seed=0,
    )  # fmt: skip
    assert report["best"]["val_exact"] == 1.0
    assert torch.load(tmp_path / "model.pt", weights_only=True)["config"]["overlap"] is True
    reader = ReadPredictor(tmp_path / "model.pt")
    assert reader.model.config.overlap
    assert reader.read("When was Brask founded?", [NOISE, BRASK]) == ("1610", "s1")
