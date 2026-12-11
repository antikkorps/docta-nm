"""Serving reads what training read: whole excerpts, in search order, up to
the first that no longer fits. Training refuses an example longer than
max_len, so a cut excerpt is a shape no core ever saw; real articles outgrow
the input often, invented worlds never did."""

import pytest
from docta_orchestrator.search import Hit
from docta_train.reading import read_length
from test_fit import TINY
from test_frozen_at_inference import evaluate_core, read_core

Q = "When was Brask founded?"
SHORT = Hit("s1", "T", "Brask was founded in 1610.", 0.9)
# Long enough to overflow TINY's input after SHORT, and stating another year
# a cut could leave half-read.
LONG = Hit("s2", "T", " ".join(["Brask was founded in 1432, the records say."] * 12), 0.9)


def test_the_long_excerpt_overflows_the_tiny_core():
    assert read_length(Q, [SHORT]) <= TINY.max_len < read_length(Q, [SHORT, LONG])


def test_evaluate_leaves_out_an_excerpt_that_no_longer_fits(tmp_path):
    core = evaluate_core(tmp_path)
    assert core.prob_enough(Q, [SHORT, LONG]) == core.prob_enough(Q, [SHORT])


def test_read_leaves_out_an_excerpt_that_no_longer_fits(tmp_path):
    reader = read_core(tmp_path)
    assert reader.read(Q, [SHORT, LONG]) == reader.read(Q, [SHORT])
    assert reader.bridge(Q, [SHORT, LONG]) == reader.bridge(Q, [SHORT])


def test_an_excerpt_too_long_alone_leaves_the_core_nothing_to_read(tmp_path):
    reader = read_core(tmp_path)
    assert read_length(Q, [LONG]) > TINY.max_len
    assert reader.read(Q, [LONG]) is None


def test_a_question_longer_than_the_input_is_refused_clearly(tmp_path):
    core, reader = evaluate_core(tmp_path / "e"), read_core(tmp_path / "r")
    long_question = " ".join(["When was Brask founded?"] * 30)
    for serve in (lambda: core.prob_enough(long_question, [SHORT]),
                  lambda: reader.read(long_question, [SHORT])):  # fmt: skip
        with pytest.raises(ValueError, match="longer than max_len"):
            serve()
