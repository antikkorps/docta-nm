"""Word tokens for the Evaluate core: the templates' words, and names by rank.

Read byte by byte, the core never learned to tie "population" in a question to
"inhabitants" in an excerpt: even single-hop questions stayed near chance.
Words make that tie a matter of a few embeddings. The vocabulary comes from the
training split only, never from an outside file: a word is kept when it shows
up in enough worlds, which the templates' words do and invented names never do
(on 20,000 worlds, 100 words and 3 signs reach 20 worlds, no name does: 114
tokens with the special ones, 97 before the sentence grammar). Worldgen's name
exclusion list must keep names apart from those words, or a name such as "Was"
would read as `was`. A name of the question becomes its rank there, so the core
sees where each one recurs without ever reading its spelling. Other names share
one <name> token: giving each its own rank by order of appearance was tried and
changed nothing on 20,000 worlds (73.1% against 74.2% on balanced val, chains
unmoved).
"""

from collections import defaultdict
from collections.abc import Iterable, Sequence

from docta_orchestrator.search import Hit

from docta_train.evaluate_data import Example
from docta_train.reading import WORD
from docta_train.shortcut import NAME, corpus

SPECIAL = ("<pad>", "<cls>", "<unk>", "<num>", "<name>", "<src>", "<body>", "<stop>")
MAX_NAMES = 4  # a comparison of two people names four words
RANKS = tuple(f"<name_{k}>" for k in range(1, MAX_NAMES + 1))
FIXED = SPECIAL + RANKS
MIN_WORLDS = 20  # see the module docstring: templates' words pass, names never do
PAD = 0
# Fixed ids: the model numbers sentences from them, whatever the vocabulary.
SRC, BODY, STOP = (SPECIAL.index(t) for t in ("<src>", "<body>", "<stop>"))


def names(question: str) -> list[str]:
    """Capitalised words of the question except its opening one ("Who", "In").

    Relies on worldgen: every question template opens with a question word, and
    names are ASCII syllables with one capital, which both NAME and WORD match."""
    question = question.strip()
    return [m.group() for m in NAME.finditer(question) if m.start() > 0]


def name_runs(question: str) -> list[list[str]]:
    """The question's names grouped into whole names: capitalised words with
    only spaces between them ("Kelda Bridge"). A lowercase particle splits a
    name in two ("University of Velmin"): kept simple for a first test."""
    question = question.strip()
    runs: list[list[str]] = []
    last = None
    for m in (m for m in NAME.finditer(question) if m.start() > 0):
        if last is not None and question[last.end() : m.start()].isspace():
            runs[-1].append(m.group())
        else:
            runs.append([m.group()])
        last = m
    return runs


def rank(n: int) -> str:
    return RANKS[min(n, MAX_NAMES - 1)]


def ranks_by_run(question: str) -> dict[str, str]:
    """Each word takes its whole name's rank, so a part of the name seen alone
    keeps it; a word two names share ("Bridge") tells them apart no more."""
    of_run: dict[tuple[str, ...], str] = {}
    out: dict[str, str] = {}
    for run in name_runs(question):
        r = of_run.setdefault(tuple(run), rank(len(of_run)))
        for word in run:
            out[word] = r if out.get(word, r) == r else "<name>"
    return out


def units(e: Example) -> list[tuple[str, str]]:
    """(unit, text) pairs for counting where a word appears: the world, or
    for a delexicalised example each excerpt's own article."""
    texts = [(e.world_id, e.question)]
    delex = corpus(e) == "delex"
    for h in e.excerpts:
        unit = f"{e.world_id}:{h.source_id.split(':')[0]}" if delex else e.world_id
        texts.append((unit, f"{h.title} {h.body}"))
    return texts


class Vocab:
    def __init__(self, words: Sequence[str], name_runs: bool = False):
        if tuple(words[: len(FIXED)]) != FIXED:
            raise ValueError("vocabulary without the current special tokens")
        self.words = tuple(words)
        self.index = {w: i for i, w in enumerate(self.words)}
        self.name_runs = name_runs

    @classmethod
    def build(cls, examples: Iterable[Example], min_worlds: int = MIN_WORLDS) -> "Vocab":
        """Lowercased words and signs seen in at least `min_worlds` worlds.
        In the delexicalised corpus an article counts as a world: its three
        worlds per split hold thousands of articles, each its own text."""
        worlds: dict[str, set[str]] = defaultdict(set)
        for e in examples:
            for unit, text in units(e):
                for w in WORD.findall(text):
                    worlds[w.lower()].add(unit)
        kept = sorted(w for w, seen in worlds.items() if len(seen) >= min_worlds)
        return cls(FIXED + tuple(w for w in kept if not w.isdigit() and w != "."))

    def tokens(self, question: str, excerpts: Iterable[Hit]) -> list[str]:
        ranks: dict[str, str] = ranks_by_run(question) if self.name_runs else {}
        for name in [] if self.name_runs else names(question):
            ranks.setdefault(name, rank(len(ranks)))
        opener = next(iter(WORD.findall(question)), "")
        if opener.lower() not in self.index and opener not in ranks:
            # Held-out questions open with words train never saw ("When"):
            # capitalised, they would pass for a name.
            ranks[opener] = "<unk>"
        out = ["<cls>", *self.words_of(question, ranks)]
        for hit in excerpts:
            out += ["<src>", *self.words_of(hit.title, ranks)]
            out += ["<body>", *self.words_of(hit.body, ranks)]
        return out

    def words_of(self, text: str, ranks: dict[str, str]) -> list[str]:
        return [self.token(w, ranks) for w in WORD.findall(text)]

    def token(self, word: str, ranks: dict[str, str]) -> str:
        if word.isdigit():
            return "<num>"
        if word == ".":
            return "<stop>"
        if word in ranks:
            return ranks[word]
        if word.lower() in self.index:
            return word.lower()
        return "<name>" if word[0].isupper() else "<unk>"

    def encode(self, question: str, excerpts: Iterable[Hit]) -> list[int]:
        return [self.index[t] for t in self.tokens(question, excerpts)]
