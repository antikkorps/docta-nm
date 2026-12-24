"""The engine's tokens against `words.py`, id by id.

`equal.py scalars ENGINE`: every Unicode scalar value in each place a
character can stand in the patterns, with a small vocabulary that holds
non-ASCII signs and reads date roles and the asked option.
`equal.py examples ENGINE CHECKPOINT EXAMPLES.jsonl [N]`: a trained core's
vocabulary on Evaluate examples (all of them, or the first N).
`equal.py asked ...`: the same, each question followed by one of its names
as Read's comparisons are ("...? Brask"), so the asked option is taken.
`equal.py texts ENGINE CHECKPOINT FILE...`: real text, each line of each
file (or each string of a JSONL file of articles) as an excerpt of a
question made of its first words.

Prints how many texts differ and the first few, with the scalar values
involved for `scalars`.
"""

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import torch
from docta_orchestrator.search import Hit
from docta_train.dates import DATE_ROLES
from docta_train.evaluate_data import read_examples
from docta_train.export_core import export
from docta_train.model import Config, CoreEvaluate
from docta_train.reading import readable
from docta_train.words import ASKED, FIXED, Vocab, name_runs

SIGNS = ("'", ",", "?", "a", "in", "of", "or", "the", "was", "é", "σ", "–", "’")
# Where a character can matter: alone, inside a word, on each side of a
# name (the word boundary), beside a number, and opening the question.
CONTEXTS = ("{c}", "ab{c}cd", "Abc{c} x", "x {c}Abc", "12{c}34", "{c} was Abc? Abc")


def core_file(folder: Path, vocab: list[str], config: Config) -> Path:
    """A core of random weights with this vocabulary: only its tokens are asked."""
    state = CoreEvaluate(config, len(vocab)).state_dict()
    torch.save({"config": config.__dict__, "vocab": vocab, "state": state}, folder / "c.pt")
    export(folder / "c.pt", folder / "core.bin")
    return folder / "core.bin"


def by_engine(engine: str, core: Path, asked: list[tuple[str, list[Hit]]]) -> list[list[int]]:
    lines = (
        # Raw UTF-8, as a program that asks the engine would send it.
        json.dumps(
            {"question": q, "excerpts": [{"title": h.title, "body": h.body} for h in hits]},
            ensure_ascii=False,
        )
        for q, hits in asked
    )
    run = subprocess.run(
        [engine, "tokens", str(core)], input="\n".join(lines) + "\n",
        capture_output=True, encoding="utf-8",
    )  # fmt: skip
    if run.returncode != 0:
        raise SystemExit(f"engine failed: {run.stderr.strip()[:300]}")
    return [json.loads(line) for line in run.stdout.split("\n") if line]


def compare(engine: str, core: Path, vocab: Vocab, max_len: int, asked: list) -> list[int]:
    """Indexes of the texts whose ids differ."""
    ours = by_engine(engine, core, asked)
    theirs = [vocab.encode(q, readable(q, hits, max_len)) for q, hits in asked]
    if len(ours) != len(theirs):
        raise SystemExit(f"{len(ours)} answers for {len(theirs)} texts")
    return [k for k, (a, b) in enumerate(zip(ours, theirs, strict=True)) if a != b]


def lowering(engine: str, folder: Path) -> None:
    """`str.lower` on every scalar value: the vocabulary holds every
    character and every lowercase form, so a character alone gets the id of
    whatever it is lowered to. A first version held only the forms Python
    lowers to, and so could not see the engine lowering a character Python
    leaves as it is (55 did)."""
    points = [c for c in range(0x110000) if not 0xD800 <= c <= 0xDFFF and not chr(c).isascii()]
    forms = {chr(c) for c in points} | {chr(c).lower() for c in points}
    words = [*FIXED, "a", *sorted(forms)]
    config = Config(d_model=2, layers=1, heads=1, ff=2, max_len=8, local_heads=0)
    core = core_file(folder, words, config)
    asked = [(f"a {chr(c)}", []) for c in points]
    differ = compare(engine, core, Vocab(words), config.max_len, asked)
    some = " ".join(f"U+{points[k]:04X}" for k in differ[:12])
    print(f"lowering: {len(differ)} of {len(points)} scalar values differ; first: {some}")


