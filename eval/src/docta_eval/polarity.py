"""The cases a negated fact makes of a one-hop question (docs/design-negation.md).

A core that binds polarity answers a denial asked and stated, abstains when
only the other polarity is stated, and is not moved by a denial read beside
a plain answer. One score for all would hide which of these fails, so each
question a denial bears on is given its case, from ground truth alone: the
fact it requires or misses (`absent_facts`, JSONL v6), the world's `negated`
flags and what the sources state. No wording is read.
"""

from collections.abc import Iterable

from docta_eval.metrics import OTHER, PLAIN, Key

# What is asked, then what is stated of the same subject and relation.
DENIAL_ALONE = "denial_stated_alone"  # the denial asked, it alone stated: answer
DENIAL_BESIDE = "denial_beside_plain"  # the denial asked, both stated: answer
DENIAL_PLAIN_ONLY = "denial_asked_plain_only"  # only the plain fact: abstain
PLAIN_DENIAL_ONLY = "plain_asked_denial_only"  # only the denial: abstain
PLAIN_BESIDE = "plain_beside_denial"  # the plain fact, its denial read too
DENIAL_NEITHER = "denial_asked_neither"  # neither is stated: abstain


def cases(records: Iterable[dict]) -> dict[Key, str]:
    """The case of each question that has one. In two passes: a question's
    case depends on every source of its world, wherever the file puts them.
    A source states its `facts`: what it claims falsely states nothing."""
    records = list(records)
    facts: dict[str, dict[str, dict]] = {}
    stated: dict[str, set[str]] = {}
    for r in records:
        if r["type"] == "world":
            facts[r["world_id"]] = {f["id"]: f for f in r["facts"]}
        elif r["type"] == "source":
            stated.setdefault(r["world_id"], set()).update(r["facts"])
    found = {}
    for r in records:
        if r["type"] == "question":
            world = r["world_id"]
            case = _case(r, facts.get(world, {}), stated.get(world, set()))
            if case:
                found[world, r["question_id"]] = case
    return found


def _asked(question: dict) -> str | None:
    """The one fact a one-hop question stands on. A chain or a comparison
    stands on two, and a trap is Confront's to score: None. A comparison
    that misses one of its two facts names one fact like a question on one:
    its template's second option tells it apart."""
    ids = question["required_facts"] or question["absent_facts"]
    alone = question["hops"] == 1 and not question["trap"] and len(ids) == 1
    return ids[0] if alone and "{o}" not in question["template"] else None


def level(question: dict, case: str | None) -> str:
    """What a question is scored with: its case, the plain questions on one
    fact (what the cases are read against), or every other question."""
    return case or (PLAIN if _asked(question) else OTHER)


def _case(question: dict, facts: dict[str, dict], stated: set[str]) -> str | None:
    fact = facts.get(_asked(question) or "")
    if fact is None:
        return None
    other_said = any(
        f["id"] in stated
        for f in facts.values()
        if (f["subj"], f["pred"]) == (fact["subj"], fact["pred"])
        and f.get("negated", False) != fact.get("negated", False)
    )
    if fact.get("negated", False):
        if question["answerable"]:
            return DENIAL_BESIDE if other_said else DENIAL_ALONE
        return DENIAL_PLAIN_ONLY if other_said else DENIAL_NEITHER
    if not other_said:
        return None
    return PLAIN_BESIDE if question["answerable"] else PLAIN_DENIAL_ONLY
