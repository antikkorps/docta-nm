import json

import pytest
from docta_orchestrator.jsonl import WorldBatch, group_worlds, read_records
from orch_sample import QUESTIONS, RECORDS, SOURCES, WORLD


def write_lines(path, records):
    path.write_text("".join(json.dumps(r) + "\n" for r in records))
    return path


def test_reads_every_record_in_order_with_its_location(tmp_path):
    path = write_lines(tmp_path / "a.jsonl", RECORDS)
    located = list(read_records(path))
    assert [record for _, record in located] == RECORDS
    assert located[2][0] == f"{path}:3"


def test_rejects_another_schema_version_with_its_line(tmp_path):
    path = write_lines(tmp_path / "a.jsonl", [WORLD, {**SOURCES[0], "schema": "v0"}])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*v0"):
        list(read_records(path))


@pytest.mark.parametrize("bad", ["{not json", "[1, 2]"])
def test_rejects_a_line_that_is_not_a_json_object(tmp_path, bad):
    path = tmp_path / "a.jsonl"
    path.write_text(json.dumps(WORLD) + "\n" + bad + "\n")
    with pytest.raises(ValueError, match=r"a\.jsonl:2"):
        list(read_records(path))


def test_rejects_a_missing_field_by_name(tmp_path):
    question = {k: v for k, v in QUESTIONS[0].items() if k != "required_sources"}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, question])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*required_sources"):
        list(read_records(path))


def test_rejects_a_source_without_its_trap_ground_truth(tmp_path):
    source = {k: v for k, v in SOURCES[0].items() if k != "copy_of"}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, source])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*copy_of"):
        list(read_records(path))


@pytest.mark.parametrize(("kind", "field"), [("source", "phrasings"), ("question", "template")])
def test_rejects_a_v2_record_without_the_template_that_wrote_it(tmp_path, kind, field):
    # v2 is v1 plus these: a v1 line relabelled v2 must not pass.
    record = SOURCES[0] if kind == "source" else QUESTIONS[0]
    stripped = {k: v for k, v in record.items() if k != field}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, stripped])
    with pytest.raises(ValueError, match=rf"a\.jsonl:2.*{field}"):
        list(read_records(path))


def test_rejects_a_missing_field_inside_a_world(tmp_path):
    world = {**WORLD, "facts": [{"id": "f1", "subj": "e1", "pred": "founded_in"}]}
    path = write_lines(tmp_path / "a.jsonl", [world])
    with pytest.raises(ValueError, match=r"a\.jsonl:1.*obj"):
        list(read_records(path))


def test_rejects_an_unknown_record_type(tmp_path):
    path = write_lines(tmp_path / "a.jsonl", [WORLD, {**SOURCES[0], "type": "note"}])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*unknown record type 'note'"):
        list(read_records(path))


def located(records):
    return [(f"x:{i}", r) for i, r in enumerate(records, start=1)]


def test_groups_sources_and_questions_under_their_world():
    second = {**WORLD, "world_id": "w_test02"}
    batches = list(group_worlds(located([*RECORDS, second])))
    assert batches == [WorldBatch(WORLD, SOURCES, QUESTIONS), WorldBatch(second, [], [])]


@pytest.mark.parametrize(
    ("records", "where"),
    [([SOURCES[0]], "x:1"), ([WORLD, {**QUESTIONS[0], "world_id": "w_other"}], "x:2")],
)
def test_rejects_a_record_outside_its_world(records, where):
    with pytest.raises(ValueError, match=f"{where}: .*before its world"):
        list(group_worlds(located(records)))


@pytest.mark.parametrize(("field", "value"), [("trap", "rumour"), ("expected_exit", "shrug")])
def test_rejects_an_unknown_trap_or_exit(tmp_path, field, value):
    path = write_lines(tmp_path / "a.jsonl", [WORLD, {**QUESTIONS[0], field: value}])
    with pytest.raises(ValueError, match=rf"a\.jsonl:2.*{value}"):
        list(read_records(path))


