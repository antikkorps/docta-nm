"""Question shape: the label must not be guessable without reading."""

import pytest
from docta_train.evaluate_data import Example
from docta_train.shortcut import balance, rounds, shape, shape_accuracy

CHAIN = "In what year was the city where Orlan Teste lives founded?"
RETRIEVE = "In what year was Varnelle founded?"


def example(i, question, label):
    return Example("w", f"q{i}", "train", question, (), label)


def test_shape_hides_names_and_numbers():
    assert shape(CHAIN) == "_ what year was the city where _ _ lives founded?"
    assert shape("Was Brask founded before 1432?") == "_ _ founded before #?"


def test_balance_keeps_as_many_enough_as_not_enough_per_shape():
    data = [example(i, CHAIN, i < 2) for i in range(6)]  # 2 enough, 4 not
    data += [example(10 + i, RETRIEVE, True) for i in range(3)]  # one label only
    kept = balance(data, seed=0)
    assert sorted(e.label for e in kept) == [False, False, True, True]
    assert all(e.question == CHAIN for e in kept)


def test_balance_is_deterministic_and_keeps_the_input_order():
    data = [example(i, CHAIN, i % 3 == 0) for i in range(30)]
    a, b = balance(data, seed=7), balance(data, seed=7)
    assert a == b
    ids = [int(e.question_id[1:]) for e in a]
    assert ids == sorted(ids)


def test_shape_accuracy_is_what_guessing_from_the_shape_alone_scores():
    train = [example(0, CHAIN, False), example(1, CHAIN, False), example(2, RETRIEVE, True)]
    val = [example(3, CHAIN, False), example(4, CHAIN, True), example(5, RETRIEVE, True)]
    assert shape_accuracy(train, val) == 2 / 3


def test_shape_accuracy_falls_back_to_the_overall_majority_on_unseen_shapes():
    train = [example(0, CHAIN, True), example(1, CHAIN, True), example(2, RETRIEVE, False)]
    val = [example(3, "Who is taller, Brask or Varnelle?", True)]
    assert shape_accuracy(train, val) == 1.0


def test_shape_accuracy_refuses_an_empty_split():
    with pytest.raises(ValueError, match="no example"):
        shape_accuracy([], [example(0, CHAIN, True)])
    with pytest.raises(ValueError, match="no example"):
        shape_accuracy([example(0, CHAIN, True)], [])


def test_balance_never_pairs_a_world_label_with_a_delex_one():
    # Sharing a shape, the two corpora would otherwise tie the label to
    # which corpus a question comes from.
    worlds = [example(i, RETRIEVE, True) for i in range(3)]
    delex = [Example("delex_bridges_train", f"d{i}", "train", RETRIEVE, (), False)
             for i in range(3)]  # fmt: skip
    assert balance(worlds + delex, seed=0) == []


def test_adding_delex_examples_leaves_the_worlds_sample_as_it_was():
    worlds = [example(i, CHAIN, i % 3 == 0) for i in range(30)]
    delex = [Example("delex_bridges_train", f"d{i}", "train", f"Is Kelda Bridge {i}?", (),
                     bool(i % 2)) for i in range(10)]  # fmt: skip
    alone = balance(worlds, seed=3)
    mixed = [e for e in balance(worlds + delex, seed=3) if not e.world_id.startswith("delex_")]
    assert mixed == alone


def test_balance_keeps_as_many_enough_as_not_enough_within_each_round():
    # A question's second example (the one after a dig) holds more
    # excerpts: were one label commoner among them, the excerpt count would
    # give it away.
    labels = {0: (False, True), 1: (False, True), 2: (False, True), 3: (True, False)}
    data = [example(i, CHAIN, first) for i, (first, _) in labels.items()]
    data += [example(i, CHAIN, second) for i, (_, second) in labels.items()]
    kept = balance(data, seed=0)
    # Rounds as written: once balanced, a 2nd example may have lost its 1st.
    round_of = {id(e): r for e, r in zip(data, rounds(data), strict=True)}
    by_round = [(round_of[id(e)], e) for e in kept]
    assert sorted(e.label for r, e in by_round if r == 1) == [False, True]
    assert sorted(e.label for r, e in by_round if r == 2) == [False, True]


def test_balance_keeps_a_counterfactual_copy_with_its_original():
    # A copy teaches only beside its original (experiments/joined-pairs):
    # sampling the majority label down must not split a pair. Here "enough"
    # is the majority, so originals are drawn: each kept copy keeps its own.
    data = [example(i, CHAIN, True) for i in range(10)]
    data += [Example("w", f"q{i}#cf1", "train", CHAIN, (), False) for i in range(3)]
    data += [example(20 + i, CHAIN, False) for i in range(2)]
    for seed in range(20):
        kept = {e.question_id for e in balance(data, seed)}
        assert sorted(e.label for e in balance(data, seed)) == [False] * 5 + [True] * 5
        assert all(c.split("#")[0] in kept for c in kept if "#cf" in c)


def test_balance_keeps_pairs_whole_when_copies_are_sampled_down():
    data = [example(i, CHAIN, True) for i in range(4)]
    data += [Example("w", f"q{i}#cf1", "train", CHAIN, (), False) for i in range(4)]
    data += [example(20 + i, CHAIN, False) for i in range(6)]
    for seed in range(20):
        kept = balance(data, seed)
        ids = {e.question_id for e in kept}
        assert sorted(e.label for e in kept) == [False] * 4 + [True] * 4
        assert all(c.split("#")[0] in ids for c in ids if "#cf" in c)


def test_balance_without_copies_draws_as_it_always_did():
    # The sample of groups without copies must not move (joined-cf and
    # every earlier arm were trained on it): enough drawn first, then not.
    import random

    data = [example(i, CHAIN, i % 3 == 0) for i in range(30)]
    yes = [i for i, e in enumerate(data) if e.label]
    no = [i for i, e in enumerate(data) if not e.label]
    rng = random.Random(f"5:worlds:{shape(CHAIN)}:1")
    want = sorted(rng.sample(yes, len(yes)) + rng.sample(no, len(yes)))
    assert balance(data, 5) == [data[i] for i in want]
