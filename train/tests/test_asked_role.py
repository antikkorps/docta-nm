"""The option a comparison asks about, read as one token wherever it is named.

Read is asked a comparison once per option, the option's name after the
question ("Of A or B, which lies higher? B"). Which of the two was asked
then rested on where names sit, and on a wording never read a core read the
first one named (experiments/comparison-wordings). With the role, the asked
option's words are `<asked>` in the question and in the excerpts.
"""

import pytest
from docta_orchestrator.models.templates import COMPARED
from docta_orchestrator.search import Hit
from docta_train.evaluate_data import Example
from docta_train.fit_read import fit_read
from docta_train.read_data import asked
from docta_train.read_model import CoreReadModel
from docta_train.reader import ReadPredictor, aligned
from docta_train.words import ASKED, Vocab, asked_option
from test_fit_read import TINY, examples

BOTH = Hit(
    "s1",
    "Notes on Varnelle",
    "Varnelle lies 300 metres above sea level. Brask lies 120 metres above sea level.",
    0.9,
)
PEOPLE = Hit(
    "s2", "Portrait of Orlan Teste", "Orlan Teste is 194 centimetres. Mira Vosk is 170.", 0.9
)
VAL = "Of Varnelle or Brask, which lies higher?"
WORDINGS = [t for ts in COMPARED.values() for t in ts]


PEOPLE_VAL = "Of Orlan Teste or Mira Vosk, who is taller?"
# Each world has its own names, as on real data: seen in one world only, no
# name becomes a word of the vocabulary.
OTHER_NAMES = [("Kelda", "Dorn", "Sorin", "Milto"), ("Ansel", "Pirn", "Ulva", "Roke")]


def renamed(text, a, b, c, d):
    swap = {"Varnelle": a, "Brask": b, "Orlan Teste": f"{a} {c}", "Mira Vosk": f"{b} {d}"}
    for old, fresh in swap.items():
        text = text.replace(old, fresh)
    return text


def world(k, own):
    """A world's examples: the two excerpts under val's wording, then every
    wording train may show."""
    out = []
    for hit, question in ((BOTH, f"{VAL} Brask"), (PEOPLE, f"{PEOPLE_VAL} Mira Vosk")):
        mine = Hit(hit.source_id, renamed(hit.title, *own), renamed(hit.body, *own), 0.9)
        out.append(Example(f"w{k}", "q", "train", renamed(question, *own), (mine,), True))
    asked = (t.format(s=own[0], o=own[1]) for t in WORDINGS)
    return out + [Example(f"w{k}", "q", "train", q, (), True) for q in asked]


def built(asked_role):
    examples = [e for k, own in enumerate(OTHER_NAMES) for e in world(k, own)]
    return Vocab.build(examples, 2, date_roles=True, asked_role=asked_role)


def names_of(tokens):
    return [t for t in tokens if t.startswith("<name") or t == ASKED]


def test_without_the_role_names_take_their_rank_in_the_question():
    vocab = built(False)
    assert ASKED not in vocab.words and not vocab.asked_role
    tokens = vocab.tokens(f"{VAL} Brask", [BOTH])
    assert names_of(tokens) == [
        "<name_1>",
        "<name_2>",
        "<name_2>",
        "<name_1>",
        "<name_1>",
        "<name_2>",
    ]


@pytest.mark.parametrize("asked", ["Brask", "Varnelle"])
def test_with_the_role_the_asked_option_is_one_token_everywhere(asked):
    tokens = built(True).tokens(f"{VAL} {asked}", [BOTH])
    # The other option takes the first rank whichever it is: no token says
    # which of the two was named first.
    first, second = (ASKED, "<name_1>") if asked == "Varnelle" else ("<name_1>", ASKED)
    # The question's two names and its option, the title, then the body's two.
    assert names_of(tokens) == [first, second, ASKED, first, first, second]


@pytest.mark.parametrize("asked", ["Orlan Teste", "Mira Vosk"])
def test_a_person_asked_is_the_role_on_both_words(asked):
    tokens = built(True).tokens(f"{PEOPLE_VAL} {asked}", [PEOPLE])
    role, other = [ASKED, ASKED], ["<name_1>", "<name_2>"]
    orlan, mira = (role, other) if asked == "Orlan Teste" else (other, role)
    # Question: Orlan Teste, Mira Vosk, the option. Title: Orlan Teste. Body: both.
    assert names_of(tokens) == [*orlan, *mira, *role, *orlan, *orlan, *mira]


