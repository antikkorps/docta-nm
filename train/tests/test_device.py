"""--device: training may run on a GPU to go faster; the core, its
checkpoints and its serving stay what they are on the CPU."""

import pytest
import torch
from docta_train.model import CoreEvaluate
from docta_train.training import judged, placed
from test_fit import TINY
from test_model import VOCAB, toy_batches
from test_schedule import run

GPU = "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else None
needs_gpu = pytest.mark.skipif(GPU is None, reason="no GPU on this machine (CI runs on CPU)")


def saved(out, name="last.pt"):
    return torch.load(out / name, weights_only=True)


def test_without_the_option_a_run_trains_on_the_cpu_as_every_run_before(tmp_path):
    default, named = run(tmp_path / "a", 2), run(tmp_path / "b", 2, device="cpu")
    assert default["best"] == named["best"]
    assert all(v.device.type == "cpu" for v in saved(tmp_path / "a")["state"].values())


def test_a_batch_is_placed_where_the_model_is():
    model = CoreEvaluate(TINY, VOCAB)
    sequences, _ = toy_batches()[0]
    assert {t.device for t in placed(model, sequences)} == {next(model.parameters()).device}


def test_a_device_this_machine_lacks_is_refused_before_any_training(tmp_path):
    missing = "cuda" if not torch.cuda.is_available() else "mps"
    if missing == "mps" and torch.backends.mps.is_available():
        pytest.skip("this machine has every device")
    with pytest.raises(ValueError, match=missing):
        run(tmp_path, 1, device=missing)


def test_the_cli_passes_the_device(tmp_path, monkeypatch):
    from test_fit import run_cli

    assert run_cli(tmp_path, monkeypatch)["device"] == "cpu"
    assert run_cli(tmp_path, monkeypatch, "--device", "mps")["device"] == "mps"


@needs_gpu
def test_a_gpu_run_saves_checkpoints_any_cpu_tool_reads(tmp_path):
    run(tmp_path, 2, device=GPU, keep_epochs=True)
    for name in ("last.pt", "model.pt", "epoch-1.pt"):
        assert all(v.device.type == "cpu" for v in saved(tmp_path, name)["state"].values())


@needs_gpu
def test_a_core_trained_on_the_gpu_judges_the_same_on_the_cpu(tmp_path):
    from docta_train.checkpoint import fresh
    from docta_train.words import FIXED, Vocab

    vocab = Vocab(FIXED, TINY.name_runs)  # the twelve fixed tokens: toy_batches' ids
    there = fresh(TINY, vocab, 1e-3, seed=1, device=GPU).model
    here = CoreEvaluate(TINY, len(vocab.words))
    here.load_state_dict({k: v.cpu() for k, v in there.state_dict().items()})
    (loss_there, said_there, _), (loss_here, said_here, _) = (
        judged(m, toy_batches()) for m in (there, here)
    )
    assert said_there.device.type == "cpu"
    assert said_there.tolist() == said_here.tolist() and abs(loss_there - loss_here) < 1e-4


@needs_gpu
def test_a_gpu_run_resumes_on_the_gpu(tmp_path):
    run(tmp_path, 1, device=GPU)
    assert run(tmp_path, 1, resume=True, device=GPU)["best"]["epoch"] in (1, 2)
