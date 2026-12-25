"""A core's weights in the format the Rust engine reads."""

import json
import struct

import torch
from docta_train.export_core import export, main
from docta_train.model import Config, CoreEvaluate
from docta_train.reader import CoreRead
from docta_train.words import BODY, FIXED, PAD, SPECIAL, SRC, STOP

WORDS = [*FIXED, *(f"w{k}" for k in range(20 - len(FIXED)))]


def saved(tmp_path, config=None):
    config = config or Config(d_model=8, layers=1, heads=2, ff=16, max_len=12, local_heads=1)
    torch.manual_seed(3)
    model = CoreEvaluate(config, vocab_size=20)
    path = tmp_path / "core.pt"
    state = {"config": config.__dict__, "vocab": WORDS, "state": model.state_dict()}
    torch.save(state, path)
    return path, model


def read(path):
    head, _, values = path.read_bytes().partition(b"\n")
    return json.loads(head), values


def test_the_file_names_every_tensor_then_holds_their_values_in_order(tmp_path):
    path, model = saved(tmp_path)
    export(path, tmp_path / "core.bin")
    head, values = read(tmp_path / "core.bin")
    state = model.state_dict()
    assert [(t["name"], t["shape"]) for t in head["tensors"]] == [
        (name, list(tensor.shape)) for name, tensor in state.items()
    ]
    flat = torch.cat([tensor.flatten() for tensor in state.values()])
    assert len(values) == 4 * flat.numel()
    assert list(struct.unpack(f"<{flat.numel()}f", values)) == flat.tolist()


def test_the_file_says_what_the_engine_must_not_guess(tmp_path):
    path, _ = saved(tmp_path)
    export(path, tmp_path / "core.bin")
    head, _ = read(tmp_path / "core.bin")
    assert head["format"] == "docta-core-v2" and head["kind"] == "evaluate"
    # The words, in id order: the engine makes the tokens itself.
    assert head["vocab"] == WORDS
    assert head["config"]["heads"] == 2 and head["config"]["local_heads"] == 1
    marks = {"pad": PAD, "src": SRC, "body": BODY, "stop": STOP, "words_from": len(SPECIAL)}
    assert head["marks"] == marks


def test_a_core_saved_before_a_setting_existed_is_exported_with_its_default(tmp_path):
    path, _ = saved(tmp_path)
    state = torch.load(path, weights_only=True)
    del state["config"]["overlap"], state["config"]["name_runs"]
    torch.save(state, path)
    export(path, tmp_path / "core.bin")
    assert read(tmp_path / "core.bin")[0]["config"]["overlap"] is False


def test_a_file_that_is_no_core_is_an_error_in_one_line(tmp_path, capsys):
    (tmp_path / "x.pt").write_text("garbage")
    assert main([str(tmp_path / "x.pt"), str(tmp_path / "out")]) == 1
    assert capsys.readouterr().err.startswith("error: ")
    assert main(["only-one"]) == 2
    other = dict(torch.load(saved(tmp_path)[0], weights_only=True), kind="confront")
    torch.save(other, tmp_path / "other.pt")
    assert main([str(tmp_path / "other.pt"), str(tmp_path / "out")]) == 1
    assert "a confront core is not one the engine serves" in capsys.readouterr().err


def test_a_read_core_is_exported_with_its_kind_and_its_second_pointer(tmp_path):
    config = Config(d_model=8, layers=1, heads=2, ff=16, max_len=12, local_heads=1)
    model = CoreRead(config, vocab_size=20)
    state = {"kind": "read", "config": config.__dict__, "vocab": WORDS, "state": model.state_dict()}
    torch.save(state, tmp_path / "read.pt")
    export(tmp_path / "read.pt", tmp_path / "read.bin")
    head, values = read(tmp_path / "read.bin")
    assert head["kind"] == "read"
    assert [t["shape"] for t in head["tensors"] if t["name"].startswith("bridge.")] == [[1, 8], [1]]
    assert len(values) == 4 * sum(t.numel() for t in model.state_dict().values())
