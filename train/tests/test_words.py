"""Word tokens: the templates' vocabulary from train, names as their rank in the question."""

import pytest
from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.words import MAX_NAMES, Vocab, names

S1 = Hit("s1", "Chronicle of Varnelle", "Varnelle was founded in 1432.", 0.9)


def example(world, question, *hits):
    return Example(world, "q", "train", question, hits, True)


def vocab(min_worlds=2):
    """Template words in two worlds; each name in one world only."""
    return Vocab.build(
        [
            example("w1", "In what year was Varnelle founded?", S1),
            example("w2", "In what year was Brask founded?",
                    Hit("s2", "Chronicle of Brask", "Brask was founded in 1610.", 0.5)),
        ],
        min_worlds,
    )  # fmt: skip


def test_names_are_the_capitalised_words_after_the_opening_one():
    question = "  In what year was the city where Orlan Teste lives founded?"
    assert names(question) == ["Orlan", "Teste"]


def test_vocabulary_keeps_words_seen_in_enough_worlds_lowercased():
    words = vocab().words
    assert {"in", "what", "chronicle", "founded", "?", "<stop>"} <= set(words)
    assert "varnelle" not in words and "brask" not in words


def test_question_then_each_excerpt_as_word_tokens():
    v = vocab()
    tokens = v.tokens("In what year was Varnelle founded?", [S1])
    assert tokens == [
        "<cls>", "in", "what", "year", "was", "<name_1>", "founded", "?",
        "<src>", "chronicle", "of", "<name_1>",
        "<body>", "<name_1>", "was", "founded", "in", "<num>", "<stop>",
    ]  # fmt: skip
    assert v.encode("In what year was Varnelle founded?", [S1]) == [v.index[t] for t in tokens]


def test_other_names_and_unseen_words_get_their_own_tokens():
    hit = Hit("s3", "Chronicle", "Brask trades amber with Varnelle.", 0.5)
    assert vocab().tokens("Where is Brask?", [hit])[-7:] == [
        "<body>", "<name_1>", "<unk>", "<unk>", "<unk>", "<name>", "<stop>",
    ]  # fmt: skip


def test_names_past_the_cap_share_the_last_rank():
    tokens = vocab().tokens("Is Ana Bo Cel Dun Eve here?", [])
    assert MAX_NAMES == 4
    assert [t for t in tokens if t.startswith("<name_")] == [f"<name_{k}>" for k in (1, 2, 3, 4, 4)]


def test_vocabulary_is_deterministic_and_round_trips():
    assert vocab().words == vocab().words
    assert Vocab(vocab().words).index == vocab().index


def test_question_words_count_even_without_excerpts():
    seen = Vocab.build([example("w1", "Who knows?"), example("w2", "Who knows?")], 2).words
    assert {"who", "knows"} <= set(seen)


def test_a_vocabulary_without_the_special_tokens_is_refused():
    with pytest.raises(ValueError, match="special tokens"):
        Vocab(("<pad>", "<cls>", "the"))


def test_an_unseen_opening_word_is_no_name():
    # ood opens questions with words train never saw ("When", "Between"):
    # they must not read as names.
    hit = Hit("s", "Chronicle of Varnelle", "Varnelle was founded in 1432.", 0.5)
    tokens = vocab().tokens("When was Brask founded?", [hit])
    assert tokens[:3] == ["<cls>", "<unk>", "was"]
    assert tokens.count("<name>") == 2  # Varnelle, in the title and the body


def test_delexicalised_words_count_by_article_not_by_world():
    # Three delex worlds hold thousands of articles: a word of real English
    # is kept when 2 of its articles hold it, as a template word in 2 worlds.
    hits = [Hit(f"Q{i}:0", "T", "The bridge spans a river.", 0.7) for i in (1, 2)]
    v = Vocab.build([example("delex_bridges_train", "What does it cross?", *hits)], 2)
    assert {"bridge", "spans", "river"} <= set(v.words)
    one = Vocab.build([example("delex_bridges_train", "What?", hits[0])], 2)
    assert "bridge" not in one.words


def ranked(v, question, *hits):
    return [t for t in v.tokens(question, list(hits)) if t.startswith("<name")]


