"""Single-source examples: one source of a chain, as Confront hands it."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.shortcut import balance, rounds
from docta_train.single_examples import (
    joined_examples,
    single_examples,
    stating_the_asked_fact,
)

CHAIN = "In what year was the city where Orlan Teste lives founded?"
LINK = Hit("s2", "Notes", "Orlan Teste lives in Varnelle. Brask has 300 inhabitants.", 0.7)
FACT = Hit("s1", "Chronicle", "Varnelle was founded in 1432.", 0.9)
BRIDGES = {("w1", "q1"): ("Varnelle", "s2")}
BOTH = Hit("s4", "Annals", "Orlan Teste lives in Varnelle. Varnelle was founded in 1432.", 0.8)


def question(sources=("s2", "s1"), answerable=True, text=CHAIN, hops=2):
    return {
        "world_id": "w1", "question_id": "q1", "text": text, "answerable": answerable,
        "answer": "1432" if answerable else None, "hops": hops,
        "required_sources": list(sources) if answerable else [],
    }  # fmt: skip


def singles(excerpts, q=None, qid="q1"):
    q = q or question()
    read = [Example("w1", qid, "train", q["text"], tuple(excerpts), True)]
    return list(single_examples(read, {("w1", "q1"): q}, BRIDGES))


def test_each_source_of_a_chain_is_judged_alone_and_one_hop_is_not_enough():
    link, fact = singles([LINK, FACT])
    assert (link.excerpts, fact.excerpts) == ((LINK,), (FACT,))
    assert (link.question_id, link.question, link.split) == ("q1#single", CHAIN, "train")
    assert (link.label, fact.label) == (False, False)


def test_a_source_stating_both_hops_is_enough_alone():
    [e] = singles([BOTH], question(sources=("s4", "s4")))
    assert e.label is True


def test_a_source_with_both_sentences_that_is_not_the_one_needed_is_not_enough():
    # Ground truth labels: the chain stands on s2 and s1, whatever s4 repeats.
    [e] = singles([BOTH])
    assert e.label is False


def test_a_chain_no_source_answers_is_never_enough_alone():
    assert [e.label for e in singles([LINK, FACT], question(answerable=False))] == [False, False]


def test_one_hop_questions_and_comparisons_give_none():
    assert singles([FACT], question(text="In what year was Varnelle founded?", hops=1)) == []
    compare = "Of Varnelle or Brask, which was founded earlier?"
    assert singles([FACT], question(text=compare)) == []


def test_a_source_read_twice_for_a_question_is_kept_once():
    q = question()
    first = Example("w1", "q1", "train", CHAIN, (LINK,), False)
    after_dig = Example("w1", "q1", "train", CHAIN, (LINK, FACT), True)
    found = list(single_examples([first, after_dig], {("w1", "q1"): q}, BRIDGES))
    assert [e.excerpts for e in found] == [(LINK,), (FACT,)]


def test_counterfactual_copies_and_narrow_examples_are_left_alone():
    assert singles([LINK, FACT], qid="q1#cf1") == []
    assert singles([LINK, FACT], qid="q1#narrow") == []


def test_single_examples_are_a_round_of_their_own_and_leave_the_other_draws_alone():
    plain = [Example("w1", f"q{i}", "train", CHAIN, (LINK, FACT), i % 2 == 0) for i in range(8)]
    single = [
        Example("w1", f"q{i}#single", "train", CHAIN, (BOTH if i < 2 else LINK,), i < 2)
        for i in range(8)
    ]
    assert set(rounds(plain + single)[8:]) == {4}
    kept = balance(plain + single, seed=1)
    assert [e for e in kept if "#" not in e.question_id] == balance(plain, seed=1)
    alone = [e for e in kept if e.question_id.endswith("#single")]
    assert sorted(e.label for e in alone) == [False, False, True, True]


# Joined examples: two sources read for a chain, given as one.

OTHER = Hit("s3", "Ledger", "Varnelle has 5210 inhabitants. Dorn was founded in 1500.", 0.8)


def joined(excerpts, q=None, qid="q1", same_fact=()):
    q = q or question()
    read = [Example("w1", qid, "train", q["text"], tuple(excerpts), True)]
    return list(joined_examples(read, {("w1", "q1"): q}, {("w1", "q1"): set(same_fact)}))


def parts(e):
    [hit] = e.excerpts
    return {b for b in (LINK.body, FACT.body, OTHER.body) if b in hit.body}


def test_both_hops_joined_are_enough_and_either_with_another_source_is_not():
    found = joined([LINK, FACT, OTHER])
    assert {e.question_id for e in found} == {"q1#joined"}
    assert [(parts(e), e.label) for e in found] == [
        ({LINK.body, FACT.body}, True),
        ({LINK.body, OTHER.body}, False),
        ({OTHER.body, FACT.body}, False),
    ]


def test_a_joined_source_is_one_source_holding_both_bodies_whole():
    yes = joined([LINK, FACT, OTHER])[0]
    [hit] = yes.excerpts
    assert hit.body in (f"{LINK.body} {FACT.body}", f"{FACT.body} {LINK.body}")
    first = LINK if hit.body.startswith(LINK.body) else FACT
    assert (hit.source_id, hit.title, hit.reliability) == (
        first.source_id, first.title, first.reliability,
    )  # fmt: skip


def test_the_order_of_the_two_bodies_varies_and_is_reproducible():
    def first(i):
        q = {**question(), "question_id": f"q{i}"}
        read = [Example("w1", f"q{i}", "train", CHAIN, (LINK, FACT, OTHER), True)]
        return [e.excerpts[0].body for e in joined_examples(read, {("w1", f"q{i}"): q}, {})]

    bodies = [first(i) for i in range(20)]
    # Each of the three pairs comes in both orders: a fixed place for the
    # other source would tell a "no" by position.
    assert [len(set(pair)) for pair in zip(*bodies, strict=True)] == [2, 2, 2]
    assert bodies == [first(i) for i in range(20)]


def test_no_joined_example_without_both_hops_read_or_without_another_source():
    assert joined([LINK, OTHER]) == []
    assert joined([LINK, FACT]) == []


def test_another_source_that_says_the_answer_is_not_used():
    # A copy stating the same number would make a "no" that reads as a "yes".
    echo = Hit("s3", "Ledger", "Some say Varnelle dates from 1432.", 0.8)
    assert joined([LINK, FACT, echo]) == []


def test_joined_examples_once_per_question_and_none_for_other_shapes():
    q = question()
    twice = [Example("w1", "q1", "train", CHAIN, (LINK, FACT, OTHER), True)] * 2
    assert len(list(joined_examples(twice, {("w1", "q1"): q}, {}))) == 3
    assert joined([LINK, FACT, OTHER], question(answerable=False)) == []
    assert joined([LINK, FACT, OTHER], question(hops=1)) == []
    assert joined([LINK, FACT, OTHER], qid="q1#cf1") == []
    assert joined([BOTH, OTHER, FACT], question(sources=("s4", "s4"))) == []


def test_joined_examples_are_a_round_of_their_own():
    made = [Example("w1", f"q{i}#joined", "train", CHAIN, (LINK,), i < 3) for i in range(9)]
    single = [Example("w1", f"q{i}#single", "train", CHAIN, (LINK,), i < 1) for i in range(4)]
    assert rounds(made + single) == [5] * 9 + [4] * 4
    labels = [e.label for e in balance(made + single, seed=1) if e.question_id.endswith("#joined")]
    assert sorted(labels) == [False] * 3 + [True] * 3


def test_only_sources_that_carry_a_hop_are_judged_alone():
    # A source about the bridge may pass for the answer; one about neither
    # the subject nor the bridge would only fill the draw.
    stranger = Hit("s9", "Ledger", "Dorn was founded in 1500.", 0.8)
    about_bridge = Hit("s3", "Ledger", "Varnelle has 5210 inhabitants.", 0.8)
    assert [e.excerpts for e in singles([LINK, stranger, about_bridge])] == [
        (LINK,), (about_bridge,),
    ]  # fmt: skip
    unanswerable = singles([LINK, stranger, about_bridge], question(answerable=False))
    assert [e.excerpts for e in unanswerable] == [(LINK,), (about_bridge,)]


def test_the_other_source_is_a_hard_one_when_one_was_read():
    # Beside the link, a source stating the asked kind of fact of someone
    # else; beside the fact, one naming the subject.
    same_kind = Hit("s5", "Ledger", "Dorn was founded in 1500.", 0.8)
    of_subject = Hit("s6", "Notes", "Orlan Teste is a mason.", 0.8)
    plain = Hit("s7", "Notes", "Brask has 300 inhabitants.", 0.8)
    for extra in ([same_kind, of_subject, plain], [plain, of_subject, same_kind]):
        _, with_link, with_fact = joined([LINK, FACT, *extra], same_fact={"s1", "s5"})
        assert same_kind.body in with_link.excerpts[0].body
        assert of_subject.body in with_fact.excerpts[0].body
        assert (with_link.label, with_fact.label) == (False, False)


def test_no_joined_example_when_the_link_read_does_not_name_the_subject():
    cut = Hit("s2", "Notes", "He lives in Varnelle.", 0.7)
    assert joined([cut, FACT, OTHER]) == []


def test_the_sources_stating_the_asked_kind_of_fact_come_from_ground_truth():
    records = [
        {"type": "world", "facts": [
            {"id": "f1", "pred": "lives_in"}, {"id": "f2", "pred": "founded_in"},
            {"id": "f3", "pred": "founded_in"}, {"id": "f4", "pred": "population"},
        ]},
        {"type": "source", "source_id": "s1", "facts": ["f2"]},
        {"type": "source", "source_id": "s2", "facts": ["f1", "f4"]},
        {"type": "source", "source_id": "s5", "facts": ["f3"]},
        {"type": "question", "world_id": "w1", "question_id": "q1", "hops": 2,
         "answerable": True, "required_facts": ["f1", "f2"]},
        {"type": "question", "world_id": "w1", "question_id": "q2", "hops": 2,
         "answerable": False, "required_facts": []},
        {"type": "question", "world_id": "w1", "question_id": "q3", "hops": 1,
         "answerable": True, "required_facts": ["f4"]},
    ]  # fmt: skip
    assert stating_the_asked_fact(records) == {("w1", "q1"): {"s1", "s5"}}


def test_the_other_source_is_drawn_among_the_hard_ones():
    kinds = [Hit(f"s{n}", "Ledger", f"Dorn{n} was founded in 15{n}.", 0.8) for n in (5, 6)]

    def beside_link(i):
        q = {**question(), "question_id": f"q{i}"}
        read = [Example("w1", f"q{i}", "train", CHAIN, (LINK, FACT, *kinds), True)]
        made = list(joined_examples(read, {("w1", f"q{i}"): q}, {("w1", f"q{i}"): {"s5", "s6"}}))
        return next(k.source_id for k in kinds if k.body in made[1].excerpts[0].body)

    assert {beside_link(i) for i in range(20)} == {"s5", "s6"}
