"""Stated examples when a world denies (docs/design-negation.md): a denial
and the plain fact it sits beside are told apart by what is asked."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.stated_examples import stated_examples, stating

LIVES = Hit("s1", "Rolls", "Orlan Teste lives in Varnelle.", 0.9)
DENIES = Hit("s2", "Letters", "Orlan Teste does not live in Brask.", 0.9)
OTHER = Hit("s3", "Notes", "Mira Solt does not live in Varnelle.", 0.9)
FAR = Hit("s4", "Annals", "Brask was founded in 1610.", 0.9)

WORLD = {
    "type": "world", "world_id": "w1",
    "entities": [{"id": "e1", "name": "Varnelle"}, {"id": "e2", "name": "Brask"},
                 {"id": "e3", "name": "Orlan Teste"}, {"id": "e4", "name": "Mira Solt"}],
    "facts": [
        {"id": "f1", "subj": "e3", "pred": "lives_in", "obj": "e1", "negated": False},
        {"id": "f2", "subj": "e2", "pred": "founded_in", "obj": 1610, "negated": False},
        {"id": "f3", "subj": "e3", "pred": "lives_in", "obj": "e2", "negated": True},
        {"id": "f4", "subj": "e4", "pred": "lives_in", "obj": "e1", "negated": True},
    ],
}  # fmt: skip
STATED = {"s1": ["f1"], "s2": ["f3"], "s3": ["f4"], "s4": ["f2"]}
SOURCES = [
    {"type": "source", "world_id": "w1", "source_id": s, "facts": f, "false_claims": []}
    for s, f in STATED.items()
]
PLAIN = "In which city does Orlan Teste live?"
DENIED = "In which city does Orlan Teste not live?"


def labels(text, facts, share=0.0):
    """Each source kept for the question, with its label. At a share of 0
    only a "yes" and a "no" holding both cues are kept."""
    q = {"type": "question", "world_id": "w1", "question_id": "q1", "text": text, "hops": 1,
         "answerable": bool(facts), "required_facts": facts, "trap": None}  # fmt: skip
    read = [Example("w1", "q1", "train", text, (LIVES, DENIES, OTHER, FAR), True)]
    said = stating([WORLD, *SOURCES, q])
    made = stated_examples(read, {("w1", "q1"): q}, said, share=share)
    return {e.excerpts[0].source_id: e.label for e in made}


def test_a_denial_of_the_subject_is_a_kept_no_to_the_plain_question():
    assert labels(PLAIN, ["f1"]) == {"s1": True, "s2": False}


def test_the_plain_fact_is_a_kept_no_to_the_question_on_the_denial():
    assert labels(DENIED, ["f3"]) == {"s1": False, "s2": True}


def test_a_denial_of_someone_else_holds_one_cue_like_any_such_fact():
    assert labels(PLAIN, ["f1"], share=1.0) == {"s1": True, "s2": False, "s3": False}


def test_a_denial_kept_out_of_every_source_leaves_only_noes():
    # The subject's other denial (its guild) is the one no source states.
    # Nothing is required, so no source is known to hold the asked kind of
    # fact: the subject's sources are the one-cue "no" of any unanswerable
    # question.
    asked = "Which guild does Orlan Teste not belong to?"
    assert labels(asked, [], share=1.0) == {"s1": False, "s2": False}
