"""The Evaluate dataset: what the core reads, and whether it is enough."""

from docta_orchestrator.search import Hit
from docta_train.evaluate_data import (
    Example,
    build_examples,
    enough,
    read_examples,
    write_examples,
)
from docta_train.reading import read_length
from docta_train.words import FIXED, Vocab

S1 = Hit("s1", "Chronicle of Varnelle", "Varnelle was founded in 1432.", 0.9)
S2 = Hit("s2", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.7)


def question(qid, text, answerable, required):
    return {
        "type": "question", "world_id": "w1", "question_id": qid, "text": text,
        "answerable": answerable, "answer": "x" if answerable else None,
        "required_sources": required, "primitive": "retrieve", "hops": 1,
    }  # fmt: skip


def test_enough_only_when_every_needed_source_was_read():
    chain = question("q1", "?", True, ["s2", "s1"])
    assert enough(chain, [S1, S2])
    assert not enough(chain, [S1])  # the first hop is missing
    assert not enough(question("q2", "?", False, []), [S1, S2])  # nothing could be enough


def test_examples_hold_what_the_core_reads_from_a_real_search():
    asked = []

    def search(query):
        asked.append(query)
        return [S1]

    questions = [question("q1", "In what year was Varnelle founded?", True, ["s1"])]
    [example] = build_examples(questions, lambda world_id: search, "train")
    assert asked == ["In what year was Varnelle founded?"]
    assert example == Example(
        "w1", "q1", "train", "In what year was Varnelle founded?", (S1,), True
    )


def test_examples_round_trip_through_jsonl(tmp_path):
    examples = [Example("w1", "q1", "test", "Q?", (S1, S2), False)]
    path = tmp_path / "evaluate.jsonl"
    write_examples(examples, path)
    assert list(read_examples(path)) == examples


CHAIN = "In what year was the city where Orlan Teste lives founded?"


def dug(bridges, first=(S2,)):
    """Examples for a chain whose first search reads `first`, the bridge's
    search Varnelle's chronicle."""

    def search(query):
        return list(first) if query == CHAIN else [S2, S1]

    q = question("q1", CHAIN, True, ["s2", "s1"])
    return list(build_examples([q], lambda world_id: search, "train", bridges))


def test_a_chain_is_also_judged_after_its_bridge_was_searched():
    # The dig adds what the bridge's search brings, the first search's
    # sources once: judged as the core sees it in round 2.
    first, after = dug({("w1", "q1"): ("Varnelle", "s2")})
    assert (first.excerpts, first.label) == ((S2,), False)
    assert (after.question, after.excerpts, after.label) == (CHAIN, (S2, S1), True)


def test_without_a_known_bridge_the_name_a_sentence_about_the_subject_brings_is_dug():
    _, after = dug({})
    assert after.excerpts == (S2, S1)


def test_no_dig_without_a_name_to_search_or_once_enough():
    assert len(dug({("w1", "q1"): ("Varnelle", "s2")}, first=(S1,))) == 1  # nothing names it
    assert len(dug({("w1", "q1"): ("Varnelle", "s2")}, first=(S2, S1))) == 1  # enough already


def test_a_one_hop_question_is_judged_after_a_dig_too():
    # core_bridge digs whatever name the core points at: Evaluate must have
    # seen more read than needed for a question that has no answer.
    q = question("q2", "How tall is Orlan Teste?", False, [])

    def search(query):
        return [S2] if query == q["text"] else [S1]

    first, after = build_examples([q], lambda world_id: search, "train", {})
    assert (after.excerpts, after.label) == ((S2, S1), False)


def test_a_delexicalised_question_is_enough_with_one_passage_of_each_group():
    pair = {**question("q3", "?", True, []), "required_groups": [["s1", "s9"], ["s2"]]}
    assert enough(pair, [S1, S2])
    assert not enough(pair, [S1])  # nothing read for the second subject
    assert not enough({**pair, "answerable": False}, [S1, S2])


def test_delex_files_merge_by_split_and_check_their_schema(tmp_path):
    import json

    import pytest
    from docta_train.evaluate_data import delex_questions

    for domain in ("bridges", "mountains"):
        (tmp_path / domain).mkdir()
        rec = {"schema": "delex-v0", "type": "question", "world_id": f"delex_{domain}_train",
               "question_id": "q1", "text": "?", "answerable": False,
               "required_groups": []}  # fmt: skip
        (tmp_path / domain / "train.jsonl").write_text(json.dumps(rec) + "\n")
    merged = delex_questions([tmp_path / "bridges/train.jsonl", tmp_path / "mountains/train.jsonl"])
    assert list(merged) == ["train"] and len(merged["train"]) == 2
    (tmp_path / "bad.jsonl").write_text(json.dumps({"schema": "v2"}) + "\n")
    with pytest.raises(ValueError, match="delex-v0"):
        delex_questions([tmp_path / "bad.jsonl"])


def test_a_delexicalised_comparison_never_digs_whatever_its_names_look_like():
    # "aiguille du Tour" escapes the wording pattern; the shape says compare.
    pair = {**question("q4", "Which lies higher, Kraethias or aiguille du Tour?", True, []),
            "shape": "compare", "required_groups": [["s1"], ["s2"]]}  # fmt: skip
    near = Hit("s5", "Kraethias", "Kraethias lies near Brask Peak.", 0.7)
    examples = list(build_examples([pair], lambda wid: lambda q: [near], "train"))
    assert len(examples) == 1


ASKED = "In what year was Varnelle founded?"


def read_after(search_order, max_len):
    q = question("q1", ASKED, True, ["s1"])
    # The first round: what the question's own search left readable.
    example, *_ = build_examples(
        [q], lambda world_id: lambda _: search_order, "train", max_len=max_len
    )
    return example.excerpts, example.label


def test_the_length_counted_is_the_one_the_core_reads():
    assert read_length(ASKED, (S2, S1)) == len(Vocab(FIXED).tokens(ASKED, (S2, S1)))


def test_excerpts_past_what_the_core_reads_are_dropped_in_search_order():
    # 8 tokens of question, 12 for S2, 11 for S1: a real article's passages
    # outgrow the core's input, and what it never reads cannot make it enough.
    assert read_after([S2, S1], max_len=31) == ((S2, S1), True)
    assert read_after([S2, S1], max_len=30) == ((S2,), False)


def test_the_cut_never_skips_to_a_shorter_excerpt():
    # Search order is relevance: a less relevant excerpt never takes the
    # place of a more relevant one that did not fit.
    long = Hit("s3", "Notes", " ".join(["word"] * 40), 0.5)
    assert read_after([long, S1], max_len=30) == ((), False)
