"""A question said in a seen form is read by the rules as the question it
is said around; a form held for val or ood is not read at all, so a rule
passes neither for free (docs/design-question-grammar.md)."""

import shutil
import subprocess
from pathlib import Path

import pytest
from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.decompose import split_chain
from docta_orchestrator.models.keyword import asked_kind, capitalised_words, compared
from docta_orchestrator.models.question_forms import bare, form, said
from docta_orchestrator.models.rule_evaluate import needs
from test_rule_templates import reached

ROOT = Path(__file__).resolve().parents[2]
WEIGHTS = ("--question-weight", "--comparison-weight", "--question-form-weight")


@pytest.fixture(scope="module")
def corpus(tmp_path_factory) -> dict[str, list[dict]]:
    assert shutil.which("cargo"), "cargo not installed: the check needs worldgen"
    out = tmp_path_factory.mktemp("formed")
    subprocess.run(
        ["cargo", "run", "-q", "-p", "docta-worldgen", "--", "--seed", "7", "--worlds", "80"]
        + ["--out", str(out), "--split-ratio", "0.4,0.1,0.1,0.4", "--trap-ratio", "0"]
        + [arg for weight in WEIGHTS for arg in (weight, "0.5")],
        cwd=ROOT,
        check=True,
    )
    return {
        split: [r for _, r in read_records(out / f"{split}.jsonl")]
        for split in ("train", "val", "test", "ood")
    }


def questions(corpus, split: str) -> list[dict]:
    return [r for r in corpus[split] if r["type"] == "question"]


def test_a_seen_form_is_read_off_and_the_question_keeps_its_capital():
    asked = "How many inhabitants does Varnelle have?"
    assert bare("I wonder: how many inhabitants does Varnelle have?") == asked
    assert bare("How many inhabitants does Varnelle have, please?") == asked
    assert bare("My question: how many inhabitants does Varnelle have, kindly?") == asked
    assert bare(asked) == asked
    named = "Varnelle or Brask: which lies higher?"
    assert bare("Question: Varnelle or Brask: which lies higher?") == named


def test_the_option_after_the_mark_stays():
    said = "Tell me which lies higher: Varnelle or Brask, please? Brask"
    assert bare(said) == "Tell me which lies higher: Varnelle or Brask? Brask"


def test_a_template_is_said_in_a_form_as_worldgen_says_it():
    asked = "How many inhabitants does {s} have?"
    assert said(asked, ("", "?")) == asked
    assert said(asked, ("I wonder: ", ", please?")) == (
        "I wonder: how many inhabitants does {s} have, please?"
    )
    assert said("{s} has how many inhabitants?", ("Question: ", "?")) == (
        "Question: {s} has how many inhabitants?"
    )
    wondered = "I wonder whether {s} or {o} lies higher: which one?"
    assert said(wondered, ("Question: ", "?")) == "Question: " + wondered


def test_the_form_of_a_question_is_read_with_an_option_after_the_mark():
    assert form("Question: Varnelle or Brask: which lies higher, kindly? Brask") == (
        "Question: ",
        ", kindly?",
    )
    assert form("I wonder whether Varnelle or Brask lies higher: which one? Brask") == ("", "?")


def test_a_held_form_is_not_read_off():
    """`bare` leaves val's and ood's own forms where they are. `needs` then
    knows no question whose clause has words at both ends; around a clause
    ending on a name the loose match would take the form into the name, which
    no split writes: val and ood say their own clauses only (the corpus test
    below), and worldgen checks no held form holds a seen one."""
    for text in (
        "Please, my question: how many inhabitants does Varnelle have?",
        "How many inhabitants does Varnelle have, I am curious?",
        "I am asking you: how many inhabitants does Varnelle have?",
        "How many inhabitants does Varnelle have, answer me?",
    ):
        assert bare(text) == text
        assert needs(text) is None


def test_every_formed_seen_question_needs_exactly_its_facts(corpus):
    formed = 0
    for split in ("train", "test"):
        worlds = {r["world_id"]: r for r in corpus[split] if r["type"] == "world"}
        for q in questions(corpus, split):
            found = needs(q["text"])
            assert found is not None, q["text"]
            formed += bare(q["text"]) != q["text"]
            if q["answerable"]:
                wanted = [f for n in found for f in reached(worlds[q["world_id"]], n)]
                assert sorted(wanted) == sorted(q["required_facts"]), q["text"]
    assert formed > 150


def test_no_question_of_val_or_ood_is_understood_in_any_form(corpus):
    for split in ("val", "ood"):
        held = questions(corpus, split)
        assert held and all(needs(q["text"]) is None for q in held), split


def test_a_formed_comparison_names_its_two_options_and_no_form_word(corpus):
    checked = 0
    for q in questions(corpus, "train"):
        if q["primitive"] == "compare" or (q["hops"] == 1 and " or " in q["text"]):
            names = compared(q["text"])
            assert names and all(n in bare(q["text"]) for n in names), q["text"]
            checked += 1
        for word in capitalised_words(q["text"]):
            assert word in bare(q["text"]), (word, q["text"])
    assert checked > 60


def test_a_form_changes_neither_the_kind_asked_nor_the_chain_read(corpus):
    """The loop's other readers of a question take it as said, form
    included: what they read must be what the bare question gives."""
    formed = [q["text"] for q in questions(corpus, "train") if bare(q["text"]) != q["text"]]
    assert len(formed) > 100
    for text in formed:
        assert asked_kind(text) == asked_kind(bare(text)), text
        chain, asked = split_chain(text), split_chain(bare(text))
        assert (chain is None) == (asked is None), text
        if chain and asked:
            # The second hop is asked in the form the question was text in.
            assert (chain.link, chain.subject) == (asked.link, asked.subject), text
            assert bare(chain.outer) == asked.outer, text
