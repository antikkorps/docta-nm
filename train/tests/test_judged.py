"""What the fit reads when the recipe asks for examples judged alone: the
pairs, then each kind asked for, in the order asked."""

import pytest
from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.judged import KINDS, judged, main

HIT = Hit("s1", "Annals", "Varnelle was founded in 1432.", 0.9)
PAIRS = [Example("w1", f"q{i}", "train", "In what year was Varnelle founded?", (HIT,), True)
         for i in range(3)]  # fmt: skip


def tagged(tag):
    def build(examples, records):
        # The count of what it was handed is in the id: a builder fed more than the pairs shows.
        return [Example("w1", f"{e.question_id}#{tag}{len(records)}of{len(examples)}", "train",
                        e.question, e.excerpts, False) for e in examples[:2]]  # fmt: skip

    return build


BUILDERS = {"a": tagged("a"), "b": tagged("b")}


def test_the_pairs_come_first_then_each_kind_in_the_order_asked():
    ids = [e.question_id for e in judged(PAIRS, [{}], ("b", "a"), BUILDERS)]
    assert ids == ["q0", "q1", "q2", "q0#b1of3", "q1#b1of3", "q0#a1of3", "q1#a1of3"]


def test_each_kind_is_built_from_the_pairs_alone():
    # Not from what an earlier kind added: a kind's draw must not depend on the others.
    only_a = [e for e in judged(PAIRS, [], ("a",), BUILDERS) if "#" in e.question_id]
    after_b = [e for e in judged(PAIRS, [], ("b", "a"), BUILDERS) if "#a" in e.question_id]
    assert only_a == after_b


def test_an_unknown_kind_is_refused_before_anything_is_built():
    with pytest.raises(ValueError, match="unknown kind 'c'"):
        judged(PAIRS, [], ("a", "c"), BUILDERS)


def test_the_three_kinds_of_the_arms_are_known():
    assert list(KINDS) == ["narrow", "single", "stated"]


def test_the_command_refuses_to_write_over_the_examples_it_reads(tmp_path, capsys):
    path = tmp_path / "train.jsonl"
    path.write_text("kept\n")
    argv = [str(tmp_path / "worlds.jsonl"), str(path), "--out", str(path), "--kinds", "stated"]
    assert main(argv) == 2
    assert path.read_text() == "kept\n"
    assert "would be overwritten" in capsys.readouterr().err
