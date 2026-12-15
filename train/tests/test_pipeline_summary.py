"""The run's last word: each measure as a median and range over the seeds."""

import json

from docta_train.pipeline.summary import table


def scores(root, split, k, acc, chain, f1):
    out = root / "loop" / split / f"s{k}"
    out.mkdir(parents=True)
    overall = {"accuracy": acc, "justified_accuracy": acc, "abstention_f1": f1}
    by = {"chain": {"accuracy": chain}}
    model = {"overall": overall, "by_primitive": by}
    (out / "scores.json").write_text(json.dumps({"models": {"core_read": model}}))


def test_median_and_range_over_seeds(tmp_path):
    for k, acc in zip((1, 2, 3), (0.80, 0.82, 0.70), strict=True):
        scores(tmp_path, "test", k, acc, 0.5, 0.75)
    text = table(tmp_path, ("test",), (1, 2, 3))
    assert "test" in text
    assert "80.0 (70.0–82.0)" in text
    assert "seeds 3/3" in text


def test_a_missing_seed_is_said_not_hidden(tmp_path):
    scores(tmp_path, "test", 1, 0.80, 0.5, 0.75)
    text = table(tmp_path, ("test",), (1, 2))
    assert "seeds 1/2" in text