def test_rejects_a_v3_phrasing_without_its_mention(tmp_path):
    # v3 is v2 plus the mention a sentence may carry: a v2 line relabelled v3
    # must not pass.
    phrasing = {"fact": "f1", "template": "{s} was founded in {o}."}
    source = {**SOURCES[0], "phrasings": [phrasing]}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, source])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*mention"):
        list(read_records(path))


def test_rejects_a_v4_phrasing_without_its_joined(tmp_path):
    # v4 is v3 plus the other fact a joined sentence states: a v3 line
    # relabelled v4 must not pass.
    phrasing = {"fact": "f1", "template": "{s} was founded in {o}.", "mention": None}
    source = {**SOURCES[0], "phrasings": [phrasing]}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, source])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*joined"):
        list(read_records(path))


def test_rejects_a_v5_fact_that_does_not_say_whether_it_is_negated(tmp_path):
    # v5 is v4 plus the polarity of each fact: a v4 line relabelled v5 must
    # not pass, or a negated fact could be read as a plain one.
    facts = [{k: v for k, v in fact.items() if k != "negated"} for fact in WORLD["facts"]]
    path = write_lines(tmp_path / "a.jsonl", [{**WORLD, "facts": facts}])
    with pytest.raises(ValueError, match=r"a\.jsonl:1.*negated"):
        list(read_records(path))


def test_rejects_a_polarity_that_is_not_true_or_false(tmp_path):
    facts = [{**WORLD["facts"][0], "negated": "no"}]
    path = write_lines(tmp_path / "a.jsonl", [{**WORLD, "facts": facts}])
    with pytest.raises(ValueError, match=r"a\.jsonl:1.*negated"):
        list(read_records(path))


def test_rejects_a_v6_question_that_does_not_say_which_facts_it_misses(tmp_path):
    # v6 is v5 plus the facts an unanswerable question misses: a v5 line
    # relabelled v6 must not pass.
    asked = {k: v for k, v in QUESTIONS[1].items() if k != "absent_facts"}
    path = write_lines(tmp_path / "a.jsonl", [WORLD, asked])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*absent_facts"):
        list(read_records(path))


@pytest.mark.parametrize("named", ["f3", None, [3], [""], [["f3"]], {"f3": 1}])
def test_rejects_missed_facts_that_are_no_list_of_fact_ids(tmp_path, named):
    path = write_lines(tmp_path / "a.jsonl", [WORLD, {**QUESTIONS[1], "absent_facts": named}])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*absent_facts"):
        list(read_records(path))


def test_rejects_an_answerable_question_or_a_trap_that_misses_a_fact(tmp_path):
    trap = {**QUESTIONS[1], "trap": "undecidable", "expected_exit": "unresolved_contradiction"}
    for asked in (QUESTIONS[0], trap):
        path = write_lines(tmp_path / "a.jsonl", [WORLD, {**asked, "absent_facts": ["f3"]}])
        with pytest.raises(ValueError, match=r"a\.jsonl:2.*absent_facts"):
            list(read_records(path))


def test_rejects_an_unanswerable_question_that_misses_nothing(tmp_path):
    # Unanswerable with no trap means a fact no source states: a line that
    # names none could not be sorted into any case.
    path = write_lines(tmp_path / "a.jsonl", [WORLD, {**QUESTIONS[1], "absent_facts": []}])
    with pytest.raises(ValueError, match=r"a\.jsonl:2.*absent_facts"):
        list(read_records(path))


def test_reads_one_or_two_missed_facts_and_none_for_a_trap(tmp_path):
    two = {**QUESTIONS[1], "absent_facts": ["f3", "f1"]}
    trap = {**QUESTIONS[1], "trap": "undecidable", "absent_facts": [],
            "expected_exit": "unresolved_contradiction"}  # fmt: skip
    path = write_lines(tmp_path / "a.jsonl", [WORLD, *QUESTIONS, two, trap])
    read = [r["absent_facts"] for _, r in read_records(path) if r["type"] == "question"]
    assert read == [[], ["f3"], ["f3", "f1"], []]
