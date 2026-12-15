"""retrain-all's checks before launch and its dry run."""

from pathlib import Path

from docta_train.pipeline.__main__ import main
from docta_train.pipeline.preflight import problems

RECIPE = Path(__file__).parents[2] / "recipes" / "loop.toml"


def test_a_clean_machine_passes(tmp_path):
    assert problems(tmp_path, min_gb=0, git_status=lambda: "", reach_db=lambda: None) == []


def test_each_problem_is_named(tmp_path):
    found = problems(
        tmp_path,
        min_gb=10**9,
        git_status=lambda: " M train/x.py",
        reach_db=lambda: "connection refused",
    )
    assert len(found) == 3
    assert "GB free" in found[0]
    assert "uncommitted" in found[1]
    assert "connection refused" in found[2]


def test_a_dry_run_lists_every_step_and_runs_none(tmp_path, capsys):
    assert main([str(RECIPE), "--root", str(tmp_path), "--dry-run"]) == 0
    out = capsys.readouterr().out
    assert "worldgen" in out and "evaluate-s5" in out and "loop-val-s5" in out
    assert not (tmp_path / "done").exists()


def test_resuming_under_another_commit_or_recipe_is_refused(tmp_path):
    from docta_train.pipeline.__main__ import same_run

    first = {"commit": "aaa", "recipe_sha256": "r1"}
    assert same_run(tmp_path, first) is None  # first run: recorded
    assert same_run(tmp_path, first) is None  # same run: resumes
    changed = same_run(tmp_path, {"commit": "bbb", "recipe_sha256": "r1"})
    assert changed is not None and "aaa" in changed
