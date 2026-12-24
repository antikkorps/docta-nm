"""Which models a run of the trained cores scores."""

import docta_train.run_core as run_core
import pytest
from docta_orchestrator.sourcier import Unanswered


def models_for(tmp_path, monkeypatch, reader_exists, *extra):
    monkeypatch.setattr(run_core, "Predictor", lambda path: object())
    monkeypatch.setattr(run_core, "ReadPredictor", lambda path: object())
    reader = tmp_path / "read.pt"
    if reader_exists:
        reader.touch()
    args = run_core.parse_args(["data/test.jsonl", "--reader", str(reader),
                                "--out", str(tmp_path), *extra])  # fmt: skip
    return [m.name for m in run_core.build_models(args)]


def test_a_read_core_brings_the_three_models_that_read(tmp_path, monkeypatch):
    names = models_for(tmp_path, monkeypatch, True)
    # core_net beside core_bridge: the score with the net never hides the one without.
    assert names == ["core_evaluate", "core_chain", "core_read", "core_bridge", "core_net"]


def test_confront_weighs_disagreements_in_the_read_models(tmp_path, monkeypatch):
    from docta_train.confront_core import Confronted, ReadConfronted

    monkeypatch.setattr(run_core, "Predictor", lambda path: object())
    monkeypatch.setattr(run_core, "ReadPredictor", lambda path: object())
    (tmp_path / "read.pt").touch()
    for extra, confronted in (([], False), (["--confront"], True), (["--confront", "read"], True)):
        reader = ["--reader", str(tmp_path / "read.pt")]
        args = run_core.parse_args(["data/test.jsonl", *reader, *extra])
        read_models = run_core.build_models(args)[2:]
        assert [m.name for m in read_models] == ["core_read", "core_bridge", "core_net"]
        assert all(isinstance(m, Confronted) == confronted for m in read_models)
        assert all(isinstance(m, ReadConfronted) == ("read" in extra) for m in read_models)


def test_without_a_read_core_its_models_old_predictions_go(tmp_path, monkeypatch):
    for name in ("core_read", "core_bridge", "core_net"):
        (tmp_path / f"{name}.jsonl").write_text("{}\n")
    assert models_for(tmp_path, monkeypatch, False) == ["core_evaluate", "core_chain"]
    assert not list(tmp_path.glob("core_*.jsonl"))


def test_a_real_text_folder_runs_on_its_question_texts(tmp_path, monkeypatch):
    import contextlib

    seen = {}
    monkeypatch.setenv("DATABASE_URL", "postgresql://unused")
    monkeypatch.setattr(run_core, "build_models", lambda args: ["model"])
    monkeypatch.setattr(run_core, "questions_of", lambda split: [{"text": f"from {split.name}"}])
    monkeypatch.setattr(run_core.psycopg, "connect", lambda *a, **k: contextlib.nullcontext())
    monkeypatch.setattr(run_core, "run_models", lambda q, *rest: seen.update(questions=q))
    (tmp_path / "cities").mkdir()
    assert run_core.main([str(tmp_path / "cities"), "--out", str(tmp_path / "out")]) == 0
    assert seen["questions"] == [{"text": "from cities"}]


def test_the_human_protocol_refuses_a_real_text_folder(tmp_path, monkeypatch, capsys):
    monkeypatch.setenv("DATABASE_URL", "postgresql://unused")
    monkeypatch.setattr(run_core, "build_models", lambda args: ["model"])
    assert run_core.main([str(tmp_path), "--human", str(tmp_path / "h")]) == 1
    assert "world split" in capsys.readouterr().err


def test_a_sourcier_store_answers_in_place_of_the_database(tmp_path, monkeypatch):
    """One store a world under the folder given; no database is opened."""
    seen = {}
    monkeypatch.delenv("DATABASE_URL", raising=False)
    monkeypatch.setattr(run_core, "build_models", lambda args: ["model"])
    monkeypatch.setattr(run_core, "questions_of", lambda split: [])
    monkeypatch.setattr(run_core.psycopg, "connect", lambda *a, **k: 1 / 0)
    monkeypatch.setattr(
        run_core, "run_models", lambda q, m, search_for, *rest: seen.update(search_for=search_for)
    )
    stores = tmp_path / "stores"
    (stores / "w_1").mkdir(parents=True)
    said = '{"file:w/s1.html": {"id": "s1", "reliability": 0.5}}'
    (stores / "w_1" / "sources.json").write_text(said)
    asked = ["x.jsonl", "--out", str(tmp_path / "out"),
             "--sourcier", "bin/sourcier", str(stores), "--passage-bytes", "400"]  # fmt: skip
    assert run_core.main(asked) == 0
    store = seen["search_for"]("w_1").__self__
    assert (str(store.binary), store.directory) == ("bin/sourcier", stores / "w_1")
    assert store.options == ("--passage-bytes", "400")
    assert store.known == {"file:w/s1.html": ("s1", 0.5)}


def test_a_sourcier_run_needs_the_program_and_the_folder_of_stores(tmp_path, capsys):
    assert run_core.main(["x.jsonl", "--sourcier", "bin/sourcier"]) == 2
    assert "--sourcier takes the program, then the folder of stores" in capsys.readouterr().err


def test_the_human_protocol_is_refused_with_a_sourcier_store(tmp_path, capsys):
    """The protocol opens its own database search: the stores would not be asked."""
    asked = ["x.jsonl", "--human", str(tmp_path / "h"), "--sourcier", "bin/sourcier", "stores"]
    assert run_core.main(asked) == 2
    assert "--human searches the database" in capsys.readouterr().err


def test_only_a_store_that_does_not_answer_is_reported_in_one_line(tmp_path, monkeypatch, capsys):
    """Another RuntimeError (a checkpoint of another shape) keeps its traceback."""
    monkeypatch.setenv("DATABASE_URL", "postgresql://unused")
    monkeypatch.setattr(run_core, "questions_of", lambda split: [])
    monkeypatch.setattr(
        run_core, "build_models", lambda args: (_ for _ in ()).throw(Unanswered("gone"))
    )
    assert run_core.main(["x.jsonl", "--sourcier", "bin/sourcier", "stores"]) == 1
    assert "error: gone" in capsys.readouterr().err
    monkeypatch.setattr(
        run_core, "build_models", lambda args: (_ for _ in ()).throw(RuntimeError("shape"))
    )
    with pytest.raises(RuntimeError, match="shape"):
        run_core.main(["x.jsonl"])
