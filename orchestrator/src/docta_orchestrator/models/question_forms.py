"""A seen question may be said in a form: a lead before it, a close after
it, or both (worldgen's --question-form-weight). A rule reads the question
the form is said around; a form held for val or ood is left where it is, so
the rule does not know the question."""

from docta_orchestrator.models.templates import QUESTION_CLOSES, QUESTION_LEADS


def bare(question: str) -> str:
    """The question without its seen lead and close. After a lead its first
    word had lost its capital; a name or "I" never had."""
    for lead in QUESTION_LEADS:
        if question.startswith(lead):
            rest = question[len(lead) :]
            question = rest[:1].upper() + rest[1:]
            break
    for close in QUESTION_CLOSES:
        if close in question:
            # Not the end: Read is asked "<question> <option>".
            return question.replace(close, "?", 1)
    return question