def scalars(engine: str, folder: Path) -> None:
    words = [*FIXED, *SIGNS, *DATE_ROLES, ASKED]
    config = Config(d_model=8, layers=1, heads=2, ff=8, max_len=32, local_heads=1)
    for runs in (False, True):
        config = Config(**{**config.__dict__, "name_runs": runs})
        core = core_file(folder, words, config)
        points = [c for c in range(0x110000) if not 0xD800 <= c <= 0xDFFF]
        bad: set[int] = set()
        for context in CONTEXTS:
            asked = [
                (context.format(c=chr(c)), [Hit("s", chr(c), f"x{chr(c)} Abc", 0.5)])
                for c in points
            ]
            differ = compare(engine, core, Vocab(words, runs), config.max_len, asked)
            bad.update(points[k] for k in differ)
            print(f"  name_runs {runs}, {context!r}: {len(differ)} of {len(points)} differ")
        some = " ".join(f"U+{c:04X}" for c in sorted(bad)[:12])
        print(f"name_runs {runs}: {len(bad)} scalar values differ somewhere; first: {some}")


def trained(checkpoint: str, folder: Path) -> tuple[Path, Vocab, int]:
    saved = torch.load(checkpoint, weights_only=True)
    config = Config(**saved["config"])
    core = core_file(folder, list(saved["vocab"]), config)
    return core, Vocab(saved["vocab"], config.name_runs), config.max_len


def report(name: str, asked: list, differ: list[int]) -> None:
    print(f"{name}: {len(differ)} of {len(asked)} texts differ")
    for k in differ[:3]:
        print(f"  {asked[k][0][:80]!r}")


def strings(value) -> list[str]:
    """Every string held anywhere in a JSON value."""
    if isinstance(value, str):
        return [value]
    inner = value.values() if isinstance(value, dict) else value if isinstance(value, list) else ()
    return [text for item in inner for text in strings(item)]


def lines_of(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    if path.suffix == ".jsonl":
        rows = (json.loads(line) for line in text.split("\n") if line)
        return [t for row in rows for t in strings(row) if t.strip()]
    return [t for t in text.split("\n") if t.strip()]


def pieces(path: str, most: int = 80) -> list[str]:
    """The lines of a file in pieces of at most `most` words, spaces kept as
    written: a longer excerpt would not fit a core and never be compared."""
    out = []
    for line in lines_of(Path(path)):
        parts = re.findall(r"\S+\s*", line)
        out += ["".join(parts[k : k + most]) for k in range(0, len(parts), most)]
    return out


def with_option(question: str) -> str:
    """The question as Read gets a comparison: one of its names said again."""
    runs = name_runs(question, True)
    return f"{question} {' '.join(runs[-1])}" if runs else question


def main(argv: list[str]) -> None:
    mode, engine, rest = argv[0], argv[1], argv[2:]
    with tempfile.TemporaryDirectory() as folder:
        if mode == "scalars":
            lowering(engine, Path(folder))
            return scalars(engine, Path(folder))
        core, vocab, max_len = trained(rest[0], Path(folder))
        if mode in ("examples", "asked"):
            examples = list(read_examples(Path(rest[1])))[: int(rest[2]) if len(rest) > 2 else None]
            said = with_option if mode == "asked" else str
            asked = [(said(e.question), list(e.excerpts)) for e in examples]
            return report(rest[1], asked, compare(engine, core, vocab, max_len, asked))
        for path in rest[1:]:
            asked = [
                (" ".join(t.split()[:6]) + "?", [Hit("s", t[:40], t, 0.5)]) for t in pieces(path)
            ]
            whole = sum(1 for q, hits in asked if readable(q, hits, max_len))
            report(path, asked, compare(engine, core, vocab, max_len, asked))
            print(f"  read whole by the core: {whole} of {len(asked)}")


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("scalars", "examples", "asked", "texts"):
        raise SystemExit(__doc__)
    main(sys.argv[1:])
