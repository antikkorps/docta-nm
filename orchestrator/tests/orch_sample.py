"""A tiny v6 world, shaped like the brief's example, shared by the tests."""

WORLD = {
    "schema": "v6",
    "type": "world",
    "world_id": "w_test01",
    "seed": 123,
    "split": "test",
    "entities": [
        {"id": "e1", "kind": "city", "name": "Varnelle"},
        {"id": "e2", "kind": "person", "name": "Orlan Teste"},
    ],
    "facts": [
        {"id": "f1", "subj": "e1", "pred": "founded_in", "obj": 1432, "negated": False},
        {"id": "f2", "subj": "e2", "pred": "lives_in", "obj": "e1", "negated": False},
        {"id": "f3", "subj": "e2", "pred": "born_in", "obj": 1398, "negated": False},
    ],
}
SOURCES = [
    {
        "schema": "v6",
        "type": "source",
        "world_id": "w_test01",
        "source_id": "s1",
        "title": "Chronicle of Varnelle",
        "reliability": 0.9,
        "text": "Varnelle was founded in 1432.",
        "phrasings": [
            {"fact": "f1", "template": "{s} was founded in {o}.", "mention": None, "joined": None}
        ],
        "facts": ["f1"],
        "false_claims": [],
        "copy_of": None,
    },
    {
        "schema": "v6",
        "type": "source",
        "world_id": "w_test01",
        "source_id": "s2",
        "title": "Notes on Orlan Teste",
        "reliability": 0.7,
        "text": "Orlan Teste lives in Varnelle.",
        "phrasings": [
            {"fact": "f2", "template": "{s} lives in {o}.", "mention": None, "joined": None}
        ],
        "facts": ["f2"],
        "false_claims": [],
        "copy_of": None,
    },
]
QUESTIONS = [
    {
        "schema": "v6",
        "type": "question",
        "world_id": "w_test01",
        "question_id": "q1",
        "text": "In what year was the city where Orlan Teste lives founded?",
        "template": "In what year was the city where {s} lives founded?",
        "primitive": "chain",
        "hops": 2,
        "answerable": True,
        "answer": "1432",
        "required_facts": ["f2", "f1"],
        "required_sources": ["s2", "s1"],
        "absent_facts": [],
        "trap": None,
        "expected_exit": None,
    },
    {
        "schema": "v6",
        "type": "question",
        "world_id": "w_test01",
        "question_id": "q2",
        "text": "In what year was Orlan Teste born?",
        "template": "In what year was {s} born?",
        "primitive": "spot_missing",
        "hops": 1,
        "answerable": False,
        "answer": None,
        "missing": "no source mentions the birth year of Orlan Teste",
        "required_facts": [],
        "required_sources": [],
        "absent_facts": ["f3"],
        "trap": None,
        "expected_exit": None,
    },
]
RECORDS = [WORLD, *SOURCES, *QUESTIONS]
