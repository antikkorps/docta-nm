"""Writes the engine's Read fixture: a tiny Read core of random weights, and
for each hand-written case and each pointer what `ReadPredictor` answers,
the scores behind it, and what `extract` copies at every body word (random
weights point anywhere, so the copy is checked at each place it could be).

`uv run python experiments/rust-read/fixture.py engine/tests/fixtures`
"""

import json
import sys
from pathlib import Path

import torch
from docta_orchestrator.search import Hit
from docta_train.export_core import export
from docta_train.model import Config, pad_batch
from docta_train.reader import CoreRead, ReadPredictor, aligned, candidates, extract
from docta_train.reading import readable

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "rust-forward"))
from token_cases import CASES, VOCABS  # noqa: E402

WORDS = VOCABS[2][1]
CONFIG = Config(d_model=16, layers=2, heads=4, ff=32, max_len=64, local_heads=2, overlap=True)


def row(reader: ReadPredictor, question: str, hits: list[Hit], bridge: bool) -> dict:
    read = readable(question, hits, CONFIG.max_len)
    ids, pad = pad_batch([reader.vocab.encode(question, read)])
    scores = reader.model(ids, pad, torch.tensor([bridge]))[0].tolist()
    words = aligned(question, read)
    allowed = candidates(ids)[0].tolist()
    copies = {at: extract(words, at) for at, ok in enumerate(allowed) if ok}
    found = reader.point(question, hits, bridge)
    return {
        "question": question,
        "excerpts": [{"source_id": h.source_id, "title": h.title, "body": h.body} for h in hits],
        "bridge": bridge,
        "answer": list(found) if found else None,
        "scores": scores,
        "copies": [[at, text, source] for at, (text, source) in copies.items()],
    }


def main(out: Path) -> None:
    torch.manual_seed(5)
    model = CoreRead(CONFIG, len(WORDS)).eval()
    state = {"kind": "read", "config": CONFIG.__dict__, "vocab": list(WORDS)}
    torch.save({**state, "state": model.state_dict()}, out / "read.pt")
    export(out / "read.pt", out / "read.core")
    reader = ReadPredictor(out / "read.pt")
    (out / "read.pt").unlink()
    with (out / "read.jsonl").open("w", encoding="utf-8") as file, torch.no_grad():
        for question, excerpts in CASES:
            hits = [Hit(f"s{k}", title, body, 0.5) for k, (title, body) in enumerate(excerpts)]
            for bridge in (False, True):
                file.write(
                    json.dumps(row(reader, question, hits, bridge), ensure_ascii=False) + "\n"
                )


if __name__ == "__main__":
    main(Path(sys.argv[1]))
