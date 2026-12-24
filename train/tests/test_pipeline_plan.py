"""The retrain-all plan: the recipe of record read, and every step it implies."""

import re
from pathlib import Path

import pytest
from docta_train.pipeline.plan import plan
from docta_train.pipeline.recipe import RecipeError, load

RECIPE = Path(__file__).parents[2] / "recipes" / "loop.toml"


def steps(tmp_path):
    return plan(load(RECIPE), tmp_path)


def test_the_recipe_of_record_loads():
    recipe = load(RECIPE)
    assert recipe.seeds == (1, 2, 3, 4, 5)
    assert recipe.evaluate.kept_epoch == 8


def test_an_unknown_key_is_refused(tmp_path):
    bad = tmp_path / "bad.toml"
    bad.write_text(RECIPE.read_text() + '\n[extra]\nx = "y"\n')
    with pytest.raises(RecipeError, match="extra"):
        load(bad)


def test_data_comes_first_and_is_shared(tmp_path):
    names = [s.name for s in steps(tmp_path)]
    data = ["worldgen", "load", "evaluate-data", "pairs", "judged", "read-data", "sums", "smoke"]
    assert names[: len(data)] == data
    assert all(s.seed is None for s in steps(tmp_path)[: len(data)])


def test_every_core_is_trained_on_every_seed(tmp_path):
    names = {s.name for s in steps(tmp_path)}
    for k in (1, 2, 3, 4, 5):
        assert {f"evaluate-s{k}", f"read-s{k}", f"loop-test-s{k}", f"loop-val-s{k}"} <= names


def test_cores_train_before_any_loop_runs(tmp_path):
    names = [s.name for s in steps(tmp_path)]
    last_fit = max(i for i, n in enumerate(names) if n.startswith(("evaluate-s", "read-s")))
    first_loop = min(i for i, n in enumerate(names) if n.startswith("loop-"))
    assert last_fit < first_loop


def test_a_fit_carries_the_recipe_and_its_seed(tmp_path):
    fit = next(s for s in steps(tmp_path) if s.name == "evaluate-s3")
    argv = " ".join(fit.argv)
    assert "docta_train.fit " in argv + " "
    assert "--seed 3" in argv and "--device mps" in argv and "--name-runs" in argv
    assert str(tmp_path / "data" / "judged") in argv


def test_a_loop_uses_its_seeds_cores_at_the_kept_epoch(tmp_path):
    loop = next(s for s in steps(tmp_path) if s.name == "loop-test-s2")
    argv = " ".join(loop.argv)
    assert str(tmp_path / "models" / "evaluate" / "s2" / "epoch-8.pt") in argv
    assert str(tmp_path / "models" / "read" / "s2" / "model.pt") in argv
    assert "--confront read" in argv
    assert loop.needs == ("evaluate-s2", "read-s2")


def test_a_loop_scores_the_net_beside_the_model_without_it(tmp_path):
    loop = next(s for s in steps(tmp_path) if s.name == "loop-val-s1")
    out = tmp_path / "loop" / "val" / "s1"
    scored = " ".join(str(word) for command in loop.commands for word in command)
    assert str(out / "core_bridge.jsonl") in scored and str(out / "core_net.jsonl") in scored


def test_each_step_has_its_own_marker_and_log(tmp_path):
    all_steps = steps(tmp_path)
    assert len({s.done for s in all_steps}) == len(all_steps)
    assert len({s.log for s in all_steps}) == len(all_steps)


def test_a_smoke_train_of_each_core_runs_before_the_long_fits(tmp_path):
    smoke = next(s for s in steps(tmp_path) if s.name == "smoke")
    mods = [c[c.index("-m") + 1] for c in smoke.commands]
    assert mods == ["docta_train.fit", "docta_train.fit_read"]
    for c in smoke.commands:
        assert "--max-train" in c and c[c.index("--epochs") + 1] == "1"
        # A few steps only: a warmup of thousands would refuse --decay.
        assert c[c.index("--warmup") + 1] == "0"


def test_every_step_names_what_it_must_leave(tmp_path):
    by = {s.name: s for s in steps(tmp_path)}
    assert all(s.outputs for s in by.values())
    assert tmp_path / "models" / "evaluate" / "s3" / "epoch-8.pt" in by["evaluate-s3"].outputs
    assert tmp_path / "models" / "read" / "s3" / "model.pt" in by["read-s3"].outputs
    assert tmp_path / "loop" / "val" / "s3" / "scores.json" in by["loop-val-s3"].outputs


def judged_steps(tmp_path, kinds='["narrow", "single", "stated"]'):
    recipe = tmp_path / "loop.toml"
    text, swapped = re.subn(r"(?m)^judged = .*$", f"judged = {kinds}", RECIPE.read_text())
    assert swapped == 1
    recipe.write_text(text)
    return plan(load(recipe), tmp_path, recipe)


def test_the_recipe_of_record_asks_for_the_three_kinds():
    assert load(RECIPE).evaluate.judged == ("narrow", "single", "stated")


def test_without_judged_kinds_the_fit_reads_the_pairs_and_no_step_is_added(tmp_path):
    by = {s.name: s for s in judged_steps(tmp_path, "[]")}
    assert "judged" not in by
    for name in ("evaluate-s2", "smoke"):
        argv = by[name].argv
        assert argv[argv.index("--data") + 1] == str(tmp_path / "data" / "pairs")


def test_judged_kinds_add_a_step_after_the_pairs_and_the_fits_read_it(tmp_path):
    all_steps = judged_steps(tmp_path)
    names = [s.name for s in all_steps]
    assert names[:5] == ["worldgen", "load", "evaluate-data", "pairs", "judged"]
    by, d = {s.name: s for s in all_steps}, tmp_path / "data"
    built = " ".join(by["judged"].argv)
    assert "docta_train.judged " in built and "--kinds narrow single stated" in built
    assert f"{d / 'worlds' / 'train.jsonl'} {d / 'pairs' / 'train.jsonl'}" in built
    assert by["judged"].outputs == (d / "judged" / "train.jsonl", d / "judged" / "val.jsonl")
    # val is the pairs' own: the judged examples are train's only.
    copy = ("cp", str(d / "pairs" / "val.jsonl"), str(d / "judged" / "val.jsonl"))
    assert by["judged"].commands[1] == copy
    for name in ("evaluate-s2", "smoke"):
        argv = by[name].argv
        assert argv[argv.index("--data") + 1] == str(d / "judged")


def test_judged_examples_stay_out_of_the_read_cores_data(tmp_path):
    read = next(s for s in judged_steps(tmp_path) if s.name == "read-data")
    data = tmp_path / "data"
    assert str(data / "label") in read.argv
    assert not any(str(data / kept) in word for kept in ("judged", "pairs") for word in read.argv)


def test_a_judged_kind_asked_twice_is_refused_when_the_recipe_loads(tmp_path):
    with pytest.raises(RecipeError, match="twice"):
        judged_steps(tmp_path, '["narrow", "stated", "narrow"]')


def test_an_unknown_judged_kind_is_refused_when_the_recipe_loads(tmp_path):
    with pytest.raises(RecipeError, match="judged"):
        judged_steps(tmp_path, '["narrow", "sideways"]')
