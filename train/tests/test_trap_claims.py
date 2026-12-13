"""Evaluate's label on trap questions: enough once any value for the asked
fact was read, true or false. Weighing is Confront's; Evaluate cannot see
reliability, so a label that asked it to would not be learnable."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import enough
from docta_train.trap_claims import claim_sources, with_claims

WORLD = {"type": "world", "world_id": "w1",
         "entities": [{"id": "e1", "kind": "city", "name": "Varnelle"},
                      {"id": "e2", "kind": "city", "name": "Brask"}],
         "facts": [{"id": "f1", "subj": "e1", "pred": "founded_in", "obj": 1432},
                   {"id": "f2", "subj": "e2", "pred": "founded_in", "obj": 1610}]}  # fmt: skip


def source(sid, facts=(), false=(), copy_of=None):
    return {"type": "source", "world_id": "w1", "source_id": sid, "facts": list(facts),
            "false_claims": [{"fact": f, "obj": 1} for f in false], "copy_of": copy_of}  # fmt: skip


def question(qid, text, trap, required=()):
    return {"type": "question", "world_id": "w1", "question_id": qid, "text": text,
            "trap": trap, "answerable": trap != "undecidable", "hops": 1,
            "required_facts": list(required),
            "required_sources": ["s1"] if required else []}  # fmt: skip


SOURCES = [source("s1", ["f1"]), source("s2", false=["f1"]),
           source("s3", false=["f1"], copy_of="s2"), source("s4", ["f2"])]  # fmt: skip
CONTRADICTION = question("q1", "In what year was Varnelle founded?", "contradiction", ["f1"])
UNDECIDABLE = question("q2", "In what year was Varnelle founded?", "undecidable")


def label(q, read):
    records = [WORLD, *SOURCES, q]
    (marked,) = with_claims(records, [q])
    return enough(marked, [Hit(s, "t", "b", 0.9) for s in read])


def test_a_false_claim_read_alone_is_enough_for_evaluate():
    assert label(CONTRADICTION, ["s2"]) and label(CONTRADICTION, ["s3"])  # origin or its copy


def test_an_undecidable_trap_is_enough_once_either_claim_is_read():
    assert label(UNDECIDABLE, ["s1"]) and label(UNDECIDABLE, ["s2", "s4"])


def test_nothing_on_the_asked_fact_is_not_enough():
    assert not label(UNDECIDABLE, ["s4"]) and not label(CONTRADICTION, ["s4"])


def test_the_undecidable_fact_is_the_contested_one_about_the_asked_subject():
    records = [WORLD, *SOURCES, source("s5", false=["f2"]), UNDECIDABLE]
    assert claim_sources(records)[("w1", "q2")] == {"s1", "s2", "s3"}


def test_questions_without_a_trap_keep_their_label():
    plain = question("q3", "In what year was Brask founded?", None, ["f2"])
    (marked,) = with_claims([WORLD, *SOURCES, plain], [plain])
    assert "claim_sources" not in marked
