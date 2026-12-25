"""What the loader makes of a world before it reaches the database."""

from docta_orchestrator.load import fact_rows
from orch_sample import WORLD


def test_a_negated_fact_is_not_loaded_as_a_fact():
    # The facts table has no column for polarity: loaded as it is, "Orlan
    # Teste lives_in Brask" would read as true to whoever queries it next.
    denied = {"id": "f4", "subj": "e2", "pred": "lives_in", "obj": "e9", "negated": True}
    rows = fact_rows({**WORLD, "facts": [*WORLD["facts"], denied]})
    assert [row[1] for row in rows] == ["f1", "f2", "f3"]
    assert rows[0][:4] == ("w_test01", "f1", "e1", "founded_in")
    assert rows[0][4].obj == 1432


def test_a_fact_from_real_text_says_nothing_of_polarity_and_is_loaded():
    # The real-text and delex loaders build their own worlds, which never
    # went through the JSONL reader: their facts carry no `negated`.
    bare = [{k: v for k, v in fact.items() if k != "negated"} for fact in WORLD["facts"]]
    assert [row[1] for row in fact_rows({**WORLD, "facts": bare})] == ["f1", "f2", "f3"]
