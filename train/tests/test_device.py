"""--device: training may run on a GPU to go faster; the core, its
checkpoints and its serving stay what they are on the CPU."""

import pytest
import torch
from docta_train import checkpoint
from docta_train.model import CoreEvaluate, pad_batch
from docta_train.training import placed
from docta_train.words import FIXED, Vocab
from test_fit import TINY
from test_model import VOCAB, toy_batches
from test_schedule import run

GPU = "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else None
needs_gpu = pytest.mark.skipif(GPU is None, reason="no GPU on this machine (CI runs on CPU)")
LACKING = next((d for d in ("cuda", "mps") if d != GPU), None)
TOKENS = Vocab(FIXED, TINY.name_runs)  # the twelve fixed tokens: toy_batches' ids


def saved(out, name="last.pt"):
    return torch.load(out / name, weights_only=True)  # as the reading tools do: no map_location


def tensors(value):
    if torch.is_tensor(value):
        yield value
    elif isinstance(value, dict | list):
        for inner in value.values() if isinstance(value, dict) else value:
            yield from tensors(inner)


def test_on_the_cpu_nothing_is_copied_or_moved():
    # The default path must stay the one every earlier run took: same objects.
    model = CoreEvaluate(TINY, VOCAB)
    sequences, _ = toy_batches()[0]
    assert all(
        (a == b).all() for a, b in zip(placed(model, sequences), pad_batch(sequences), strict=True)
    )
    state = model.state_dict()
    kept = checkpoint.cpu_state(model)
    assert all(v.data_ptr() == state[k].data_ptr() for k, v in kept.items())  # no copy
    assert checkpoint.fresh(TINY, TOKENS, 1e-3, seed=1).model.config == TINY


def test_without_the_option_a_run_trains_on_the_cpu(tmp_path):
    assert run(tmp_path / "a", 2)["best"] == run(tmp_path / "b", 2, device="cpu")["best"]


def test_a_device_this_machine_lacks_is_refused_before_anything_is_written(tmp_path):
    with pytest.raises(ValueError, match=LACKING):
        run(tmp_path / "out", 1, device=LACKING)
    assert not (tmp_path / "out").exists()


def test_the_cli_refuses_a_lacking_device_before_loading(tmp_path, monkeypatch, capsys):
    from docta_train import fit as fit_module

    monkeypatch.setattr(fit_module, "protect_machine", lambda **kw: None)
    monkeypatch.setattr(fit_module, "load", lambda args: pytest.fail("data loaded first"))
    assert fit_module.main(["--data", str(tmp_path), "--device", LACKING]) == 1
    assert f"--device {LACKING}: not available" in capsys.readouterr().err


def test_the_cli_passes_the_device(tmp_path, monkeypatch):
    from test_fit import run_cli

    monkeypatch.setattr(checkpoint, "device_of", lambda name: torch.device("cpu"))
    assert run_cli(tmp_path, monkeypatch)["device"] == "cpu"
    assert run_cli(tmp_path, monkeypatch, "--device", "mps")["device"] == "mps"


@needs_gpu
def test_a_fresh_run_and_its_batches_are_on_the_gpu():
    model = checkpoint.fresh(TINY, TOKENS, 1e-3, seed=1, device=GPU).model
    sequences, _ = toy_batches()[0]
    assert next(model.parameters()).device.type == GPU
    assert {t.device.type for t in placed(model, sequences)} == {GPU}


@needs_gpu
def test_a_seed_starts_from_the_same_weights_on_the_gpu_and_judges_the_same():
    there = checkpoint.fresh(TINY, TOKENS, 1e-3, seed=1, device=GPU).model.eval()
    here = checkpoint.fresh(TINY, TOKENS, 1e-3, seed=1).model.eval()
    sequences, _ = toy_batches()[0]
    with torch.no_grad():
        on_gpu, on_cpu = there(*placed(there, sequences)).cpu(), here(*placed(here, sequences))
    assert torch.allclose(on_gpu, on_cpu, atol=1e-4)


@needs_gpu
def test_a_gpu_run_saves_checkpoints_any_cpu_tool_reads(tmp_path):
    run(tmp_path, 2, device=GPU, keep_epochs=True)
    for name in ("last.pt", "model.pt", "epoch-1.pt"):
        held = list(tensors(saved(tmp_path, name)))
        assert held and all(t.device.type == "cpu" for t in held)  # optimiser moments too


@needs_gpu
def test_a_gpu_run_resumes_on_the_gpu_and_the_same_way_twice(tmp_path):
    import shutil

    run(tmp_path / "a", 1, device=GPU)
    shutil.copytree(tmp_path / "a", tmp_path / "b")
    resumed = checkpoint.resume(
        tmp_path / "a" / "last.pt", TINY, _vocab_of(tmp_path / "a"), None, _data_of(tmp_path / "a"),
        GPU,
    )  # fmt: skip
    assert next(resumed.model.parameters()).device.type == GPU
    moments = [t for t in tensors(resumed.optimiser.state_dict()["state"]) if t.ndim]
    assert moments and {t.device.type for t in moments} == {GPU}  # the step count stays put
    first = run(tmp_path / "a", 1, resume=True, device=GPU)["best"]
    again = run(tmp_path / "b", 1, resume=True, device=GPU)["best"]
    # Not bit for bit since GPU batches are padded to a step (#123): MPS may
    # sum a wider, padded row in another order; seen at 2 parts in 1e8.
    assert first["train_loss"] == pytest.approx(again["train_loss"], rel=1e-6)


def _vocab_of(out):
    return Vocab(saved(out)["vocab"], TINY.name_runs)


def _data_of(out):
    return saved(out)["data"]
