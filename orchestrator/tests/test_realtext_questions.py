"""Questions on real text: built from the Wikidata key with the wordings the
cores know, and judged answerable per subject, from what the texts state."""

from docta_orchestrator.realtext.questions import build
from docta_orchestrator.realtext.stated import Index


def city(q, label, years, born_here=()):
    return {"kind": "city", "qid": q, "label": label, "title": label,
            "facts": {"inception": years}, "born_here": list(born_here)}  # fmt: skip


def person(q, label, years, **links):
    return {"kind": "person", "qid": q, "label": label, "title": label,
            "facts": {"birth_year": years}, **links}  # fmt: skip


def article(q, *paragraphs):
    return {"qid": q, "title": q, "sections": [{"path": [q], "paragraphs": list(paragraphs)}]}


CITIES = [
    city("Q1", "Varna", [1749], born_here=["P1"]),
    city("Q2", "Brask", [1802]),
    city("Q3", "Tolm", [1749, 1750]),
    person("P1", "Ada Kel", [1950], born_in=["Q1"]),
]
ARTICLES = [
    article("Q1", "Varna was established in 1749. It lies on a river."),
    article("Q2", "Brask is a town on a hill."),
    article("Q3", "Tolm was founded in 1750."),
    article("P1", "Ada Kel was born in 1950 in Varna.", "In 1802 the mill burned."),
]


def by_body(questions):
    return {q["body"]: q for q in questions}


def test_a_value_counts_as_stated_in_the_own_article_or_next_to_the_name():
    index = Index(ARTICLES)
    assert index.states("Q1", "Varna", [1749])
    assert not index.states("Q2", "Brask", [1802])  # 1802 elsewhere, Brask not named
    other = article("P9", "Brask grew fast after 1802.")
    assert Index([*ARTICLES, other]).states("Q2", "Brask", [1802])


def test_retrieve_questions_use_seen_wordings_and_abstain_where_nothing_states():
    questions = [q for q in build(CITIES, ARTICLES, seed=0) if q["hops"] == 1]
    varna = next(q for q in questions if "Varna" in q["body"])
    assert varna["wording"] == "seen"
    assert any(w in varna["body"] for w in ("founded", "founding", "established"))
    assert (varna["answerable"], varna["answer"], varna["primitive"]) == (True, "1749", "retrieve")
    brask = next(q for q in questions if "Brask" in q["body"])
    assert (brask["answerable"], brask["answer"], brask["primitive"]) == (
        False, None, "spot_missing")  # fmt: skip
    assert brask["unanswerable"] == "natural" and "1802" in brask["missing"]
    assert brask["shape"] == "retrieve"


def test_any_stated_value_is_right_and_several_values_are_tagged():
    tolm = next(q for q in build(CITIES, ARTICLES, seed=0) if q["subjects"] == ["Q3"])
    assert tolm["values"] == ["1749", "1750"] and tolm["multi_valued"]
    assert tolm["answerable"]  # 1750 is stated


def test_a_chain_through_a_birthplace_is_a_new_wording():
    chain = next(q for q in build(CITIES, ARTICLES, seed=0) if q["hops"] == 2)
    assert "the city where Ada Kel was born" in chain["body"]
    assert (chain["wording"], chain["answer"], chain["answerable"]) == ("new", "1749", True)
    assert chain["primitive"] == "chain"


def test_compare_names_the_earlier_city_and_needs_both_years_stated():
    questions = [q for q in build(CITIES, ARTICLES, seed=0) if q["primitive"] in (
        "compare", "spot_missing") and " or " in q["body"]]  # fmt: skip
    answers = {frozenset(q["subjects"]): q for q in questions}
    assert answers[frozenset({"Q1", "Q2"})]["answerable"] is False  # Brask's year unstated
    # Varna 1749 against Tolm 1749 or 1750: overlapping values, no fair answer.
    assert frozenset({"Q1", "Q3"}) not in answers


def test_same_seed_gives_the_same_questions():
    assert build(CITIES, ARTICLES, seed=3) == build(CITIES, ARTICLES, seed=3)
    ids = [q["question_id"] for q in build(CITIES, ARTICLES, seed=3)]
    assert ids == sorted(set(ids))


def test_languages_ask_releases_and_designers_in_new_wordings():
    entities = [
        {"kind": "language", "qid": "L1", "label": "Brisk", "title": "Brisk",
         "facts": {"inception": [1995]}, "designed_by": ["P1"]},
        person("P1", "Ada Kel", [1950], designed=["L1"]),
    ]  # fmt: skip
    articles = [article("L1", "Brisk was designed by Ada Kel in 1995."),
                article("P1", "Ada Kel was born in 1950.")]  # fmt: skip
    bodies = by_body(build(entities, articles, seed=0))
    assert bodies["In what year was Brisk first released?"]["answer"] == "1995"
    chain = next(q for q in bodies.values() if "the designer of Brisk" in q["body"])
    assert (chain["answer"], chain["wording"]) == ("1950", "new")


