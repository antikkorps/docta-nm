"""A core's weights in the format the Rust engine reads."""

import json
import struct

import torch
from docta_train.export_core import export
from docta_train.model import Config, CoreEvaluate
from docta_train.words import BODY, SPECIAL, SRC, STOP


def saved(tmp_path, config=None):
    config = config or Config(d_model=8, layers=1, heads=2, ff=16, max_len=12, local_heads=1)
    torch.manual_seed(3)
    model = CoreEvaluate(config, vocab_size=20)
    path = tmp_path / "core.pt"
    state = {"config": config.__dict__, "vocab": ["w"] * 20, "state": model.state_dict()}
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
    assert head["format"] == "docta-core-v1" and head["kind"] == "evaluate"
    assert head["config"]["heads"] == 2 and head["config"]["local_heads"] == 1
    assert head["marks"] == {"src": SRC, "body": BODY, "stop": STOP, "words_from": len(SPECIAL)}
