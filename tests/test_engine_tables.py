"""The engine's character tables are generated from Python: the file in the
repository must be what the generator writes, or the tokens of training
and of serving could part without a test failing."""

import importlib.util
import unicodedata
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
TABLES = ROOT / "engine/src/unicode_tables.rs"


def generator():
    path = ROOT / "experiments/rust-tokens/tables.py"
    spec = importlib.util.spec_from_file_location("tables", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_the_tables_in_the_repository_are_the_generated_ones():
    kept = TABLES.read_text(encoding="utf-8")
    if f"Unicode {unicodedata.unidata_version}." not in kept:
        # Another Python carries other tables; the reference is the one named
        # in the file, checked where that Python runs.
        pytest.skip(f"tables of another Unicode version than {unicodedata.unidata_version}")
    assert generator().text() == kept
