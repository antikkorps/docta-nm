"""In training, a share of the excerpts' plain words can be read as unknown
(experiments/hidden-words): a core that pairs a question's phrase with a
sentence's has nothing to pair on a wording never met, and must then read by
the subject and what is asked."""

import random

from docta_orchestrator.search import Hit
from docta_train import fit_read as fitting
from docta_train.fit_read_args import parse_args
from docta_train.hidden_words import Hiding, hidden
from docta_train.words import FIXED, Vocab
from test_fit import TINY
from test_fit_read import examples

QUESTION = "In which city is Varnelle based?"
HITS = (
    Hit("s1", "Annals of Varnelle", "Varnelle is based in Brask. It was founded in 1432.", 0.9),
    Hit("s2", "Notes on Brask", "Brask counts 5200 people.", 0.8),
)
WORDS = [
    "in",
    "which",
    "city",
    "is",
    "based",
    "?",
    "annals",
    "of",
    "notes",
    "on",
    "it",
    "was",
    "founded",
    "counts",
    "people",
    "<day>",
    "<year>",
    "<asked>",
]


def vocab() -> Vocab:
    return Vocab((*FIXED, *WORDS))


def said(v: Vocab, ids: list[int]) -> list[str]:
    return [v.words[i] for i in ids]


def hide(share: float = 0.0, sentences: float = 0.0, seed: int = 0) -> tuple[list[str], list[str]]:
    v = vocab()
    ids = v.encode(QUESTION, HITS)
    hiding = Hiding.of(v, share, sentences)
    return said(v, ids), said(v, hidden(ids, hiding, random.Random(seed)))


def test_every_plain_word_of_a_body_can_be_hidden_and_nothing_else():
    before, after = hide(share=1.0)
    assert len(after) == len(before)
    body = False
    for was, now in zip(before, after, strict=True):
        body = True if was == "<body>" else False if was == "<src>" else body
        plain = body and was.isalpha()
        assert now == ("<unk>" if plain else was), (was, now)
    assert "<unk>" in after and "<unk>" not in before


def test_the_question_and_the_titles_are_left_as_written():
    before, after = hide(share=1.0)
    upto = before.index("<body>")
    assert after[:upto] == before[:upto]
    title = before.index("<src>", upto)
    assert after[title : title + 4] == before[title : title + 4]


def test_names_numbers_roles_and_marks_stay():
    _, after = hide(share=1.0)
    for token in ("<name_1>", "<name>", "<num>", "<stop>"):
        assert token in after, token


def test_a_share_hides_about_that_share_drawn_again_each_time():
    counts = []
    for seed in range(200):
        before, after = hide(share=0.2, seed=seed)
        counts.append(sum(a != b for a, b in zip(before, after, strict=True)))
    plain = sum(a != b for a, b in zip(*hide(share=1.0), strict=True))
    assert 0.15 < sum(counts) / (200 * plain) < 0.25
    assert len(set(counts)) > 1


def body_sentences(before: list[str], after: list[str]) -> list[set[bool]]:
    """Per sentence of a body, whether its plain words were hidden: {True},
    {False}, or both when only some were."""
    out, body = [], False
    for was, now in zip(before, after, strict=True):
        if was in ("<src>", "<body>", "<stop>"):
            body = was != "<src>" and (body or was == "<body>")
            out.append(set())
        elif body and was.isalpha():
            out[-1].add(now != was)
    return [s for s in out if s]


def test_a_sentence_is_hidden_whole_or_not_at_all():
    assert hide(sentences=1.0) == hide(share=1.0)
    fates = []
    for seed in range(400):
        sentences = body_sentences(*hide(sentences=0.25, seed=seed))
        assert len(sentences) == 3
        assert all(len(s) == 1 for s in sentences), seed
        fates += [next(iter(s)) for s in sentences]
    assert 0.20 < sum(fates) / len(fates) < 0.30


def test_the_word_pointed_at_is_never_hidden():
    v = vocab()
    ids = v.encode(QUESTION, HITS)
    plain = [at for at, i in enumerate(ids) if v.words[i] == "founded"]
    out = hidden(ids, Hiding.of(v, 1.0, 0.0), random.Random(0), keep=plain)
    assert [v.words[out[at]] for at in plain] == ["founded"]
    assert out.count(v.index["<unk>"]) == hide(share=1.0)[1].count("<unk>") - 1


def test_nothing_is_hidden_by_default_and_no_draw_is_made():
    v = vocab()
    ids = v.encode(QUESTION, HITS)
    rng = random.Random(3)
    state = rng.getstate()
    assert hidden(ids, Hiding.of(v, 0.0, 0.0), rng) is ids
    assert rng.getstate() == state


def test_the_options_are_read_from_the_command_line():
    args = parse_args(["--hide-words", "0.2", "--hide-sentences", "0.25"])
    assert (args.hide_words, args.hide_sentences) == (0.2, 0.25)
    assert (parse_args([]).hide_words, parse_args([]).hide_sentences) == (0.0, 0.0)


def fed(tmp_path, monkeypatch, **options) -> tuple[list, list]:
    """The token ids the core was given in training and in validation, over
    two epochs of a tiny run."""
    training, validating = [], []
    scored = fitting.scored

    def spy(model, items):
        (training if model.training else validating).append([ids for ids, _, _ in items])
        return scored(model, items)

    monkeypatch.setattr(fitting, "scored", spy)
    fitting.fit_read(examples("train", 64), examples("val", 16), tmp_path, TINY,
                     epochs=2, batch=64, lr=3e-3, seed=0, **options)  # fmt: skip
    return training, validating


def test_words_are_hidden_in_training_only_and_drawn_again_each_epoch(tmp_path, monkeypatch):
    plain_train, plain_val = fed(tmp_path / "a", monkeypatch)
    monkeypatch.undo()
    train, val = fed(tmp_path / "b", monkeypatch, hide=(0.3, 0.3))
    assert val == plain_val
    unk = FIXED.index("<unk>")
    # The tiny run's vocabulary knows few words: unknown ones are counted
    # against the same run with nothing hidden.
    unknown = [
        sum(ids.count(unk) for batch in run for ids in batch) for run in (plain_train, train)
    ]
    assert unknown[0] < unknown[1]
    # One batch holds the whole epoch: sorted, two epochs differ by what was hidden.
    assert sorted(plain_train[0]) == sorted(plain_train[1])
    assert sorted(train[0]) != sorted(train[1])