def test_with_name_runs_a_whole_name_takes_one_rank_and_lends_it_to_its_words():
    # One entity, one rank, as a city already has; a word of the name seen
    # alone in an excerpt ("Everest" after "Mount Everest") keeps that rank.
    v = Vocab(vocab().words, name_runs=True)
    hit = Hit("s4", "Chronicle", "Teste lives in Varnelle.", 0.5)
    assert ranked(v, "Is Orlan Teste taller than Ana Lo?", hit) == [
        "<name_1>", "<name_1>", "<name_2>", "<name_2>", "<name_1>", "<name>",
    ]  # fmt: skip


def test_with_name_runs_a_word_two_names_share_tells_them_apart_no_more():
    v = Vocab(vocab().words, name_runs=True)
    assert ranked(v, "Which opened earlier, Kelda Bridge or Rosta Bridge?") == [
        "<name_1>", "<name>", "<name_2>", "<name>",
    ]  # fmt: skip


def test_without_name_runs_each_word_keeps_its_own_rank():
    assert ranked(vocab(), "Is Orlan Teste taller than Ana Lo?") == [
        "<name_1>", "<name_2>", "<name_3>", "<name_4>",
    ]  # fmt: skip


def test_with_name_runs_names_past_the_cap_share_the_last_rank():
    v = Vocab(vocab().words, name_runs=True)
    assert ranked(v, "Is Ana Lo, Bo Cel, Dun, Eve Fa or Gil here?") == [
        "<name_1>", "<name_1>", "<name_2>", "<name_2>", "<name_3>",
        "<name_4>", "<name_4>", "<name_4>",
    ]  # fmt: skip


def seen_questions():
    """Every seen question wording, filled with names: one-hop, chains and
    comparisons, whose wordings may open on a name (#105)."""
    from docta_orchestrator.models.templates import CHAIN_LINKS, COMPARISON_WORDINGS, QUESTIONS

    one = [t for ts in QUESTIONS.values() for t in ts]
    links = [w for ws in CHAIN_LINKS.values() for w in ws]
    chains = [t.replace("{s}", link) for t in one if "{s}" in t for link in links]
    two = [w for ws in COMPARISON_WORDINGS.values() for w in ws]
    return one + chains + two


def fill(template, person, city):
    return template.replace("{s}", person).replace("{o}", city)


def seen_vocab(name_runs):
    """Every seen wording's words, from two worlds whose names differ."""
    built = Vocab.build(
        [example(w, fill(t, p, c))
         for w, p, c in (("w1", "Ana Lo", "Brask"), ("w2", "Bo Cel", "Kelda"))
         for t in seen_questions()],
        2,
    )  # fmt: skip
    return Vocab(built.words, name_runs=name_runs)


@pytest.mark.parametrize("name_runs", [True, False])
def test_every_name_of_every_seen_wording_takes_a_rank(name_runs):
    # The opening word was taken for a question word: a wording that opens on
    # a name hid that name as <unk> and shifted the other one to rank 1.
    v = seen_vocab(name_runs)
    hit = Hit("s", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.5)
    for question in (fill(t, "Orlan Teste", "Varnelle") for t in seen_questions()):
        tokens = v.tokens(question, [hit])
        tokens = tokens[: tokens.index("<src>")]
        named = [t for t in tokens if t.startswith("<name")]
        assert "<unk>" not in tokens, question
        expected = ["<name_1>"] * 2 if name_runs else ["<name_1>", "<name_2>"]
        if "Varnelle" in question:
            expected += ["<name_2>"] if name_runs else ["<name_3>"]
        assert named == expected, question


def test_a_question_opening_on_a_name_reads_as_one_opening_after_a_word():
    v = Vocab(vocab().words, name_runs=True)
    hit = Hit("s", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.5)
    assert ranked(v, "Orlan Teste or Varnelle: who?", hit) == ranked(
        v, "Of Orlan Teste or Varnelle, who?", hit
    )


def test_an_unseen_opening_word_shifts_no_rank():
    # ood's "When" is in no excerpt: it stays <unk>, and Brask keeps rank 1.
    hit = Hit("s", "Chronicle of Brask", "Brask was founded in 1432.", 0.5)
    for runs in (True, False):
        tokens = Vocab(vocab().words, name_runs=runs).tokens("When was Brask founded?", [hit])
        assert tokens[:4] == ["<cls>", "<unk>", "was", "<name_1>"]
