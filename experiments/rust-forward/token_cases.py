"""Texts for the engine's token fixture: every branch of `words.py`, by hand.

Kept apart from fixture.py, which draws the sequences of the forward pass."""

from docta_train.dates import DATE_ROLES
from docta_train.words import ASKED, FIXED

WORDS = ("'", ",", ":", "?", "a", "and", "born", "earlier", "founded", "in", "is", "of",
         "on", "or", "the", "was", "which", "who", "year", "é", "–", "ɤ", "ƛ")  # fmt: skip
# (name, words, whole-name ranks): the three ways a core reads tokens today.
VOCABS = (
    ("plain", FIXED + WORDS, False),
    ("runs", FIXED + WORDS, True),
    ("roles", FIXED + WORDS + DATE_ROLES + (ASKED,), False),
)
ATLAS = ("Atlas of Varnelle", "Varnelle was founded in 1432 by Orlan Teste. The year is 1432.")
BRIDGES = ("Kelda Bridge", "Kelda Bridge and Dorn Bridge. Brask is a Bridge of Velmin.")
DATES = (
    "Days of Orlan",
    "Orlan was born on 3 July 1970. Brask: July 3, 1970. Or the 3rd of July. "
    "July of 1970, July the 3rd, 1970, July 3 and May 12345. On 21st March, 44 and June 7th 1999.",
)
ODD = (
    "É ² ١٢ and Abcé éAbc X_Abc Abc1 Abć",
    "‘Varnelle’ – founded in\x1c1432\x85or ⅷ ½ Ⅻ ǅ İ ß Σ.",
)
# (question, excerpts)
CASES = (
    ("Who founded Varnelle?", [ATLAS]),
    ("Varnelle or Brask: which was founded earlier?", [ATLAS]),
    ("Zorn or Brask: which was founded earlier?", [ATLAS]),
    ("When was Varnelle founded?", [ATLAS, BRIDGES]),
    ("Kelda Bridge or Dorn Bridge: which is earlier?", [BRIDGES]),
    ("Is Kelda  Bridge, Kelda\tBridge or Kelda-Bridge of the University of Velmin?", [BRIDGES]),
    ("Who of Aa, Bb, Cc, Dd, Ee and Ff was born in Aa?", [("Aa Bb", "Cc Dd Ee Ff Gg.")]),
    ("Which was founded earlier, Varnelle or Brask? Brask", [ATLAS, BRIDGES]),
    ("Which is earlier, Kelda Bridge or Dorn Bridge? Dorn Bridge", [BRIDGES]),
    ("Which was founded earlier, Varnelle or Brask? Zorn", [ATLAS]),
    ("Which was founded earlier, Varnelle or Brask? the Brask", [ATLAS]),
    ("Who was born on 3 July 1970?", [DATES]),
    ("In which year was Orlan born, July 1970 or 12 May?", [DATES, ATLAS]),
    ("  Who is É or Abcé?", [ODD]),
    ("Éa was founded in ² or ١٢?", [ODD, ("", "")]),
    ("", [ATLAS]),
    ("?", []),
    ("who is The Was of varnelle", [("the", "Was. The")]),
    ("Varnelle", [("Varnelle", "Varnelle")]),
    # For Read: a first source with nothing to point at, so the answer cites
    # the second; and numbers followed by capitalised words, copied alone.
    ("Who founded Varnelle?", [("Empty", ""), ATLAS]),
    ("Who is Kel?", [("Kel", "In 1432 Kel Dorn Varn was 12 Brask of 7 Teste.")]),
    # More than a small core reads whole: the last excerpts are left out.
    ("Who founded Varnelle?", [ATLAS, BRIDGES, DATES, ATLAS]),
    # Capitals a later Unicode gave to ɤ and ƛ: Python's tables do not know
    # them, so they are unknown words, whatever the engine's compiler knows.
    ("a \ua7cb \ua7dc ɤ?", [("\ua7cb", "x \ua7dc ƛ.")]),
)
