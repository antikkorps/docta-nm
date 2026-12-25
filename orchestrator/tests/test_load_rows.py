"""What the loader makes of a world before it reaches the database."""

from docta_orchestrator.load import fact_rows
from orch_sample import WORLD


def test_a_negated_fact_is_not_loaded_as_a_fact():
    # The facts table has no column for polarity: loaded as it is, "Orlan
    # Teste lives_in Brask" would read as true to whoever queries it next.
    denied = {"id": "f3", "subj": "e2", "pred": "lives_in", "obj": "e9", "negated": True}
    rows = fact_rows({**WORLD, "facts": [*WORLD["facts"], denied]})
    assert [row[1] for row in rows] == ["f1", "f2"]
    assert rows[0][:4] == ("w_test01", "f1", "e1", "founded_in")
    assert rows[0][4].obj == 1432
