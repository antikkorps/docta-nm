"""Loading the delexicalised corpus: articles split train/val/test by their
own seed, one world per domain and split, each question with the groups of
passages that answer it (one passage of each group must be read)."""

from docta_orchestrator.delex import load


def uni(i, year):
    return {"qid": f"Q{i}", "kind": "university", "label": f"Name{i} University",
            "title": f"Name{i} University", "domain": "universities",
            "facts": {"inception": [year]}}  # fmt: skip


def art(i, year):
    return {"qid": f"Q{i}", "title": f"Name{i} University", "sections": [{"path": ["T"],
            "paragraphs": [f"Name{i} University was founded in {year}. It grew."]}]}  # fmt: skip


def q(qid, subjects, shape="retrieve", ok=True):
    return {"question_id": qid, "body": "In what year was it founded?", "shape": shape,
            "primitive": shape if ok else "spot_missing", "hops": 1, "answerable": ok,
            "answer": "1710" if ok else None, "missing": None, "subjects": subjects,
            "fact": "inception", "unanswerable": None if ok else "natural"}  # fmt: skip


def test_an_article_keeps_its_split_whatever_else_is_loaded():
    assert load.split_of("Q42") == load.split_of("Q42")
    splits = [load.split_of(f"Q{i}") for i in range(1000)]
    assert 0.75 < splits.count("delex-train") / 1000 < 0.85


def test_questions_carry_the_passages_that_answer_them():
    ents, arts = [uni(1, 1710), uni(2, 1720)], [art(1, 1710), art(2, 1720)]
    groups = load.answering(q("q1", ["Q1"]), {e["qid"]: e for e in ents}, arts)
    assert groups == [["Q1:0"]]
    pair = q("q2", ["Q1", "Q2"], shape="compare")
    assert load.answering(pair, {e["qid"]: e for e in ents}, arts) == [["Q1:0"], ["Q2:0"]]
    assert load.answering(q("q3", ["Q1"], ok=False), {e["qid"]: e for e in ents}, arts) == []


def test_a_comparison_across_two_splits_is_left_out():
    split = {"Q1": "delex-train", "Q2": "delex-val"}
    assert not load.within(q("q2", ["Q1", "Q2"], shape="compare"), split)
    assert load.within(q("q1", ["Q1"]), split)


def test_each_split_loads_as_its_own_world(conn):
    from docta_orchestrator.load import load_world

    ents = [uni(i, 1700 + i) for i in range(1, 30)]
    arts = [art(i, 1700 + i) for i in range(1, 30)]
    asked = [q(f"q{i}", [f"Q{i}"]) | {"answer": str(1700 + i)} for i in range(1, 30)]
    out = list(load.batches(ents, arts, [], asked))
    ids = [b.world["world_id"] for b, _ in out]
    assert ids == [f"delex_universities_{s}" for s in ("train", "val", "test")]
    for batch, export in out:
        load_world(conn, batch)
        assert all(r["required_groups"] and r["schema"] == "delex-v0" for r in export)
    rows = conn.execute("SELECT split, count(*) FROM worlds WHERE world_id LIKE 'delex_%' "
                        "GROUP BY split ORDER BY split").fetchall()  # fmt: skip
    assert [s for s, _ in rows] == ["delex-test", "delex-train", "delex-val"]