@pytest.mark.parametrize("template", WORDINGS)
@pytest.mark.parametrize("asked", ["Varnelle", "Brask"])
def test_whatever_the_wording_both_options_read_the_same(template, asked):
    asked_first = asked == "Varnelle"
    question = f"{template.format(s='Varnelle', o='Brask')} {asked}"
    tokens = built(True).tokens(question, [BOTH])
    cut = tokens.index("<src>")
    two = [ASKED, "<name_1>"] if asked_first else ["<name_1>", ASKED]
    # In the question: the two names in their order, then the option.
    assert names_of(tokens[:cut]) == [*two, ASKED]
    assert tokens[cut - 1] == ASKED
    assert names_of(tokens[tokens.index("<body>") :]) == two


@pytest.mark.parametrize(
    ("question", "option"),
    [
        # A particle or a sign of the option is no name: "of", "-" stay words.
        ("Which opened earlier, Kelda Bridge or University of Velmin? University of Velmin",
         ["University", "Velmin"]),
        ("Of Varnelle or Saint-Malo, which lies higher? Saint-Malo", ["Saint", "Malo"]),
        # A word both options hold says nothing of which is asked.
        ("Of Kelda Bridge or Dorn Bridge, which opened earlier? Dorn Bridge", ["Dorn"]),
        # What follows the mark is an option only if the question named it.
        ("Is it Varnelle? Or which city lies higher", []),
        ("Of Varnelle or Brask, which lies higher? Sorin", []),
        ("Of Varnelle or Brask, which lies higher?  ", []),
        ("Tell me which of Varnelle or Brask lies higher. Brask", []),
    ],
)  # fmt: skip
def test_the_option_is_the_names_the_question_names_again(question, option):
    assert asked_option(question) == option


def test_the_writers_of_a_comparison_name_the_option_where_it_is_read():
    """Read's data (read_data.asked) and the loop (CoreReadModel.compare) both
    write "<question> <option>": the role is read from that, so they must agree."""
    world = {
        "entities": [{"id": "e1", "name": "Varnelle"}, {"id": "e2", "name": "Mira Vosk"}],
        "facts": [{"id": "f1", "subj": "e1", "obj": 300}, {"id": "f2", "subj": "e2", "obj": 120}],
    }
    question = {"primitive": "compare", "text": VAL.replace("Brask", "Mira Vosk"),
                "required_facts": ["f1", "f2"]}  # fmt: skip
    written = [q for q, _ in asked(question, world)]
    assert [asked_option(q) for q in written] == [["Varnelle"], ["Mira", "Vosk"]]

    class Recording:
        def __init__(self):
            self.questions = []

        def read(self, q, hits):
            self.questions.append(q)
            return ("1", "s1")

    reader = Recording()
    CoreReadModel(None, reader).compare(question["text"], ("Varnelle", "Mira Vosk"), [])
    assert reader.questions == written


@pytest.mark.parametrize(
    "question",
    [
        "How high does Varnelle lie, in metres?",
        "What is the elevation of the city where Brask lives?",
        "Varnelle or Brask: tell me which lies higher",
    ],
)
def test_a_question_with_no_option_reads_as_without_the_role(question):
    assert built(True).tokens(question, [BOTH]) == built(False).tokens(question, [BOTH])


def test_the_role_moves_no_other_id_and_a_saved_vocabulary_keeps_it():
    without, with_role = built(False), built(True)
    assert with_role.words[:-1] == without.words and with_role.words[-1] == ASKED
    assert Vocab(with_role.words).asked_role and not Vocab(without.words).asked_role


def test_tokens_stay_aligned_with_the_words_read_points_at():
    question = f"{VAL} Brask"
    tokens, words = built(True).tokens(question, [BOTH]), [w for w, _ in aligned(question, [BOTH])]
    assert len(tokens) == len(words)
    assert {words[at] for at, t in enumerate(tokens) if t == ASKED} == {"Brask"}


@pytest.mark.parametrize("asked_role", [True, False])
def test_a_core_is_served_reading_the_role_it_was_trained_with(tmp_path, asked_role):
    fit_read(examples("train", 16), examples("val", 4), tmp_path, TINY,
             epochs=1, batch=8, lr=3e-3, seed=0, asked_role=asked_role)  # fmt: skip
    served = ReadPredictor(tmp_path / "model.pt").vocab
    assert served.asked_role == asked_role
    assert (ASKED in served.tokens(f"{VAL} Brask", [BOTH])) == asked_role
