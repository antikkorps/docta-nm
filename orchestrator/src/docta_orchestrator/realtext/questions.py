"""Questions on the frozen real text, from the Wikidata answer key
(written by `docta_orchestrator.realtext.probe`).

The wordings are the ones the cores learned on the invented worlds where a
real relation has one (a founding, a birth year), so a drop in score is a
drop in reading, not in parsing the question. Links the worlds never had (a
birthplace, a language's release, its designer) get new wordings, and each
question says which it uses. Whether a question is answerable is judged on
the texts (see stated.py), never assumed from the key.
"""

import random
from collections import Counter
from itertools import combinations

from docta_orchestrator.models.templates import COMPARISONS, QUESTIONS
from docta_orchestrator.realtext.entities import SCHEMA
from docta_orchestrator.realtext.stated import YEAR, Index, variants

# (kind, fact) → seen question predicate, or None for a new wording below.
ASKED = {("city", "inception"): "founded_in", ("person", "birth_year"): "born_in",
         ("language", "inception"): None}  # fmt: skip
RELEASED = "In what year was {s} first released?"
RELEASED_EARLIER = "Which was released earlier, {s} or {o}?"
# The first hop of a chain: the link, the entity it leads to, its wording.
CHAINS = {"born_in": "the city where {s} was born", "designed_by": "the designer of {s}"}
NOUN = {"inception": "founding or release year", "birth_year": "birth year"}
DATED = 3  # distinct years the later article needs to bound its start
UNFAIR = (None, "unfair")


def build(entities: list[dict], articles: list[dict], seed: int = 0) -> list[dict]:
    """Every retrieve and chain question the key allows, and up to one
    comparison per entity of each kind, numbered in a fixed order."""
    rng, index = random.Random(seed), Index(articles)
    entities = named(entities)
    known = {e["qid"]: e for e in entities}
    out = [q for e in entities for q in retrieve(e, index, rng)]
    out += [q for e in entities for q in chains(e, known, index, rng)]
    for kind in ("city", "language"):
        out += compare([e for e in entities if e["kind"] == kind], index, rng)
    return [{"schema": SCHEMA, "type": "question", "question_id": f"q{i:05d}", **q}
            for i, q in enumerate(out)]  # fmt: skip


def named(entities: list[dict]) -> list[dict]:
    """Each entity with the name a question gives it: its label, or its full
    title when another entity shares the label (two Salems)."""
    count = Counter(e["label"] for e in entities)
    return [{**e, "name": e["title"] if count[e["label"]] > 1 else e["label"]} for e in entities]


def asked(e: dict) -> tuple[str, list[int]] | None:
    """The year fact a question asks about this entity, if it has one."""
    for (kind, fact), _ in ASKED.items():
        if e["kind"] == kind and e["facts"].get(fact):
            return fact, e["facts"][fact]
    return None


def asked_fact(e: dict) -> tuple[str, list[int]]:
    """`asked(e)` where the caller already kept only entities that have one."""
    found = asked(e)
    if found is None:
        raise ValueError(f"{e['qid']} has no year fact to ask about")
    return found


def wording(e: dict, subject: str, rng: random.Random) -> tuple[str, bool]:
    """The question for `e`'s year fact about `subject`, and whether seen."""
    pred = ASKED[(e["kind"], asked_fact(e)[0])]
    if pred is None:
        return RELEASED.format(s=subject), False
    return rng.choice(QUESTIONS[pred]).format(s=subject), True


def retrieve(e: dict, index: Index, rng: random.Random) -> list[dict]:
    found = asked(e)
    if found is None:
        return []
    fact, years = found
    said = judged(index, e)
    body, seen = wording(e, e["name"], rng)
    gap = f"no text states the {NOUN[fact]} of {e['name']}"
    return [question(body, 1, "retrieve", said, years, [e["qid"]], seen, gap)]


def judged(index: Index, e: dict) -> tuple[str | None, str | None]:
    """The answer the texts give for `e`'s year and where it comes from: the
    key's value where stated, else the one year the article dates the event
    with ("text"). (None, None) is a natural absence: nothing dates it.
    UNFAIR: several years date it and none is the key's, so neither an
    answer nor an absence would be fair; the probe drops it after tagging."""
    stated = index.stated(e["qid"], e["name"], asked_fact(e)[1])
    if stated is not None:
        return stated, "key"
    dated = index.dated(e["qid"], e["kind"])
    if not dated:
        return None, None
    # The article's year becomes the answer only from a sentence naming the
    # subject ("A school was founded in 1900" dates something else).
    names = variants(e["name"]) if e["kind"] == "person" else [e["name"]]
    named_years = index.dated(e["qid"], e["kind"], names)
    return (dated[0], "text") if named_years == dated and len(dated) == 1 else UNFAIR


