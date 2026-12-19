"""The forms a question may be said in, for the measures of this folder.

Diagnosis only: val's own lead and close are named here to sort val's
questions, and are never given to a rule or a model.
"""

import json

VAL_LEAD, VAL_CLOSE = "Please, my question: ", ", I am curious?"


def seen_forms(seen_path: str) -> tuple[list[str], list[str]]:
    with open(seen_path, encoding="utf-8") as f:
        seen = json.load(f)
    return seen["question_leads"], seen["question_closes"]


def form(question: str, leads: list[str], closes: list[str]) -> tuple[str, str]:
    """(lead, close) of a question, "" where it has none. The close is looked
    for inside: Read is asked "<question> <option>"."""
    lead = next((x for x in leads if question.startswith(x)), "")
    close = next((x for x in closes if x in question), "")
    return lead, close


def bare(question: str, lead: str, close: str) -> str:
    """The question the form is said around, its capital back."""
    if lead:
        rest = question[len(lead) :]
        question = rest[:1].upper() + rest[1:]
    return question.replace(close, "?", 1) if close else question
