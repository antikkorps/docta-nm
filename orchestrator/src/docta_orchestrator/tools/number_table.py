"""A language's number words, read from its table.

The table (tools/numbers/<language>.txt) is plain text a person can read
and correct. How a language says its numbers is the language's own, so none
of it is in code: the same code reads every table. A table holds no fact of
any world; that "six" is 6 is the language.
"""

from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from functools import cache
from pathlib import Path
from types import MappingProxyType

TABLES = Path(__file__).with_name("numbers")
KINDS = ("cardinal", "ordinal")
TIMES = ("times", "times-alone")
# A table writes out every number below it: where languages differ most
# ("quatre-vingt-dix-sept"), nothing is left to a rule.
LISTED = 100

Number = tuple[int, str]  # (value, kind)
Entry = tuple[str, int, str]  # (kind, value, words as read)


@dataclass(frozen=True)
class Multiplier:
    value: int
    alone: bool  # its count of one is never said: "cent", not "un cent"
    words: frozenset[str]


@dataclass(frozen=True)
class Table:
    values: Mapping[str, Number]  # words as read -> the number they say
    written: Mapping[Number, str]  # a number -> the first form its table gives
    multipliers: tuple[Multiplier, ...]  # the largest first
    fillers: frozenset[str]


def normal(words: str) -> str:
    """As read: lower case, a hyphen as a space, one space between words.
    "Twenty-one" and "twenty one" are the same words."""
    return " ".join(words.lower().replace("-", " ").split())


def _entries(path: Path) -> Iterator[Entry]:
    lines = path.read_text(encoding="utf-8").splitlines()
    for at, line in enumerate(lines, start=1):
        if not line.strip() or line.startswith("#"):
            continue
        kind, _, rest = line.partition(" ")
        if kind == "filler":
            rest = f"0 {rest}"  # a filler says no value
        value, _, words = rest.partition(" ")
        known = kind in (*KINDS, *TIMES, "filler")
        if not (known and value.isascii() and value.isdigit() and words.strip()):
            raise ValueError(f"{path.name}:{at}: not an entry: {line!r}")
        yield kind, int(value), words.strip()


def _numbers(path: Path, entries: list[Entry]) -> tuple[dict[str, Number], dict[Number, str]]:
    values: dict[str, Number] = {}
    written: dict[Number, str] = {}
    for kind, value, words in entries:
        number = (value, kind)
        if values.setdefault(normal(words), number) != number:
            raise ValueError(f"{path.name}: {words!r} says two numbers")
        written.setdefault(number, words)
    for kind, first in zip(KINDS, (0, 1), strict=True):
        missing = [n for n in range(first, LISTED) if (n, kind) not in written]
        if missing:
            raise ValueError(f"{path.name}: no {kind} for {missing[0]}")
    return values, written


def _multipliers(entries: list[Entry]) -> tuple[Multiplier, ...]:
    words: dict[int, set[str]] = {}
    for _, value, word in entries:
        words.setdefault(value, set()).add(normal(word))
    alone = {value for kind, value, _ in entries if kind == "times-alone"}
    found = [Multiplier(v, v in alone, frozenset(ws)) for v, ws in words.items()]
    return tuple(sorted(found, key=lambda m: -m.value))


def load_table(path: Path) -> Table:
    """The table at `path`; ValueError, naming the file, when it cannot be
    read as one: a table half understood would convert wrongly in silence."""
    entries = list(_entries(path))
    values, written = _numbers(path, [e for e in entries if e[0] in KINDS])
    multipliers = _multipliers([e for e in entries if e[0] in TIMES])
    fillers = frozenset(normal(words) for kind, _, words in entries if kind == "filler")
    single = [w for m in multipliers for w in m.words] + list(fillers)
    odd = [w for w in single if " " in w or w in values]
    if odd:
        raise ValueError(f"{path.name}: {odd[0]!r} must be one word, and no number")
    return Table(MappingProxyType(values), MappingProxyType(written), multipliers, fillers)


@cache
def table_for(language: str) -> Table:
    """The table shipped for a language ("en", "fr")."""
    return load_table(TABLES / f"{language}.txt")
