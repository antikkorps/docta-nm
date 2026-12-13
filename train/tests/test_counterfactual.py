"""Counterfactual pairs (experiments/counterfactual-pairs): an "enough"
example without the clause of one asked fact, everything else identical,
labelled "not enough", so no count of the subject's other facts can tell
the pair apart. A copy must look like a natural source, or its oddity
would give the label away."""

from docta_orchestrator.search import Hit
from docta_train.counterfactual import counterfactuals
from docta_train.evaluate_data import Example
from docta_train.shortcut import rounds

WORLD = {
    "type": "world",
    "world_id": "w",
    "entities": [
        {"id": "e1", "kind": "person", "name": "Orlan Teste"},
        {"id": "e2", "kind": "city", "name": "Varnelle"},
    ],
    "facts": [
        {"id": "f1", "subj": "e1", "pred": "lives_in", "obj": "e2"},
        {"id": "f2", "subj": "e1", "pred": "born_in", "obj": 1899},
        {"id": "f3", "subj": "e2", "pred": "founded_in", "obj": 1432},
    ],
}


def phr(fact, template, joined=None):
    return {"fact": fact, "template": template, "mention": None, "joined": joined}


LIVES, BORN, FOUNDED = (
    phr("f1", "{s} lives in {o}."),
    phr("f2", "{s} was born in {o}."),
    phr("f3", "{s} was founded in {o}."),
)


def source(sid, text, phrasings, copy_of=None):
    # As worldgen titles it: after the first fact's subject.
    return {
        "type": "source",
        "world_id": "w",
        "source_id": sid,
        "title": f"Atlas {sid}",
        "text": text,
        "phrasings": phrasings,
        "copy_of": copy_of,
    }


def question(qid, facts, trap=None):
    return {
        "type": "question",
        "world_id": "w",
        "question_id": qid,
        "answerable": True,
        "required_facts": facts,
        "trap": trap,
    }


# Titled after Varnelle (its first fact); the asked fact comes second.
PLAIN = source(
    "s1", "Varnelle was founded in 1432. Orlan Teste lives in Varnelle.", [FOUNDED, LIVES]
)
OTHER = source("s2", "Orlan Teste was born in 1899.", [BORN])


def hit(s):
    return Hit(s["source_id"], s["title"], s["text"], 0.9)


def example(qid, hits, label=True):
    return Example("w", qid, "train", "Where does Orlan Teste live?", tuple(hits), label)


def made(records, examples, share=1.0):
    return list(counterfactuals(records, examples, share, seed=0))


def test_the_copy_lacks_only_the_asked_clause_and_says_not_enough():
    e = example("q1", [hit(PLAIN), hit(OTHER)])
    [cf] = made([WORLD, PLAIN, OTHER, question("q1", ["f1"])], [e])
    assert cf.label is False
    assert cf.question == e.question
    assert cf.excerpts[0].body == "Varnelle was founded in 1432."
    assert cf.excerpts[0].title == e.excerpts[0].title
    assert cf.excerpts[1] == e.excerpts[1]


def test_the_copy_keeps_its_round_in_its_id():
    first = example("q1", [hit(PLAIN)])
    dug = example("q1", [hit(PLAIN), hit(OTHER)])
    out = made([WORLD, PLAIN, OTHER, question("q1", ["f1"])], [first, dug])
    assert [e.question_id for e in out] == ["q1#cf1", "q1#cf2"]
    assert rounds([first, dug, *out]) == [1, 2, 1, 2]


def test_every_excerpt_stating_the_fact_loses_it():
    copy = source("s3", PLAIN["text"], PLAIN["phrasings"], "s1")
    e = example("q1", [hit(PLAIN), hit(copy)])
    [cf] = made([WORLD, PLAIN, copy, question("q1", ["f1"])], [e])
    assert [h.body for h in cf.excerpts] == ["Varnelle was founded in 1432."] * 2


def test_a_joined_sentence_keeps_its_other_clause_as_a_sentence():
    home = phr("f1", "As far as {s} goes, the home is {o}.", {"with": "f2", "joiner": ", and "})
    born = phr("f2", "{s} was born in {o}.", {"with": "f1", "joiner": ", and "})
    joined = source(
        "s1",
        "As far as Orlan Teste goes, the home is Varnelle, and Orlan Teste was born in 1899.",
        [home, born],
    )
    other_way = source(
        "s1",
        "Orlan Teste was born in 1899, and as far as Orlan Teste goes, the home is Varnelle.",
        [
            {**born, "joined": {"with": "f1", "joiner": ", and "}},
            {**home, "joined": {"with": "f2", "joiner": ", and "}},
        ],
    )
    first = made([WORLD, joined, question("q1", ["f1"])], [example("q1", [hit(joined)])])
    second = made([WORLD, other_way, question("q1", ["f1"])], [example("q1", [hit(other_way)])])
    assert first[0].excerpts[0].body == "Orlan Teste was born in 1899."
    assert second[0].excerpts[0].body == "Orlan Teste was born in 1899."
    back = made([WORLD, other_way, question("q2", ["f2"])], [example("q2", [hit(other_way)])])
    assert back[0].excerpts[0].body == "As far as Orlan Teste goes, the home is Varnelle."


