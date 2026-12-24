"""The engine's token fixtures are what `words.py` gives today: a change to
the tokens that left them as they were would keep the engine's tests green
on stale ids."""

import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KEPT = ROOT / "engine/tests/fixtures"
FILES = ("tokens.jsonl", "vocabs.json")


def test_the_token_fixtures_are_the_ones_python_writes_today(tmp_path, monkeypatch):
    folder = ROOT / "experiments/rust-forward"
    monkeypatch.syspath_prepend(str(folder))
    spec = importlib.util.spec_from_file_location("fixture", folder / "fixture.py")
    module = importlib.util.module_from_spec(spec)
    monkeypatch.setitem(sys.modules, "fixture", module)
    spec.loader.exec_module(module)
    module.tokens(tmp_path)
    for name in FILES:
        assert (tmp_path / name).read_bytes() == (KEPT / name).read_bytes(), name
