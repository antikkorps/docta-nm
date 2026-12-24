"""The Sourcier store as a search: the program is played by a script that
prints what it was asked, so no test needs the real one."""

import json
import stat
import subprocess
import sys
from pathlib import Path

import pytest
from docta_orchestrator import sourcier
from docta_orchestrator.search import Hit
from docta_orchestrator.sourcier import Store, known

HIT = {
    "schema": "sourcier-find-v2", "type": "hit", "rank": 1, "score": 5, "also": 0,
    "url": "file:w/s8.html", "title": "Atlas of Varnelle", "retrieved_at": 0,
    "page_sha256": "ab" * 32, "start": 0, "end": 26, "preformatted": False,
    "text": "Varnelle was founded in 1432.",
}  # fmt: skip


def program(tmp_path: Path, lines: list[dict], code: int = 0) -> Path:
    """A stand-in that records its arguments and prints `lines`."""
    script = tmp_path / "sourcier"
    # Written as the program writes: UTF-8, nothing escaped but what JSON must.
    out = "\n".join(json.dumps(line, ensure_ascii=False) for line in lines) + "\n"
    script.write_text(
        f"#!{sys.executable}\nimport json, sys\n"
        f"open({str(tmp_path / 'asked.json')!r}, 'w').write(json.dumps(sys.argv[1:]))\n"
        f"sys.stderr.write('sourcier: it failed.\\n' if {code} else '')\n"
        f"sys.stdout.buffer.write({out!r}.encode())\nsys.exit({code})\n"
    )
    script.chmod(script.stat().st_mode | stat.S_IXUSR)
    return script


def test_a_hit_is_a_passage_with_its_address(tmp_path):
    search = {"type": "search", "hits": 1}
    store = Store(program(tmp_path, [search, HIT]), tmp_path / "store")
    assert store.search("When was Varnelle founded?", 3) == [
        Hit("file:w/s8.html", "Atlas of Varnelle", "Varnelle was founded in 1432.", 0.7)
    ]
    asked = json.loads((tmp_path / "asked.json").read_text())
    assert asked[:1] == ["find"] and asked[-2:] == ["--", "When was Varnelle founded?"]
    assert asked[asked.index("--hits") + 1] == "3"
    assert asked[asked.index("--store") + 1] == str(tmp_path / "store")


def test_what_the_store_s_filler_says_of_a_page_names_and_weighs_it(tmp_path):
    (tmp_path / "store").mkdir()
    table = {"file:w/s8.html": {"id": "s8", "reliability": 0.25}}
    (tmp_path / "store" / "sources.json").write_text(json.dumps(table))
    other = HIT | {"url": "file:w/s9.html", "text": "Another."}
    store = Store(
        program(tmp_path, [{"type": "search"}, HIT, other]),
        tmp_path / "store",
        known=known(tmp_path / "store"),
    )
    assert [(h.source_id, h.reliability) for h in store.search("Varnelle")] == [
        ("s8", 0.25),
        ("file:w/s9.html", 0.7),
    ]


def test_a_question_cannot_be_read_as_an_option(tmp_path):
    store = Store(program(tmp_path, [{"type": "search"}]), tmp_path / "store")
    assert store.search("--from https://evil.test/ founded") == []
    asked = json.loads((tmp_path / "asked.json").read_text())
    assert asked[-2:] == ["--", "--from https://evil.test/ founded"]
    assert "--from" not in asked[:-1]


def test_a_question_with_no_word_asks_nothing(tmp_path):
    store = Store(program(tmp_path, [{"type": "search"}]), tmp_path / "store")
    assert store.search("?! …") == []
    assert not (tmp_path / "asked.json").exists()


def test_a_program_that_fails_is_an_error_not_an_empty_answer(tmp_path):
    store = Store(program(tmp_path, [], code=3), tmp_path / "store")
    with pytest.raises(sourcier.Unanswered, match="sourcier: it failed"):
        store.search("Varnelle")
    with pytest.raises(ValueError, match="k must be at least 1"):
        store.search("Varnelle", 0)


def test_the_options_of_the_store_are_given_at_each_question(tmp_path):
    program_ = program(tmp_path, [{"type": "search"}])
    Store(program_, tmp_path / "store", options=("--passage-bytes", "400")).search("a")
    asked = json.loads((tmp_path / "asked.json").read_text())
    assert asked[asked.index("--passage-bytes") + 1] == "400"


def test_a_text_keeps_the_line_separators_it_holds(tmp_path):
    text = "One line.\u2028Another.\u0085A third."
    store = Store(program(tmp_path, [{"type": "search"}, HIT | {"text": text}]), tmp_path / "s")
    assert [hit.body for hit in store.search("line")] == [text]


def test_a_program_that_does_not_answer_in_time_is_the_same_error(tmp_path, monkeypatch):
    def late(command, **given):
        raise subprocess.TimeoutExpired(command, given["timeout"])

    monkeypatch.setattr(sourcier.subprocess, "run", late)
    with pytest.raises(sourcier.Unanswered, match="no answer after 60 s"):
        Store(tmp_path / "sourcier", tmp_path / "store").search("Varnelle")
