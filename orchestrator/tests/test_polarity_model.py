"""The floor that knows "not" (docs/design-negation.md): a rule that reads
the seen denying forms, so a denial asked is answered from a denial stated
and from nothing else."""

import re
import shutil
import subprocess
from pathlib import Path

import pytest
from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.polarity import PolarityModel, denials, denied
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Exit, Framing

ROOT = Path(__file__).resolve().parents[2]
LIVES = Hit("s1", "Rolls", "Orlan Teste lives in Varnelle.", 0.9)
DENIES = Hit("s2", "Letters", "Still, Orlan Teste does not live in Brask.", 0.9)
OTHER = Hit("s3", "Notes", "Mira Solt has never settled in Varnelle.", 0.9)
ASKED = "In which city does Orlan Teste not live?"


def test_a_seen_question_on_a_denial_says_whose_link_and_which():
    assert denied(ASKED) == ("Orlan Teste", "lives_in")
    assert denied("Which guild has Mira Solt never joined?") == ("Mira Solt", "member_of")
    assert denied("I wonder: in which city does Orlan Teste not live?") == denied(ASKED)


@pytest.mark.parametrize(
    "question",
    ["In which city does Orlan Teste live?",  # a plain question
     "Which city does Orlan Teste not live in?",  # ood's own form
     "Which city is not the home of Orlan Teste?",  # val's own form
     "In which city does the guild of Orlan Teste not live?"],  # no name
)  # fmt: skip
def test_any_other_question_is_none_of_its(question):
    assert denied(question) is None


def test_a_seen_denial_is_read_past_its_opener_and_a_plain_sentence_is_not_one():
    assert denials(DENIES.body) == [("Orlan Teste", "lives_in", "Brask")]
    assert denials(OTHER.body) == [("Mira Solt", "lives_in", "Varnelle")]
    assert denials(LIVES.body) == []
    assert denials("The home of Orlan Teste is not Brask.") == []  # ood's own form


def outcome(question, *read):
    model, framing = PolarityModel(), Framing(question)
    verdict = model.evaluate(framing, read)
    if not verdict.enough:
        return verdict.exit
    assert model.confront(framing, read).exit is None
    said = model.conclude(framing, read, model.confront(framing, read))
    return said.answer, said.cited


def test_a_denial_asked_is_answered_by_the_sentence_that_denies_it():
    assert outcome(ASKED, LIVES, DENIES, OTHER) == ("Brask", ("s2",))
    assert outcome(ASKED, DENIES) == ("Brask", ("s2",))


def test_of_two_denials_read_the_first_answers():
    # A world denies one thing of a link today; were a second sentence to
    # deny another, the floor weighs nothing and takes them in reading order.
    also = Hit("s4", "Rolls", "Orlan Teste does not live in Varnelle.", 0.9)
    assert outcome(ASKED, DENIES, also) == ("Brask", ("s2",))
    assert outcome(ASKED, also, DENIES) == ("Varnelle", ("s4",))


def test_a_denial_asked_with_only_the_plain_fact_or_another_s_denial_is_not_found():
    assert outcome(ASKED, LIVES) == Exit.NOT_FOUND
    assert outcome(ASKED, LIVES, OTHER) == Exit.NOT_FOUND
    assert outcome("Which guild has Orlan Teste never joined?", DENIES) == Exit.NOT_FOUND


def test_a_plain_question_is_answered_as_before_whatever_denial_is_beside():
    plain = "In which city does Orlan Teste live?"
    assert outcome(plain, DENIES, LIVES) == ("Varnelle", ("s1",))
    assert outcome(plain, DENIES) == Exit.NOT_FOUND


@pytest.fixture(scope="module")
def corpus(tmp_path_factory) -> dict[str, list[dict]]:
    assert shutil.which("cargo"), "cargo not installed: the check needs worldgen"
    out = tmp_path_factory.mktemp("denying")
    subprocess.run(
        ["cargo", "run", "-q", "-p", "docta-worldgen", "--", "--seed", "7", "--worlds", "120"]
        + ["--out", str(out), "--split-ratio", "0.4,0.1,0.1,0.4"]
        + ["--negation-weight", "0.75", "--opener-weight", "0.5"]
        + ["--question-form-weight", "0.5"],
        cwd=ROOT,
        check=True,
    )
    splits = ("train", "val", "test", "ood")
    return {s: [r for _, r in read_records(out / f"{s}.jsonl")] for s in splits}


def stated(world: dict, fact_ids: list[str]) -> list[tuple[str, str, str]]:
    names = {e["id"]: e["name"] for e in world["entities"]}
    facts = {f["id"]: f for f in world["facts"]}
    return sorted(
        (names[f["subj"]], f["pred"], names[f["obj"]])
        for f in (facts[i] for i in fact_ids)
        if f["negated"]
    )


def test_every_seen_denial_reads_back_to_exactly_its_fact(corpus):
    met = 0
    for split in ("train", "test"):
        worlds = {r["world_id"]: r for r in corpus[split] if r["type"] == "world"}
        for r in (r for r in corpus[split] if r["type"] == "source"):
            wanted = stated(worlds[r["world_id"]], r["facts"])
            assert sorted(denials(r["text"])) == wanted, r["text"]
            met += len(wanted)
    assert met > 100


def test_every_seen_question_on_a_denial_is_understood_and_no_held_one(corpus):
    def asked(split):
        said = re.compile(r"\b(?:not|never)\b")
        return [
            r["text"] for r in corpus[split] if r["type"] == "question" and said.search(r["text"])
        ]

    seen = asked("train") + asked("test")
    assert len(seen) > 50 and all(denied(q) is not None for q in seen)
    for split in ("val", "ood"):
        held = asked(split)
        assert held and all(denied(q) is None for q in held), split