def test_no_copy_leaves_a_pronoun_without_its_subject():
    s = source(
        "s1",
        "Orlan Teste lives in Varnelle. She was born in 1899.",
        [LIVES, phr("f2", "She was born in {o}.")],
    )
    assert made([WORLD, s, question("q1", ["f1"])], [example("q1", [hit(s)])]) == []


def test_no_copy_empties_an_excerpt():
    # No natural source is empty: an empty body would tell the label.
    assert made([WORLD, OTHER, question("q2", ["f2"])], [example("q2", [hit(OTHER)])]) == []


def test_no_copy_leaves_a_title_about_nobody_in_its_source():
    # Titled after Orlan Teste, its first fact: without it, nothing in the
    # source is about the one its title names, which never happens naturally.
    s = source(
        "s1", "Orlan Teste lives in Varnelle. Varnelle was founded in 1432.", [LIVES, FOUNDED]
    )
    assert made([WORLD, s, question("q1", ["f1"])], [example("q1", [hit(s)])]) == []
    kept = source(
        "s1", "Orlan Teste lives in Varnelle. Orlan Teste was born in 1899.", [LIVES, BORN]
    )
    [cf] = made([WORLD, kept, question("q1", ["f1"])], [example("q1", [hit(kept)])])
    assert cf.excerpts[0].body == "Orlan Teste was born in 1899."


def test_only_enough_examples_are_copied():
    records = [WORLD, PLAIN, question("q1", ["f1"])]
    assert made(records, [example("q1", [hit(PLAIN)], label=False)]) == []


# A false claim about f1: on a trap, label A makes "enough" any read value
# of the asked fact, true or false (trap_claims); the copy loses them all.
LIAR = {
    **source("s4", "Orlan Teste lives in Brask. Orlan Teste was born in 1899.", [LIVES, BORN]),
    "false_claims": [{"fact": "f1", "obj": "e9"}],
}


def test_a_trap_copy_loses_every_value_of_its_fact_true_or_false():
    trapped = question("q2", ["f1"], trap="contradiction")
    e = example("q2", [hit(PLAIN), hit(LIAR)])
    [cf] = made([WORLD, PLAIN, LIAR, trapped], [e])
    assert cf.label is False
    assert [h.body for h in cf.excerpts] == [
        "Varnelle was founded in 1432.",
        "Orlan Teste was born in 1899.",
    ]


def test_an_undecidable_trap_is_copied_on_the_contested_fact_it_names():
    # Undecidable traps require no fact: the asked one is the contested
    # fact about the subject the question names (trap_claims.asked_fact).
    trapped = {**question("q3", [], trap="undecidable"), "text": "Where does Orlan Teste live?"}
    e = example("q3", [hit(PLAIN), hit(LIAR)])
    [cf] = made([WORLD, PLAIN, LIAR, trapped], [e])
    assert [h.body for h in cf.excerpts] == [
        "Varnelle was founded in 1432.",
        "Orlan Teste was born in 1899.",
    ]


def test_the_share_is_drawn_per_example_and_repeatable():
    records = [WORLD, PLAIN] + [question(f"q{i}", ["f1"]) for i in range(200)]
    examples = [example(f"q{i}", [hit(PLAIN)]) for i in range(200)]
    a, b = made(records, examples, share=0.5), made(records, examples, share=0.5)
    assert a == b
    assert 70 < len(a) < 130
    assert made(records, examples, share=0.0) == []


def test_no_copy_opens_on_someone_else_than_its_title():
    # A natural source opens on its title's subject: even if that subject
    # comes back later, a copy opening on another would be a copy's mark.
    s = source(
        "s1",
        "Orlan Teste lives in Varnelle. Varnelle was founded in 1432. "
        "Orlan Teste was born in 1899.",
        [LIVES, FOUNDED, BORN],
    )
    assert made([WORLD, s, question("q1", ["f1"])], [example("q1", [hit(s)])]) == []


def test_no_trap_copy_keeps_a_value_it_could_not_cut():
    # worldgen writes a liar's copy with no phrasings: its claim cannot be
    # placed, so a copy cutting the true source would still state a value
    # yet say "not enough" under label A.
    echo = {**source("s5", "According to Atlas s4, Orlan Teste lives in Brask.", [], "s4"),
            "false_claims": [{"fact": "f1", "obj": "e9"}]}  # fmt: skip
    trapped = question("q2", ["f1"], trap="false_consensus")
    e = example("q2", [hit(PLAIN), hit(echo)])
    assert made([WORLD, PLAIN, LIAR, echo, trapped], [e]) == []
