"""The rules on seen plain wording, on a corpus that denies
(docs/design-negation.md): a denial states no plain fact, and a question on
a denial is no plain question."""

import re
import shutil
import subprocess
from pathlib import Path

import pytest
from docta_orchestrator.jsonl import read_records
from docta_orchestrator.models.rule_evaluate import needs, read_body

ROOT = Path(__file__).resolve().parents[2]
DENIES = re.compile(r"\b(?:not|never)\b")


@pytest.fixture(scope="module")
def corpus(tmp_path_factory) -> list[dict]:
    assert shutil.which("cargo"), "cargo not installed: the check needs worldgen"
    out = tmp_path_factory.mktemp("denying")
    subprocess.run(
        ["cargo", "run", "-q", "-p", "docta-worldgen", "--", "--seed", "7", "--worlds", "60"]
        + ["--out", str(out), "--split-ratio", "1,0,0,0"]
        + ["--trap-ratio", "0", "--negation-weight", "0.5"],
        cwd=ROOT,
        check=True,
    )
    return [r for _, r in read_records(out / "train.jsonl")]


def plain(world: dict, fact_ids: list[str]) -> list[tuple[str, str, str]]:
    names = {e["id"]: e["name"] for e in world["entities"]}
    facts = {f["id"]: f for f in world["facts"]}
    return sorted(
        (names[f["subj"]], f["pred"], names.get(f["obj"], str(f["obj"])))
        for f in (facts[i] for i in fact_ids)
        if not f["negated"]
    )


def test_a_source_reads_back_to_its_plain_facts_and_a_denial_to_none(corpus):
    worlds = {r["world_id"]: r for r in corpus if r["type"] == "world"}
    negated = {(w, f["id"]) for w, r in worlds.items() for f in r["facts"] if f["negated"]}
    denying = 0
    for r in corpus:
        if r["type"] == "source":
            read = sorted(t for stated in read_body(r["text"]) for t in stated)
            assert read == plain(worlds[r["world_id"]], r["facts"]), r["text"]
            # By the fact, not the word: a mention says "not to be confused with".
            denying += any((r["world_id"], f) in negated for f in r["facts"])
    assert denying > 50


def test_a_question_on_a_denial_is_not_read_as_a_plain_one(corpus):
    asked = [r["text"] for r in corpus if r["type"] == "question" and DENIES.search(r["text"])]
    assert len(asked) > 20
    assert [q for q in asked if needs(q) is not None] == []


def test_a_name_of_real_text_is_still_a_subject():
    for name in ("Concord, New Hampshire", "Guido van Rossum"):
        assert needs(f"In what year was {name} founded?") == [(name, ("founded_in",))]
