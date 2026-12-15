"""The data check: what was just built against the recipe's recorded sums."""

from docta_train.pipeline.sums import compare, record


def build(root):
    (root / "worlds").mkdir(parents=True)
    (root / "worlds" / "train.jsonl").write_text("a\n")
    (root / "pairs").mkdir()
    (root / "pairs" / "train.jsonl").write_text("b\n")


def test_identical_data_passes(tmp_path):
    build(tmp_path / "data")
    sums = tmp_path / "loop.sums"
    record(tmp_path / "data", sums)
    assert compare(tmp_path / "data", sums) == []


def test_a_changed_file_is_named(tmp_path):
    build(tmp_path / "data")
    sums = tmp_path / "loop.sums"
    record(tmp_path / "data", sums)
    (tmp_path / "data" / "pairs" / "train.jsonl").write_text("c\n")
    assert compare(tmp_path / "data", sums) == ["pairs/train.jsonl differs"]


def test_a_missing_or_extra_file_is_named(tmp_path):
    build(tmp_path / "data")
    sums = tmp_path / "loop.sums"
    record(tmp_path / "data", sums)
    (tmp_path / "data" / "worlds" / "train.jsonl").unlink()
    (tmp_path / "data" / "worlds" / "val.jsonl").write_text("d\n")
    assert compare(tmp_path / "data", sums) == [
        "worlds/train.jsonl missing",
        "worlds/val.jsonl not in the recorded sums",
    ]
