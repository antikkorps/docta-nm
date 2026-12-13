"""Which sources state a value for a trap question's asked fact, true or false.

Evaluate's label on a trap: enough once any of them was read. Who is right
is Confront's to weigh, by reliability, which Evaluate never reads; a label
asking Evaluate to tell a liar from the truth on the text alone could not be
learnt (experiments/confront-core). Ground truth only labels here.
"""

from collections.abc import Iterable, Iterator

Key = tuple[str, str]


def asked_fact(question: dict, world: dict, contested: set[str]) -> str | None:
    """A trap's fact: the one it requires, or for an undecidable trap (which
    requires nothing) the contested fact about the subject it names."""
    if question["required_facts"]:
        return question["required_facts"][0]
    names = {e["id"]: e["name"] for e in world["entities"]}
    about = [f["id"] for f in world["facts"]
             if f["id"] in contested and names[f["subj"]] in question["text"]]  # fmt: skip
    return about[0] if len(about) == 1 else None


def claim_sources(records: Iterable[dict]) -> dict[Key, set[str]]:
    """Per trap question, the sources stating its fact. Records come grouped
    by world: the world, its sources, then its questions."""
    found: dict[Key, set[str]] = {}
    world, stating, contested = None, {}, set()
    for r in records:
        if r["type"] == "world":
            world, stating, contested = r, {}, set()
        elif r["type"] == "source":
            false = [c["fact"] for c in r["false_claims"]]
            contested.update(false)
            for fact in r["facts"] + false:
                stating.setdefault(fact, set()).add(r["source_id"])
        elif r.get("trap"):
            assert world is not None, "a question before its world"
            fact = asked_fact(r, world, contested)
            if fact:
                found[(r["world_id"], r["question_id"])] = stating[fact]
    return found


def with_claims(records: Iterable[dict], questions: Iterable[dict]) -> Iterator[dict]:
    """The questions, each trap carrying the sources that state its fact."""
    claims = claim_sources(records)
    for q in questions:
        key = (q["world_id"], q["question_id"])
        yield {**q, "claim_sources": sorted(claims[key])} if key in claims else q