def chains(e: dict, known: dict, index: Index, rng: random.Random) -> list[dict]:
    """A chain through a single link only: with two designers, "the
    designer of X" names no one in particular."""
    out = []
    for link, phrase in CHAINS.items():
        targets = [known[q] for q in e.get(link, []) if q in known]
        if len(targets) != 1 or asked(targets[0]) is None:
            continue
        target = targets[0]
        body, _ = wording(target, phrase.format(s=e["name"]), rng)
        hop = index.links((e["qid"], e["label"]), (target["qid"], target["label"]), link)
        said = judged(index, target) if hop else (None, None)
        gap = f"no text ties {e['name']} to {target['name']} and states its year"
        out.append(question(body, 2, "chain", said, asked_fact(target)[1],
                            [e["qid"], target["qid"]], False, gap))  # fmt: skip
    return out


def compare(group: list[dict], index: Index, rng: random.Random) -> list[dict]:
    """As many pairs as entities, among those whose years cannot overlap
    whatever value is right: with 1749 against 1749 or 1750 no answer is
    fair."""
    pairs = [(a, b) for a, b in combinations(group, 2) if apart(a, b)]
    out = []
    for a, b in rng.sample(pairs, min(len(group), len(pairs))):
        first = (a if max(asked_fact(a)[1]) < min(asked_fact(b)[1]) else b)["name"]
        seen = a["kind"] == "city"
        template = COMPARISONS["founded_in"] if seen else RELEASED_EARLIER
        unstated = [x for x in (a, b) if not index.states(x["qid"], x["name"], asked_fact(x)[1])]
        gap = f"no text states the year of both {a['name']} and {b['name']}"
        body = template.format(s=a["name"], o=b["name"])
        # A year the text gives otherwise than the key makes the order unsure.
        dated = any(index.dated(x["qid"], x["kind"]) for x in unstated)
        said = UNFAIR if dated else (None, None) if unstated else (first, "key")
        out.append(question(body, 1, "compare", said, [first],
                            [a["qid"], b["qid"]], seen, gap))  # fmt: skip
    return out


def apart(a: dict, b: dict) -> bool:
    ya, yb = asked(a), asked(b)
    return bool(ya and yb) and (max(ya[1]) < min(yb[1]) or max(yb[1]) < min(ya[1]))


def question(body, hops, primitive, said, values, subjects, seen, gap) -> dict:
    """One record; `said` is the answer the texts give, or None, and where it
    comes from (the key's value or the article's own year). An
    unanswerable question exports spot_missing, as in the worlds, and keeps
    the key's value in `missing` for the hand check; `shape` keeps what it
    asks either way, for scores by shape."""
    stated, source = said
    values, answerable = [str(v) for v in values], stated is not None
    return {
        "body": body, "hops": hops, "shape": primitive,
        "primitive": primitive if answerable else "spot_missing",
        "answerable": answerable, "answer": stated,
        "answer_from": source if answerable else None, "unfair": source == "unfair",
        "values": values, "multi_valued": len(values) > 1, "subjects": subjects,
        "wording": "seen" if seen else "new",
        "unanswerable": None if answerable else "natural",
        "missing": None if answerable else f"{gap} (key: {', '.join(values)})",
    }  # fmt: skip


def order_readable(q: dict, entities: dict, index: Index) -> bool:
    """Whether a reader can tell a comparison's order without both exact
    years: the later entity's article dates several events, none before the
    earlier one's year, and the earlier one's article dates something by
    then (Newsqueak "early 1980s" against an AMOS article dated from 1990
    on). One late date says nothing of where an entity starts."""
    first, later = sorted(q["subjects"], key=lambda s: entities[s]["name"] != q["values"][0])
    years = [[int(m.group(1)) for s in index.own.get(x, []) for m in YEAR.finditer(s)]
             for x in (first, later)]  # fmt: skip
    known = max(asked_fact(entities[first])[1])
    dated = len(set(years[1])) >= DATED
    return dated and bool(years[0]) and min(years[1]) > known and min(years[0]) <= known
