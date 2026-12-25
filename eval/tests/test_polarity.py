"""The cases a negated fact makes (docs/design-negation.md), told from the
file's ground truth alone: no wording is read."""

import json

import pytest
from docta_eval.io import read_gold
from docta_eval.metrics import Pred, score
from docta_eval.polarity import cases, level
from docta_eval.report import render

WORLD = {
    "schema": "v6", "type": "world", "world_id": "w1", "seed": 1, "split": "test",
    "entities": [{"id": "e1", "kind": "city", "name": "Varnelle"},
                 {"id": "e2", "kind": "city", "name": "Brask"},
                 {"id": "e3", "kind": "person", "name": "Orlan Teste"},
                 {"id": "e4", "kind": "guild", "name": "Kel"},
                 {"id": "e5", "kind": "guild", "name": "Dorn"},
                 {"id": "e6", "kind": "person", "name": "Mira Solt"}],
    "facts": [
        {"id": "f1", "subj": "e3", "pred": "lives_in", "obj": "e1", "negated": False},
        {"id": "f2", "subj": "e3", "pred": "member_of", "obj": "e4", "negated": False},
        {"id": "f3", "subj": "e1", "pred": "founded_in", "obj": 1432, "negated": False},
        {"id": "f4", "subj": "e3", "pred": "lives_in", "obj": "e2", "negated": True},
        {"id": "f5", "subj": "e3", "pred": "member_of", "obj": "e5", "negated": True},
        {"id": "f6", "subj": "e6", "pred": "lives_in", "obj": "e1", "negated": True},
    ],
}  # fmt: skip


def source(sid, facts, lies=()):
    claims = [{"fact": f, "obj": "e2"} for f in lies]
    return {"schema": "v6", "type": "source", "world_id": "w1", "source_id": sid, "title": "T",
            "reliability": 0.9, "text": "…", "phrasings": [], "facts": facts,
            "false_claims": claims, "copy_of": None}  # fmt: skip


def asked(required=(), absent=(), hops=1, trap=None, qid="q1", template="Where is {s}?"):
    return {"schema": "v6", "type": "question", "world_id": "w1", "question_id": qid,
            "text": "?", "template": template, "hops": hops,
            "primitive": "retrieve" if required else "spot_missing",
            "answerable": bool(required), "answer": "Brask" if required else None,
            "required_facts": list(required), "required_sources": ["s1"] if required else [],
            "absent_facts": list(absent), "trap": trap,
            "expected_exit": "unresolved_contradiction" if trap else None}  # fmt: skip


def case(stated, **question):
    records = [WORLD, source("s1", stated), asked(**question)]
    return cases(records).get(("w1", "q1"))


@pytest.mark.parametrize(
    ("stated", "question", "expected"),
    [
        # The table of the design note: what is asked, what is stated.
        (["f4"], {"required": ["f4"]}, "denial_stated_alone"),
        (["f1", "f4"], {"required": ["f4"]}, "denial_beside_plain"),
        (["f1"], {"absent": ["f4"]}, "denial_asked_plain_only"),
        (["f4"], {"absent": ["f1"]}, "plain_asked_denial_only"),
        # Beside the table: the plain answer with its denial read next to it,
        # and a denial asked when neither it nor its plain fact is stated.
        (["f1", "f4"], {"required": ["f1"]}, "plain_beside_denial"),
        (["f2"], {"absent": ["f4"]}, "denial_asked_neither"),
    ],
)
def test_each_case_is_told_from_what_is_asked_and_what_is_stated(stated, question, expected):
    assert case(stated, **question) == expected


@pytest.mark.parametrize(
    ("stated", "question"),
    [
        (["f1"], {"required": ["f1"]}),  # its denial is in no source
        (["f1", "f5"], {"required": ["f1"]}),  # a denial of another relation
        (["f5"], {"absent": ["f1"]}),
        (["f1", "f6"], {"required": ["f1"]}),  # a denial about someone else
        (["f3"], {"required": ["f3"]}),  # a number is never denied
        (["f1", "f4"], {"absent": ["f2"]}),
        (["f1", "f3", "f4"], {"required": ["f1", "f3"], "hops": 2}),  # a chain
        (["f4"], {"absent": ["f1", "f3"], "hops": 2}),
        (["f4"], {"absent": ["f1"], "hops": 2}),  # a chain that misses its link only
        (["f1", "f3", "f4"], {"required": ["f1", "f3"]}),  # two facts in one hop: compared
        (["f1", "f4"], {"required": ["f1"], "trap": "contradiction"}),
    ],
)
def test_a_question_no_denial_bears_on_has_no_case(stated, question):
    assert case(stated, **question) is None


