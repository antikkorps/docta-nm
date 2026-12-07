"""--device for the Read core: a GPU only trains it faster; its checkpoint
and its serving stay what they are on the CPU."""

import pytest
import torch
from docta_train.fit_read import fit_read
from docta_train.reader import ReadPredictor
from test_device import GPU, LACKING, needs_gpu, tensors
from test_fit import TINY
from test_fit_read import BRASK, NOISE, examples


def train(out, epochs=2, **kw):
    return fit_read(examples("train", 64), examples("val", 16), out, TINY,
                    epochs=epochs, batch=16, lr=3e-3, seed=0, **kw)  # fmt: skip


def test_without_the_option_read_trains_on_the_cpu(tmp_path):
    assert train(tmp_path / "a")["best"] == train(tmp_path / "b", device="cpu")["best"]


def test_a_device_this_machine_lacks_is_refused_before_anything_is_written(tmp_path):
    with pytest.raises(ValueError, match=LACKING):
        train(tmp_path / "out", device=LACKING)
    assert not (tmp_path / "out").exists()


def test_the_cli_refuses_a_lacking_device_before_loading(tmp_path, monkeypatch, capsys):
    from docta_train import fit_read as module

    monkeypatch.setattr(module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(module, "read_reads", lambda path: pytest.fail("data loaded first"))
    assert module.main(["--data", str(tmp_path), "--device", LACKING]) == 1
    err = capsys.readouterr().err
    assert f"--device {LACKING}: not available" in err and "read-data" not in err


def test_the_cli_passes_the_device(tmp_path, monkeypatch):
    from docta_train import checkpoint
    from docta_train import fit_read as module
    from docta_train.read_data import write_reads

    write_reads(examples("train", 4), tmp_path / "train.jsonl")
    write_reads(examples("val", 2), tmp_path / "val.jsonl")
    seen = []
    monkeypatch.setattr(module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(checkpoint, "device_of", lambda name: torch.device("cpu"))
    monkeypatch.setattr(module, "fit_read", lambda *a, **kw: seen.append(kw["device"]) or {})
    assert module.main(["--data", str(tmp_path)]) == 0
    assert module.main(["--data", str(tmp_path), "--device", "mps"]) == 0
    assert seen == ["cpu", "mps"]


@needs_gpu
def test_a_gpu_run_saves_a_cpu_checkpoint_the_reader_serves(tmp_path):
    report = train(tmp_path, epochs=12, device=GPU)
    held = list(tensors(torch.load(tmp_path / "model.pt", weights_only=True)))
    assert held and all(t.device.type == "cpu" for t in held)
    assert report["best"]["val_exact"] == 1.0  # it learnt to point, on the GPU
    reader = ReadPredictor(tmp_path / "model.pt")
    assert reader.read("When was Brask founded?", [NOISE, BRASK]) == ("1610", "s1")