def test_cities_sharing_a_label_are_asked_by_their_full_title():
    twins = [city("Q7", "Salem", [1626]), city("Q8", "Salem", [1842])]
    twins[0]["title"], twins[1]["title"] = "Salem, Massachusetts", "Salem, Oregon"
    texts = [article("Q7", "Salem was settled in 1626."), article("Q8", "Salem grew in 1842.")]
    bodies = [q["body"] for q in build(twins, texts, seed=0) if q["hops"] == 1]
    assert any("Salem, Massachusetts" in b for b in bodies)
    assert not any(b.endswith(" Salem?") for b in bodies)


def test_a_short_label_never_counts_as_named_elsewhere():
    # "J" in "Peter J. (May 1990)" names a person, not the language J.
    texts = [article("L2", "J is an array language."),
             article("P2", "Denning, Peter J. (May 1990) wrote on it.")]  # fmt: skip
    assert not Index(texts).states("L2", "J", [1990])


def test_a_chain_link_needs_a_sentence_that_says_it():
    index = Index([article("P3", "Jack Sock played for the University of Nebraska–Lincoln."),
                   article("Q9", "Lincoln is the capital of Nebraska.")])  # fmt: skip
    assert not index.links(("P3", "Jack Sock"), ("Q9", "Lincoln"), "born_in")
    born = Index([article("P3", "Sock was born in Lincoln, Nebraska.")])
    assert born.links(("P3", "Jack Sock"), ("Q9", "Lincoln"), "born_in")


def test_the_answer_given_is_a_value_the_texts_state():
    tolm = next(q for q in build(CITIES, ARTICLES, seed=0) if q["subjects"] == ["Q3"])
    assert tolm["answer"] == "1750"  # the key also has 1749, which no text states


# The hand check (2026-12-14) found 13 of 50 natural absences wrong: the
# article gives the event another year than the key (Gainesville "established
# in 1854", key 1853). The document is the source, so its year is the answer.
OFF_KEY = [city("Q5", "Gaines", [1853]), city("Q6", "Orvel", [1700])]
OFF_ARTICLES = [
    article("Q5", "Gaines was established in 1854 and named after a general."),
    article("Q6", "Orvel was settled in 1702.", "It was incorporated in 1755."),
]


def test_a_year_the_article_dates_the_event_with_is_the_answer_not_an_absence():
    gaines = next(q for q in build(OFF_KEY, OFF_ARTICLES, seed=0) if q["subjects"] == ["Q5"]
                  and q["hops"] == 1 and " or " not in q["body"])  # fmt: skip
    assert (gaines["answerable"], gaines["answer"]) == (True, "1854")
    assert gaines["answer_from"] == "text" and gaines["values"] == ["1853"]


def test_an_article_dating_the_event_with_several_years_is_flagged_unfair():
    orvel = next(q for q in build(OFF_KEY, OFF_ARTICLES, seed=0) if q["subjects"] == ["Q6"])
    # settled 1702, incorporated 1755, key 1700: no fair answer, no absence
    assert orvel["unfair"] and not orvel["answerable"]
    gaines = next(q for q in build(OFF_KEY, OFF_ARTICLES, seed=0) if q["subjects"] == ["Q5"])
    assert not gaines["unfair"]


def test_a_year_from_the_key_is_tagged_as_such_and_absence_needs_no_dated_event():
    questions = build(CITIES, ARTICLES, seed=0)
    varna = next(q for q in questions if q["subjects"] == ["Q1"])
    brask = next(q for q in questions if q["subjects"] == ["Q2"])
    assert varna["answer_from"] == "key" and brask["answer_from"] is None
    assert brask["unanswerable"] == "natural"  # "a town on a hill": nothing dated


def test_dated_reads_only_sentences_that_name_the_event():
    index = Index([article("Q7", "Lirr was founded in 1810.", "In 1900 a mill burned."),
                   article("P7", "Ada Pel (May 31, 1926 - 1992) was a poet.")])  # fmt: skip
    assert index.dated("Q7", "city") == ["1810"]
    assert index.dated("P7", "person") == ["1926"]


def test_only_a_sentence_naming_the_subject_gives_its_year_as_the_answer():
    ents = [person("P8", "Jef Snor", [1955]), city("Q8", "Mirl", [1700])]
    arts = [article("P8", "Jef Snor is an engineer.", "He studied physics (1978–1982)."),
            article("Q8", "Mirl lies on a river.", "A school was founded in 1900.")]  # fmt: skip
    index = Index(arts)
    assert index.dated("P8", "person") == []  # a range of study is no lifespan
    mirl = next(q for q in build(ents, arts, seed=0) if q["subjects"] == ["Q8"])
    assert mirl["unfair"]  # 1900 dates something, unnamed: neither answer nor absence
