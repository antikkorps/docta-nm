"""Read twins: a joined sentence teaches both its clauses, so only what is
asked (subject or predicate) picks the clause (experiments/read-twins)."""

from docta_orchestrator.search import Hit
from docta_train.read_data import ReadExample
from docta_train.read_twins import TWIN, with_twins

WORLD = {
    "type": "world", "world_id": "w1", "split": "train",
    "entities": [
        {"id": "e1", "kind": "city", "name": "Varnelle"},
        {"id": "e2", "kind": "city", "name": "Brask"},
        {"id": "e3", "kind": "person", "name": "Orlan Teste"},
    ],
    "facts": [
        {"id": "f1", "subj": "e1", "pred": "founded_in", "obj": 1432, "negated": False},
        {"id": "f2", "subj": "e1", "pred": "population", "obj": 5200, "negated": False},
        {"id": "f3", "subj": "e2", "pred": "founded_in", "obj": 1610, "negated": False},
        {"id": "f9", "subj": "e3", "pred": "lives_in", "obj": "e2", "negated": False},
    ],
}  # fmt: skip
SAME = "Varnelle was founded in 1432, while Varnelle counts 5200 people."
OTHER = "Brask was founded in 1610, and Orlan Teste resides in Brask."
SINGLE = "Varnelle was founded in 1432."


def joined(fact, mate, template):
    return {"fact": fact, "template": template, "mention": None,
            "joined": {"with": mate, "joiner": ", while "}}  # fmt: skip


def source(sid, text, phrasings, facts, copy_of=None):
    return {
        "type": "source", "world_id": "w1", "source_id": sid, "title": "Annals",
        "reliability": 0.9, "text": text, "phrasings": phrasings, "facts": facts,
        "false_claims": [], "copy_of": copy_of,
    }  # fmt: skip


FOUNDED = "{s} was founded in {o}."
SAME_PH = [joined("f1", "f2", FOUNDED), joined("f2", "f1", "{s} counts {o} people.")]
OTHER_PH = [joined("f3", "f9", FOUNDED), joined("f9", "f3", "{s} resides in {o}.")]
S_SAME = source("s1", SAME, SAME_PH, ["f1", "f2"])
S_OTHER = source("s2", OTHER, OTHER_PH, ["f3", "f9"])
S_SINGLE = source("s3", SINGLE, [{"fact": "f1", "template": "{s} was founded in {o}.",
                                  "mention": None, "joined": None}], ["f1"])  # fmt: skip


def retrieve(qid, template, subject, answer, fact, world="w1"):
    return {
        "type": "question", "world_id": world, "question_id": qid,
        "text": template.replace("{s}", subject), "template": template,
        "primitive": "retrieve", "hops": 1, "answerable": True, "answer": answer,
        "required_facts": [fact], "required_sources": [], "trap": None,
    }  # fmt: skip


TEMPLATES = [
    retrieve("t1", "How many people live in {s}?", "Brask", "900", "f2"),
    retrieve("t2", "In which city does {s} dwell?", "Orlan Teste", "Brask", "f9"),
    retrieve("t3", "In what year was {s} founded?", "Brask", "1610", "f3"),
]
RECORDS = [WORLD, S_SAME, S_OTHER, S_SINGLE, *TEMPLATES]


def hit(s):
    return Hit(s["source_id"], s["title"], s["text"], s["reliability"])


def example(question, answer, sources, hits, split="train", head="answer"):
    return ReadExample("w1", "q7", split, question, tuple(hits), answer, sources, head)


def twins_of(e, records=RECORDS):
    return list(with_twins(records, [e]))[1:]


def test_a_same_subject_mate_is_asked_by_its_predicate():
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    assert twins_of(e) == [
        ReadExample("w1", f"q7{TWIN}f2", "train", "How many people live in Varnelle?",
                    (hit(S_SAME),), "5200", ("s1",)),
    ]  # fmt: skip


def test_an_other_subject_mate_is_asked_by_its_subject_and_answers_a_name():
    e = example("In what year was Brask founded?", "1610", ("s2",), [hit(S_OTHER)])
    [twin] = twins_of(e)
    assert (twin.question, twin.answer, twin.sources) == (
        "In which city does Orlan Teste dwell?", "Brask", ("s2",))  # fmt: skip


