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
    return list(stated_examples(read, {("w1", q["question_id"]): q}, said, share=1))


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
    found = stated_examples(read, {("w1", "q1"): q}, stating([WORLD, *SOURCES, q]), share=1)
    assert [e.excerpts for e in found] == [(TRUE,), (ABOUT,)]


def test_the_stated_examples_are_a_round_of_their_own():
    plain = [Example("w1", f"q{i}", "train", ASKED, (TRUE, ABOUT), i % 2 == 0) for i in range(8)]
    ours = made([TRUE, ABOUT, ALIKE])
    assert rounds(plain + ours)[8:] == [6, 6, 6]
    kept = balance(plain + ours, seed=0)
    assert [e for e in kept if "#" not in e.question_id] == balance(plain, seed=0)


BOUND = Hit("s6", "Letters", "Varnelle trades with Brask. Brask was founded in 1610.", 0.8)


def test_each_world_is_read_apart():
    # Fact and source ids recur in every world: nothing is carried over.
    other = {**WORLD, "world_id": "w2"}
    lone = {"type": "source", "world_id": "w2", "source_id": "s9", "facts": [], "false_claims": []}
    asked = question() | {"world_id": "w2"}
    said = stating([WORLD, *SOURCES, question(), other, lone, asked])
    assert said[("w1", "q1")] == ({"s1", "s2"}, {"s1", "s2", "s4"})
    assert said[("w2", "q1")] == (set(), set())


def test_a_false_claim_counts_as_the_same_kind_of_fact():
    said = stating([WORLD, *SOURCES, question("q2", "When was Brask founded?", ("f3",))])
    assert said[("w1", "q2")] == ({"s4"}, {"s1", "s2", "s4"})


def test_a_trap_whose_fact_cannot_be_told_gives_no_example():
    # Two contested facts about one subject: which one an undecidable trap
    # asks is not in its record, and "nothing states it" would be a wrong label.
    twice = [*SOURCES, source(ABOUT, false=["f2"])]
    trap = question(facts=(), trap="undecidable")
    said = stating([WORLD, *twice, trap])
    assert ("w1", "q1") not in said
    read = [Example("w1", "q1", "train", ASKED, (TRUE, FALSE), True)]
    assert list(stated_examples(read, {("w1", "q1"): trap}, said)) == []


def test_the_subject_is_looked_for_in_the_body_as_whole_words():
    titled = Hit("s7", "Annals of Varnelle", "It has two gates.", 0.9)
    inside = Hit("s8", "Rolls", "Varnellette has two gates.", 0.9)
    assert made([titled, inside]) == []


def test_a_source_is_kept_once_per_question_not_once_for_all():
    one, two = question("q1"), question("q2", "How many inhabitants has Varnelle?", ("f2",))
    read = [Example("w1", q["question_id"], "val", q["text"], (TRUE,), True) for q in (one, two)]
    questions = {("w1", q["question_id"]): q for q in (one, two)}
    said = stating([WORLD, *SOURCES, one, two])
    found = list(stated_examples(read, questions, said, share=1))
    assert [(e.question_id, e.label, e.split) for e in found] == [
        ("q1#stated", True, "val"), ("q2#stated", False, "val"),
    ]  # fmt: skip


def test_every_no_that_asks_to_tie_the_fact_to_the_subject_is_kept_and_a_third_of_the_others():
    # Subject named and the asked kind of fact said of another: the "no" that
    # cannot be told by either cue alone. Rare, so the others are thinned.
    q = question()
    easy = [Hit(f"t{i}", "Letters", f"Varnelle has {i} gates.", 0.8) for i in range(300)]
    records = [WORLD, *SOURCES, source(BOUND, ["f3"]), *(source(h) for h in easy), q]
    read = [Example("w1", "q1", "train", ASKED, (BOUND, *easy), False)]
    found = list(stated_examples(read, {("w1", "q1"): q}, stating(records)))
    again = list(stated_examples(read, {("w1", "q1"): q}, stating(records)))
    assert found == again and found[0].excerpts == (BOUND,)
    assert 70 <= len(found) - 1 <= 130


def test_the_command_refuses_to_write_over_the_examples_it_reads(tmp_path, capsys):
    from docta_train.stated_examples import main

    path = tmp_path / "train.jsonl"
    path.write_text("kept\n")
    assert main([str(tmp_path / "worlds.jsonl"), str(path), "--out", str(path)]) == 2
    assert path.read_text() == "kept\n"
    assert "would be overwritten" in capsys.readouterr().err


def test_a_source_stating_the_fact_is_kept_whatever_it_names():
    # The fact said by a pronoun sentence, the subject named in the title only.
    pronoun = Hit("s9", "Annals of Varnelle", "It was founded in 1432.", 0.9)
    q = question()
    said = stating([WORLD, *SOURCES, source(pronoun, ["f1"]), q])
    read = [Example("w1", "q1", "train", ASKED, (pronoun,), True)]
    for _ in range(20):  # never thinned
        [e] = stated_examples(read, {("w1", "q1"): q}, said, share=0)
        assert e.label is True
