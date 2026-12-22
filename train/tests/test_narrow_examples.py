"""Narrow examples: a bridge's sentences and its link, as the net hands them."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.narrow_examples import narrow_examples

CHAIN = "In what year was the city where Orlan Teste lives founded?"
LINK = Hit("s2", "Notes", "Orlan Teste lives in Varnelle. Brask has 300 inhabitants.", 0.7)
FACT = Hit("s1", "Chronicle", "Varnelle was founded in 1432.", 0.9)
OTHER = Hit("s3", "Ledger", "Varnelle has 5210 inhabitants. Dorn was founded in 1500.", 0.8)
BRIDGES = {("w1", "q1"): ("Varnelle", "s2")}


def question(answerable=True, answer="1432", text=CHAIN):
    return {
        "world_id": "w1", "question_id": "q1", "text": text, "answerable": answerable,
        "answer": answer if answerable else None,
        "required_sources": ["s2", "s1"] if answerable else [],
    }  # fmt: skip


def narrowed(excerpts, q=None, bridges=BRIDGES, label=True):
    q = q or question()
    read = [Example("w1", "q1", "train", q["text"], tuple(excerpts), label)]
    return list(narrow_examples(read, {("w1", "q1"): q}, bridges))


def test_a_chain_is_judged_on_its_bridges_sentences_and_its_link():
    [e] = narrowed([LINK, FACT, OTHER])
    assert e.excerpts == (
        Hit("s2", "Notes", "Orlan Teste lives in Varnelle.", 0.7),
        FACT,
        Hit("s3", "Ledger", "Varnelle has 5210 inhabitants.", 0.8),
    )
    assert (e.question, e.question_id, e.split, e.label) == (CHAIN, "q1#narrow", "train", True)


def test_the_bridges_other_facts_are_not_enough():
    # The shape the loop got wrong: the population is asked, no source gives
    # it, the bridge's founding year is there.
    asked = "How many inhabitants does the city where Orlan Teste lives have?"
    [e] = narrowed([LINK, FACT], question(answerable=False, text=asked), label=False)
    assert e.label is False


def test_an_answerable_chain_whose_fact_was_not_read_is_not_enough():
    [e] = narrowed([LINK, OTHER], label=False)
    assert e.label is False


def test_the_answer_must_be_said_in_what_is_kept():
    # The needed source was read, but the sentence stating the answer names
    # another entity and is cut: what is left does not hold it.
    elsewhere = Hit("s1", "Chronicle", "Varnelle is old. Dorn was founded in 1432.", 0.9)
    [e] = narrowed([LINK, elsewhere])
    assert e.label is False


def test_the_same_number_said_by_another_source_is_not_the_answer():
    # The needed source was not read: a number that happens to match, said
    # of the bridge elsewhere, states another fact.
    same = Hit("s3", "Ledger", "Varnelle has 1432 inhabitants. Dorn is far.", 0.8)
    [e] = narrowed([LINK, same], label=False)
    assert e.label is False


def test_a_link_said_with_a_pronoun_is_judged_from_the_subjects_sentence():
    said = "Orlan Teste is a mason. Varnelle is his home."
    link = Hit("s2", "Notes", f"{said} Brask has 300 inhabitants.", 0.7)
    [e] = narrowed([link, FACT])
    assert e.excerpts == (Hit("s2", "Notes", said, 0.7), FACT)
    assert e.label is True


def test_a_chain_no_source_answers_is_never_enough_whatever_the_text_holds():
    odd = Hit("s1", "Chronicle", "None doubt that Varnelle is old. Dorn is far.", 0.9)
    [e] = narrowed([LINK, odd], question(answerable=False), label=False)
    assert e.label is False


def test_no_example_for_a_bridge_code_does_not_tie_to_the_subject():
    # The loop only judges a bridge a sentence about the subject brings in.
    # Here the pronoun sentence follows one about someone else: cut to the
    # bridge's sentences, the link would be a "his" no one can resolve.
    untied = "Orlan Teste is a mason. Kel is a smith. Varnelle is his home."
    link = Hit("s2", "Notes", untied, 0.7)
    assert narrowed([link, FACT, OTHER]) == []


def test_no_example_when_nothing_is_said_of_the_bridge_beyond_its_link():
    # The loop judges a bridge only once something is read about it: a link
    # alone, always "not enough", would let the excerpt count tell the label.
    far = Hit("s9", "Atlas", "Dorn is far. Brask is near.", 0.5)
    assert narrowed([LINK, far], label=False) == []


def test_the_link_must_still_be_said_in_what_is_kept():
    # Another sentence ties the bridge to the subject, so the pronoun link's
    # own run is not kept: "Varnelle is his home." alone links no one.
    link = Hit("s2", "Notes", "Orlan Teste is a mason. Varnelle is his home. Brask is far.", 0.7)
    aside = Hit("s5", "Letters", "Varnelle bores Orlan Teste. Dorn is far.", 0.6)
    [e] = narrowed([link, FACT, aside])
    assert Hit("s2", "Notes", "Varnelle is his home.", 0.7) in e.excerpts
    assert e.label is False


def test_the_answer_said_by_another_source_does_not_stand_for_its_sentence():
    # The sentence stating the ruler names him and not the city, so it is
    # cut; the ruler named elsewhere about the city is not the asked fact.
    asked = "Who rules the city where Orlan Teste lives?"
    fact = Hit("s1", "Chronicle", "Varnelle is old. Its ruler is Kel Dorn.", 0.9)
    aside = Hit("s3", "Ledger", "Kel Dorn once left Varnelle. Brask is far.", 0.8)
    [e] = narrowed([LINK, fact, aside], question(answer="Kel Dorn", text=asked))
    assert e.label is False


def test_two_questions_may_share_a_narrow_reading():
    q2 = dict(question(), question_id="q2")
    read = [Example("w1", qid, "train", CHAIN, (LINK, FACT, OTHER), True) for qid in ("q1", "q2")]
    questions = {("w1", "q1"): question(), ("w1", "q2"): q2}
    bridges = {**BRIDGES, ("w1", "q2"): ("Varnelle", "s2")}
    found = narrow_examples(read, questions, bridges)
    assert [e.question_id for e in found] == ["q1#narrow", "q2#narrow"]


def test_the_cli_refuses_to_write_over_the_examples_it_reads(tmp_path, capsys):
    from docta_train.narrow_examples import main

    path = tmp_path / "train.jsonl"
    path.write_text("kept\n")
    assert main([str(tmp_path / "worlds.jsonl"), str(path), "--out", str(path)]) == 2
    assert path.read_text() == "kept\n"
    assert "would be overwritten" in capsys.readouterr().err


def test_no_example_when_the_link_was_not_read():
    assert narrowed([FACT, OTHER], label=False) == []


def test_no_example_without_a_known_bridge():
    assert narrowed([LINK, FACT, OTHER], bridges={}) == []


def test_no_example_when_nothing_is_cut():
    # The same excerpts twice would only count the question twice.
    whole = Hit("s2", "Notes", "Orlan Teste lives in Varnelle.", 0.7)
    assert narrowed([whole, FACT]) == []


def test_the_same_narrow_reading_is_kept_once_per_question():
    q = question()
    first = Example("w1", "q1", "train", CHAIN, (LINK, FACT), True)
    after = Example("w1", "q1", "train", CHAIN, (LINK, FACT, OTHER), True)
    again = Example("w1", "q1", "train", CHAIN, (LINK, FACT), True)
    found = list(narrow_examples([first, after, again], {("w1", "q1"): q}, BRIDGES))
    assert [len(e.excerpts) for e in found] == [2, 3]


def test_counterfactual_copies_are_left_alone():
    # A copy's text was edited: ground truth no longer says what it holds.
    copy = Example("w1", "q1#cf0", "train", CHAIN, (LINK, FACT, OTHER), False)
    assert list(narrow_examples([copy], {("w1", "q1"): question()}, BRIDGES)) == []


def test_narrow_examples_are_balanced_apart_and_leave_the_other_draws_alone():
    # Mixed into a round, they would change which ordinary examples are
    # drawn, and their short excerpts would tell the label.
    from docta_train.shortcut import balance, rounds

    ordinary = [Example("w1", f"q{i}", "train", CHAIN, (LINK, FACT), i % 3 == 0) for i in range(30)]
    narrow = [Example("w1", f"q{i}#narrow", "train", CHAIN, (FACT,), i % 2 == 0) for i in range(10)]
    assert set(rounds(ordinary + narrow)[30:]) == {3}
    kept = balance(ordinary + narrow, seed=0)
    assert [e for e in kept if "#" not in e.question_id] == balance(ordinary, seed=0)
    labels = [e.label for e in kept if e.question_id.endswith("#narrow")]
    assert labels.count(True) == labels.count(False) == 5


def test_a_narrow_example_built_here_is_one_balancing_knows():
    from docta_train.shortcut import rounds

    assert rounds(narrowed([LINK, FACT, OTHER])) == [3]