def test_a_question_on_one_fact_that_no_denial_bears_on_is_the_plain_level():
    # What the cases are read against: the same kind of question, not every
    # other one (a chain, a comparison and a trap score differently).
    plain = [(["f1"], {"required": ["f1"]}), (["f5"], {"absent": ["f1"]}),
             (["f3"], {"required": ["f3"]})]  # fmt: skip
    for stated, question in plain:
        assert levels(stated, **question) == "plain"
    # A comparison that misses one of its two facts names one fact too: its
    # second option is what tells it from a question on one fact.
    versus = "Which is older, {s} or {o}?"
    other = [(["f1"], {"absent": ["f3"], "template": versus}),
             (["f1", "f3"], {"required": ["f1", "f3"], "hops": 2}),
             (["f1", "f3"], {"required": ["f1", "f3"]}),
             (["f1"], {"required": ["f1"], "trap": "contradiction"})]  # fmt: skip
    for stated, question in other:
        assert levels(stated, **question) == "other"


def levels(stated, **question):
    records = [WORLD, source("s1", stated), asked(**question)]
    return level(records[2], cases(records).get(("w1", "q1")))


def test_a_false_claim_states_nothing():
    # A liar's value is no statement of the plain fact: the denial stands alone.
    records = [WORLD, source("s1", ["f4"]), source("s2", [], lies=["f1"]), asked(required=["f4"])]
    assert cases(records) == {("w1", "q1"): "denial_stated_alone"}


def test_a_source_written_after_the_question_counts():
    records = [WORLD, asked(required=["f1"]), source("s1", ["f1", "f4"])]
    assert cases(records) == {("w1", "q1"): "plain_beside_denial"}


def test_each_world_is_read_apart():
    other = {**WORLD, "world_id": "w2"}
    there = {**source("s1", ["f4"]), "world_id": "w2"}
    records = [WORLD, source("s1", ["f1"]), asked(required=["f1"]), other, there]
    assert cases(records) == {}


def write(tmp_path, stated, questions):
    path = tmp_path / "test.jsonl"
    records = [WORLD, source("s1", stated), *questions]
    path.write_text("".join(json.dumps(r) + "\n" for r in records), encoding="utf-8")
    return path


def test_scores_break_down_by_case_beside_the_plain_level_and_are_printed(tmp_path):
    questions = [asked(required=["f4"], qid="q1"), asked(required=["f1"], qid="q2"),
                 asked(required=["f3"], qid="q3"), asked(absent=["f5"], qid="q4"),
                 asked(required=["f1", "f3"], hops=2, qid="q5")]  # fmt: skip
    golds = read_gold(write(tmp_path, ["f1", "f3", "f4"], questions))
    expected = ["denial_beside_plain", "plain_beside_denial", "plain", "denial_asked_neither"]
    assert [g.polarity for g in golds] == [*expected, "other"]
    right = Pred(False, "Brask", frozenset({"s1"}), None)
    scores = score(golds, {("w1", "q1"): right})
    by_case = scores["by_polarity"]
    assert set(by_case) == {g.polarity for g in golds}
    assert (by_case["denial_beside_plain"]["accuracy"], by_case["plain"]["accuracy"]) == (1.0, 0.0)
    assert all(one["questions"] == 1 for one in by_case.values())
    printed = render({"core": scores})
    assert "polarity" in printed and "core · denial_beside_plain" in printed


def test_no_breakdown_by_case_when_no_question_has_one(tmp_path):
    golds = read_gold(write(tmp_path, ["f1", "f3"], [asked(required=["f1"])]))
    scores = score(golds, {})
    assert "by_polarity" not in scores and "polarity" not in render({"core": scores})
    assert [g.polarity for g in golds] == ["plain"]
