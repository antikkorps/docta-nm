"""A seen question may be said in a form: a lead before it, a close after
it, or both (worldgen's --question-form-weight). A rule reads the question
the form is said around; a form held for val or ood is left where it is, so
the rule does not know the question."""

from docta_orchestrator.models.templates import QUESTION_CLOSES, QUESTION_LEADS

Form = tuple[str, str]  # (lead, close); ("", "?") is no form


def form(question: str) -> Form:
    """The seen lead the question opens on and the seen close it holds."""
    lead = next((x for x in QUESTION_LEADS if question.startswith(x)), "")
    # Held, not ended on: Read is asked "<question> <option>".
    close = next((x for x in QUESTION_CLOSES if x in question), "?")
    return lead, close


def bare(question: str) -> str:
    """The question without its seen lead and close. After a lead its first
    word had lost its capital; a name or "I" never had."""
    lead, close = form(question)
    if lead:
        rest = question[len(lead) :]
        question = rest[:1].upper() + rest[1:]
    return question.replace(close, "?", 1)


def said(template: str, form: Form) -> str:
    """A bare template in a form, as worldgen says it: after a lead the
    first word loses its capital, unless it is "I" (a subject's slot has
    none to lose)."""
    lead, close = form
    keeps = not lead or template.startswith("I ")
    body = template[:-1] if keeps else template[:1].lower() + template[1:-1]
    return f"{lead}{body}{close}"
