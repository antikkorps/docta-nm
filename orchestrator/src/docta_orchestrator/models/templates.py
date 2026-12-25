"""The seen phrasings of worldgen's templates and grammar, for the rules.

Only the seen ones: the rule must know exactly what a core trained on
train sees, never the phrasings held out for val or ood. worldgen writes them to
templates_seen.json (`just templates`); a worldgen test keeps that file in
step, and tests/test_rule_templates.py checks it against a generated corpus.
"""

import json
import re
from pathlib import Path

_SEEN = json.loads((Path(__file__).with_name("templates_seen.json")).read_text(encoding="utf-8"))

SENTENCES: dict[str, list[str]] = _SEEN["sentences"]
QUESTIONS: dict[str, list[str]] = _SEEN["questions"]
# The wordings a recipe may ask beside those (worldgen's --what-weight,
# --question-weight and --noun-weight). Apart from QUESTIONS: realtext and delex draw their seen
# questions there, and must not write a wording the loop was not trained on.
MORE_QUESTIONS: dict[str, list[str]] = _SEEN["more_questions"]
# Every wording a seen question may take: what a rule must recognise.
ASKED: dict[str, list[str]] = {p: ts + MORE_QUESTIONS[p] for p, ts in QUESTIONS.items()}
# Every seen wording of a comparison, names first or last.
COMPARISON_WORDINGS: dict[str, list[str]] = _SEEN["comparisons"]
# The first one: delex and realtext questions write it, so the questions they
# froze before more wordings came read as they always did.
COMPARISONS: dict[str, str] = {p: w[0] for p, w in COMPARISON_WORDINGS.items()}
# The wordings a recipe may ask beside those (worldgen's --comparison-weight),
# apart for the same reason as MORE_QUESTIONS.
MORE_COMPARISONS: dict[str, list[str]] = _SEEN["more_comparisons"]
# Every wording a seen comparison may take: what a rule must recognise.
COMPARED: dict[str, list[str]] = {
    p: ws + MORE_COMPARISONS[p] for p, ws in COMPARISON_WORDINGS.items()
}
# The first hop of a chain: only predicates whose object is an entity can lead
# to a second fact ("the city where X lives" → that city's founding year).
CHAIN_LINKS: dict[str, list[str]] = _SEEN["chain_links"]
# The seen forms that deny a link ("{s} does not live in {o}.") and those
# that ask what is denied, by relation. Apart from SENTENCES and QUESTIONS:
# a rule that read a denial as a statement would take what is denied for
# what is so. Only the rule that knows "not" reads these (models/polarity.py).
NEGATED_SENTENCES: dict[str, list[str]] = _SEEN["negated_sentences"]
NEGATED_QUESTIONS: dict[str, list[str]] = _SEEN["negated_questions"]
# Seen wordings that name a second entity next to a sentence's subject or
# bridge, stating nothing about it; `{m}` is that name.
MENTIONS: dict[str, list[str]] = _SEEN["mentions"]
# Words a true source may open a sentence with that assert nothing
# ("Still, ", "In several accounts, "); each ends on its comma and space.
OPENERS: list[str] = _SEEN["openers"]
HEDGES: list[str] = _SEEN["hedges"]
# A year may be written in a date: `{m}` the month, `{d}` the day, `{D}` the
# day as an ordinal ("9th"), `{y}` the year. Month and day state nothing.
MONTHS: list[str] = _SEEN["months"]
DATES: list[str] = _SEEN["dates"]
# What a seen question may be led by ("I wonder: ") and close on in place of
# its question mark (", please?"); val's and ood's own are not here.
QUESTION_LEADS: list[str] = _SEEN["question_leads"]
QUESTION_CLOSES: list[str] = _SEEN["question_closes"]


def _capitalised(template: str) -> set[str]:
    return set(re.findall(r"\b[A-Z][a-z]+\b", re.sub(r"\{[so]\}", "", template)))


# A capitalised word a seen template, attribution or title writes ("Records",
# "It", "According", "Notes") is a template word, never a name: worlds' names
# are invented and spell none.
TEMPLATE_WORDS: frozenset[str] = frozenset(
    w
    for kind in (SENTENCES, ASKED)
    for templates in kind.values()
    for t in templates
    for w in _capitalised(t)
) | frozenset(
    w
    for t in [
        *(w for ws in COMPARED.values() for w in ws),
        *_SEEN["attributions"],
        *QUESTION_LEADS,
        *OPENERS,
        # A hedge may open a sentence: "About 1432 is the year ...".
        *(h.strip().capitalize() for h in HEDGES),
        # A date brings its month, and "On" where "In" stood before a year.
        *MONTHS,
        "On",
        *_SEEN["titles"],
        # A mention before the subject opens the sentence: "The one the ...".
        *(m[:1].upper() + m[1:] for m in _SEEN["mentions"]["before"]),
    ]
    for w in _capitalised(t.replace("{t}", "").replace("{x}", "").replace("{m}", ""))
)


# Every word a seen template writes, lowercased: a question opening on one
# opens on a template word ("Of", "Tell"), never on a name.
SEEN_WORDS: frozenset[str] = frozenset(
    w.lower()
    for t in [
        *(t for ts in SENTENCES.values() for t in ts),
        *(t for ts in ASKED.values() for t in ts),
        *(w for ws in COMPARED.values() for w in ws),
    ]
    for w in re.findall(r"[A-Za-z]+", re.sub(r"\{[so]\}", "", t))
)
