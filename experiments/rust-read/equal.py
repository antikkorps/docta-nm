"""The engine's Read core against `ReadPredictor`.

`equal.py core ENGINE CHECKPOINT EXAMPLES.jsonl [N]`: N examples drawn by a
fixed seed (2,000 by default), each asked of both pointers, a comparison
asked as it is and, when it compares, with each of its names said again.
Prints the answers that differ, with the gap between PyTorch's two best
scores there, what the sample holds, the largest difference of scores over
every token, and the engine's time. PyTorch is not timed here: the script
runs its model twice an asking (`compare.py` times a pass like for like).
`equal.py copies ENGINE`: what is copied at a word, without a trained core:
every Unicode scalar value as the word pointed at, inside a name and after
one, Python's `extract` against the engine.
"""

import json
import random
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import torch
from docta_orchestrator.search import Hit
from docta_train.evaluate_data import read_examples
from docta_train.export_core import export
from docta_train.model import Config, pad_batch
from docta_train.reader import CoreRead, ReadPredictor, aligned, candidates, extract
from docta_train.reading import readable
from docta_train.words import FIXED, Vocab, name_runs


def engine(binary: str, command: str, core: Path, lines: list[str]) -> tuple[list, float]:
    start = time.perf_counter()
    run = subprocess.run(
        [binary, command, str(core)], input="\n".join(lines) + "\n",
        capture_output=True, encoding="utf-8",
    )  # fmt: skip
    if run.returncode != 0:
        raise SystemExit(f"engine {command} failed: {run.stderr.strip()[:300]}")
    out = [json.loads(line) for line in run.stdout.split("\n") if line]
    if len(out) != len(lines):
        raise SystemExit(f"{len(out)} answers for {len(lines)} questions")
    return out, time.perf_counter() - start


def line(question: str, hits, bridge: bool) -> str:
    said = [{"source_id": h.source_id, "title": h.title, "body": h.body} for h in hits]
    asked = {"question": question, "excerpts": said, "bridge": bridge}
    return json.dumps(asked, ensure_ascii=False)


def askings(question: str) -> list[str]:
    """The question as the loop gives it to Read: as it is, and for a
    comparison each of its names said again in turn (`read_model.py`)."""
    runs = name_runs(question, True) if " or " in question else []
    said = {" ".join(run) for run in runs}
    return [question, *(f"{question} {option}" for option in sorted(said))]


def shapes(k: int, excerpts: tuple) -> list[tuple]:
    """The excerpts as searched; and for one example in ten, also none (no
    body word to point at) and four times over (more than a core reads, so
    the last are left out): `val` alone holds neither case."""
    return [excerpts, (), excerpts * 4] if k % 10 == 0 else [excerpts]


def by_pytorch(reader: ReadPredictor, question: str, hits, bridge: bool):
    """The answer, the candidates' scores, and the gap between the two best."""
    read = readable(question, hits, reader.config.max_len)
    ids, pad = pad_batch([reader.vocab.encode(question, read)])
    with torch.no_grad():
        scores = reader.model(ids, pad, torch.tensor([bridge]))[0]
    allowed = candidates(ids)[0]
    best = scores[allowed].topk(min(2, int(allowed.sum()))).values.tolist()
    gap = best[0] - best[1] if len(best) == 2 else float("inf")
    found = reader.point(question, hits, bridge)
    return (list(found) if found else None), scores.tolist(), len(read) < len(hits), gap


def kinds(answers: list, cut: list[bool]) -> str:
    """What the sample holds, so that "0 differ" says of what."""
    texts = [a[0] for a in answers if a]
    numbers = sum(t.isdigit() for t in texts)
    names = sum(" " in t for t in texts)
    nothing = len(answers) - len(texts)
    return (
        f"{numbers} numbers, {names} names of several words, {len(texts) - numbers - names} "
        f"other words, {nothing} with no answer; {sum(cut)} with an excerpt left unread"
    )


def core(binary: str, checkpoint: str, examples: str, n: int, folder: Path) -> None:
    torch.set_num_threads(1)
    reader = ReadPredictor(Path(checkpoint))
    export(Path(checkpoint), folder / "core.bin")
    drawn = list(read_examples(Path(examples)))
    random.Random(0).shuffle(drawn)
    asked = [
        (q, hits, b)
        for k, e in enumerate(drawn[:n])
        for hits in shapes(k, e.excerpts)
        for q in askings(e.question)
        for b in (False, True)
    ]
    lines = [line(*one) for one in asked]
    answers, spent = engine(binary, "read", folder / "core.bin", lines)
    scores, _ = engine(binary, "scores", folder / "core.bin", lines)
    theirs = [by_pytorch(reader, *one) for one in asked]
    largest, differ = 0.0, []
    for k, (found, expected, _, gap) in enumerate(theirs):
        # Every token's score, not only the candidates'.
        largest = max([largest, *(abs(a - b) for a, b in zip(scores[k], expected, strict=True))])
        if answers[k] != found:
            differ.append((gap, asked[k][2], answers[k], found))
    print(f"{checkpoint}: {len(asked)} askings; answers that differ {len(differ)}")
    for gap, bridge, ours, expected in differ[:5]:
        print(f"  bridge {bridge}: engine {ours}, PyTorch {expected}, two best {gap:.1e} apart")
    print(f"  {kinds([t[0] for t in theirs], [t[2] for t in theirs])}")
    print(f"  largest difference of scores {largest:.2e}")
    each = 1000 * spent / len(asked)
    print(f"  engine, ms an asking, its start and the core's loading counted: {each:.2f}")


def copies(binary: str, folder: Path) -> None:
    words = [*FIXED, ",", "a", "x"]
    config = Config(d_model=2, layers=1, heads=1, ff=2, max_len=24, local_heads=0)
    state = CoreRead(config, len(words)).state_dict()
    saved = {"kind": "read", "config": config.__dict__, "vocab": words, "state": state}
    torch.save(saved, folder / "c.pt")
    export(folder / "c.pt", folder / "core.bin")
    vocab = Vocab(words)
    points = [c for c in range(0x110000) if not 0xD800 <= c <= 0xDFFF]
    # The character alone, inside a name, and as the words that follow one.
    bodies = [
        f"{chr(c)} Kel {chr(c)} Dorn{chr(c)} {chr(c)}a, Kel {chr(c)}{chr(c)} x" for c in points
    ]
    hits = [[Hit("s1", "T", body, 0.5)] for body in bodies]
    ours, _ = engine(binary, "copies", folder / "core.bin", [line("a", h, False) for h in hits])
    bad = []
    for c, hit, got in zip(points, hits, ours, strict=True):
        ids, _ = pad_batch([vocab.encode("a", hit)])
        spoken = aligned("a", hit)
        allowed = candidates(ids)[0].tolist()
        expected = [[at, *extract(spoken, at)] for at, ok in enumerate(allowed) if ok]
        if got != expected:
            bad.append(c)
    some = " ".join(f"U+{c:04X}" for c in bad[:12])
    print(f"copies: {len(bad)} of {len(points)} scalar values differ; first: {some}")


if __name__ == "__main__":
    short = len(sys.argv) < 3 or (sys.argv[1] == "core" and len(sys.argv) < 5)
    if short or sys.argv[1] not in ("core", "copies"):
        raise SystemExit(__doc__)
    with tempfile.TemporaryDirectory() as tmp:
        if sys.argv[1] == "copies":
            copies(sys.argv[2], Path(tmp))
        else:
            n = int(sys.argv[5]) if len(sys.argv) > 5 else 2000
            core(sys.argv[2], sys.argv[3], sys.argv[4], n, Path(tmp))
