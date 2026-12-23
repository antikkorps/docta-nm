"""Single sources of one-hop questions: does this source state the asked
fact, true or false? What Confront asks the Evaluate core of each source."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.shortcut import balance, rounds
from docta_train.stated_examples import stated_examples, stating

ASKED = "In what year was Varnelle founded?"
TRUE = Hit("s1", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.9)
FALSE = Hit("s2", "Notes on Varnelle", "Varnelle was founded in 1510.", 0.6)
ABOUT = Hit("s3", "Letters", "Varnelle has 300 inhabitants.", 0.8)
ALIKE = Hit("s4", "Annals of Brask", "Brask was founded in 1610.", 0.9)
FAR = Hit("s5", "Rolls", "Orlan Teste is a mason.", 0.9)

WORLD = {
    "type": "world", "world_id": "w1",
    "entities": [{"id": "e1", "name": "Varnelle"}, {"id": "e2", "name": "Brask"}],
    "facts": [
        {"id": "f1", "subj": "e1", "pred": "founded_in", "obj": 1432},
        {"id": "f2", "subj": "e1", "pred": "inhabitants", "obj": 300},
        {"id": "f3", "subj": "e2", "pred": "founded_in", "obj": 1610},
        {"id": "f4", "subj": "e2", "pred": "inhabitants", "obj": 80},
    ],
}  # fmt: skip


def source(hit, facts=(), false=()):
    lied = [{"fact": f, "obj": 0} for f in false]
    return {"type": "source", "world_id": "w1", "source_id": hit.source_id,
            "facts": list(facts), "false_claims": lied}  # fmt: skip


SOURCES = [source(TRUE, ["f1"]), source(FALSE, false=["f1"]), source(ABOUT, ["f2"]),
           source(ALIKE, ["f3"]), source(FAR)]  # fmt: skip


def question(qid="q1", text=ASKED, facts=("f1",), trap=None, hops=1):
    return {"type": "question", "world_id": "w1", "question_id": qid, "text": text, "hops": hops,
            "answerable": bool(facts), "required_facts": list(facts), "trap": trap}  # fmt: skip


def made(excerpts, q=None, qid=None):
    q = q or question()
    read = [Example("w1", qid or q["question_id"], "train", q["text"], tuple(excerpts), True)]
    said = stating([WORLD, *SOURCES, q])
    return list(stated_examples(read, {("w1", q["question_id"]): q}, said))


def test_a_source_stating_the_asked_fact_is_enough_alone_true_or_false():
    true, false = made([TRUE, FALSE])
    assert (true.excerpts, true.label, false.excerpts, false.label) == (
        (TRUE,),
        True,
        (FALSE,),
        True,
    )
    assert (true.question_id, true.question, true.split) == ("q1#stated", ASKED, "train")


def test_the_subject_named_or_the_same_kind_of_fact_of_another_is_not_enough():
    about, alike = made([ABOUT, ALIKE])
    assert (about.excerpts, about.label, alike.excerpts, alike.label) == (
        (ABOUT,), False, (ALIKE,), False,
    )  # fmt: skip


def test_a_source_about_neither_is_left_out():
    assert made([FAR]) == []


def test_an_unanswerable_question_has_no_source_that_is_enough():
    # Nothing states what is asked: the sources naming the subject are kept,
    # as "no", whatever else they state of it.
    missing = question(text="How many guilds does Varnelle have?", facts=())
    found = [(e.excerpts, e.label) for e in made([TRUE, ABOUT, ALIKE, FAR], missing)]
    assert found == [((TRUE,), False), ((ABOUT,), False)]


def test_an_undecidable_trap_requires_nothing_and_its_claims_are_still_enough():
    trap = question(facts=(), trap="undecidable")
    assert [e.label for e in made([TRUE, FALSE, ABOUT], trap)] == [True, True, False]


def test_two_hop_questions_comparisons_and_copies_give_none():
    assert made([TRUE], question(hops=2)) == []
    assert made([TRUE], question(text="Of Varnelle or Brask, which was founded earlier?")) == []
    assert made([TRUE], qid="q1#cf1") == []


def test_a_source_read_twice_for_a_question_is_kept_once():
    q = question()
    read = [Example("w1", "q1", "train", ASKED, (TRUE,), True),
            Example("w1", "q1", "train", ASKED, (TRUE, ABOUT), True)]  # fmt: skip
    found = stated_examples(read, {("w1", "q1"): q}, stating([WORLD, *SOURCES, q]))
    assert [e.excerpts for e in found] == [(TRUE,), (ABOUT,)]


def test_the_stated_examples_are_a_round_of_their_own():
    plain = [Example("w1", f"q{i}", "train", ASKED, (TRUE, ABOUT), i % 2 == 0) for i in range(8)]
    ours = made([TRUE, ABOUT, ALIKE])
    assert rounds(plain + ours)[8:] == [6, 6, 6]
    kept = balance(plain + ours, seed=0)
    assert [e for e in kept if "#" not in e.question_id] == balance(plain, seed=0)