def test_the_original_comes_first_and_is_kept_as_it_was():
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    assert list(with_twins(RECORDS, [e]))[0] is e


def test_no_twin_when_the_answer_also_has_a_sentence_of_its_own():
    # The single sentence already answers without choosing a clause.
    e = example("In what year was Varnelle founded?", "1432", ("s1", "s3"),
                [hit(S_SAME), hit(S_SINGLE)])  # fmt: skip
    assert twins_of(e) == []


def test_no_twin_outside_train_nor_for_a_bridge():
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    assert twins_of(ReadExample(**{**e.__dict__, "split": "val"})) == []
    assert twins_of(ReadExample(**{**e.__dict__, "head": "bridge"})) == []


def test_no_twin_from_a_liar_copy_or_an_unstated_mate():
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    copy = {**S_SAME, "copy_of": "s9"}
    assert twins_of(e, [WORLD, copy, *TEMPLATES]) == []
    unstated = {**S_SAME, "facts": ["f1"]}
    assert twins_of(e, [WORLD, unstated, *TEMPLATES]) == []


def test_no_twin_without_a_train_template_for_the_mate_predicate():
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    # Templates seen only in val worlds (a held-out wording) never reach train.
    val_world = {**WORLD, "world_id": "w2", "split": "val"}
    val_only = [{**t, "world_id": "w2"} for t in TEMPLATES]
    assert twins_of(e, [WORLD, S_SAME, val_world, *val_only]) == []


def test_the_template_is_drawn_among_the_predicate_s_and_always_the_same():
    more = retrieve("t4", "What is the headcount of {s}?", "Brask", "900", "f2")
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    picks = {twins_of(e, [*RECORDS, more])[0].question for _ in range(3)}
    assert len(picks) == 1
    assert picks <= {"How many people live in Varnelle?", "What is the headcount of Varnelle?"}


def test_read_data_writes_twins_only_when_asked(tmp_path):
    import json

    from docta_train.evaluate_data import Example, write_examples
    from docta_train.read_data import main, read_reads

    asked = {**retrieve("q7", "In what year was {s} founded?", "Varnelle", "1432", "f1"),
             "required_sources": ["s1"], "expected_exit": None}  # fmt: skip
    lines = [WORLD | {"seed": 1}, S_SAME, S_OTHER, S_SINGLE, *TEMPLATES, asked]
    split = tmp_path / "train.jsonl"
    split.write_text("".join(json.dumps(r | {"schema": "v5", "expected_exit": None}) + "\n"
                             for r in lines))  # fmt: skip
    seen = Example("w1", "q7", "train", asked["text"], (hit(S_SAME),), True)
    write_examples([seen], tmp_path / "evaluate" / "train.jsonl")
    for flag, n in (([], 1), (["--twins"], 2)):
        out = tmp_path / f"read{n}"
        assert main([str(split), "--evaluate", str(tmp_path / "evaluate"), "--out", str(out),
                     *flag]) == 0  # fmt: skip
        assert len(list(read_reads(out / "train.jsonl"))) == n


def test_no_twin_when_an_excerpt_falsely_claims_the_mate():
    # Weighing a liar is Confront's step: Read is never taught on a trap.
    liar = source("s8", "Varnelle counts 9100 people.", [], [])
    liar["false_claims"] = [{"fact": "f2", "obj": 9100}]
    e = example("In what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME), hit(liar)])
    assert twins_of(e, [*RECORDS, liar]) == []


def test_a_question_on_a_negated_fact_lends_no_wording_to_a_twin():
    # Its wording asks where the subject is *not*: on the mate's plain fact
    # it would teach the true city as the answer to "not live".
    denial = {"id": "f10", "subj": "e3", "pred": "lives_in", "obj": "e1", "negated": True}
    world = {**WORLD, "facts": [*WORLD["facts"], denial]}
    asked = retrieve("t4", "In which city does {s} not live?", "Orlan Teste", "Varnelle", "f10")
    records = [world, S_SAME, S_OTHER, S_SINGLE, TEMPLATES[0], TEMPLATES[2], asked]
    e = example("In what year was Brask founded?", "1610", ("s2",), [hit(S_OTHER)])
    assert twins_of(e, records) == []
