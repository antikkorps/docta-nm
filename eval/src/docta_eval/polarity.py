"""The cases a negated fact makes of a one-hop question (docs/design-negation.md).

A core that binds polarity answers a denial asked and stated, abstains when
only the other polarity is stated, and is not moved by a denial read beside
a plain answer. One score for all would hide which of these fails, so each
question a denial bears on is given its case, from ground truth alone: the
fact it requires or misses (`absent_facts`, JSONL v6), the world's `negated`
flags and what the sources state. No wording is read.
"""

from collections.abc import Iterable

Key = tuple[str, str]

# What is asked, then what is stated of the same subject and relation.
DENIAL_STATED = "denial_stated"  # the denial asked, and stated: answer
DENIAL_PLAIN_ONLY = "denial_asked_plain_only"  # only the plain fact: abstain
PLAIN_DENIAL_ONLY = "plain_asked_denial_only"  # only the denial: abstain
PLAIN_BESIDE = "plain_beside_denial"  # the plain fact, its denial read too
DENIAL_NEITHER = "denial_asked_neither"  # neither is stated: abstain


def cases(records: Iterable[dict]) -> dict[Key, str]:
    """The case of each question that has one. In two passes: a question's
    case depends on every source of its world, wherever the file puts them."""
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


def _case(question: dict, facts: dict[str, dict], stated: set[str]) -> str | None:
    """Only a one-hop question on one fact has a case: a chain or a
    comparison stands on two, and a trap is Confront's to score."""
    ids = question["required_facts"] or question["absent_facts"]
    if question["hops"] != 1 or question["trap"] or len(ids) != 1 or ids[0] not in facts:
        return None
    fact = facts[ids[0]]
    other_said = any(
        f["id"] in stated
        for f in facts.values()
        if (f["subj"], f["pred"]) == (fact["subj"], fact["pred"])
        and f.get("negated", False) != fact.get("negated", False)
    )
    if fact.get("negated", False):
        if question["answerable"]:
            return DENIAL_STATED
        return DENIAL_PLAIN_ONLY if other_said else DENIAL_NEITHER
    if not other_said:
        return None
    return PLAIN_BESIDE if question["answerable"] else PLAIN_DENIAL_ONLY
