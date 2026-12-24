"""A second search: a store of passages kept by Sourcier, asked through its
program (`sourcier find`), with the same answer as `search()`.

A hit is one passage with the address of the page it was read on. Nothing
of the loop changes: a model sees `source_id`, `title`, `body` and
`reliability`, whichever search answered. Sourcier is our own deterministic
program (no model, no network when it only asks a store); it is needed for
this search only.
"""

import json
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from docta_orchestrator.search import Hit, words

# A store says nothing of how far a page can be trusted: one value for all,
# as for the real-text passages, unless who filled the store says otherwise.
RELIABILITY = 0.7
SECONDS = 60


class Unanswered(RuntimeError):
    """The program gave no answer to a question: it failed or took too long."""


def known(store: Path) -> dict[str, tuple[str, float]]:
    """What the store's filler says of its pages, in `sources.json` beside
    them: per address, the name to cite it by and how far to trust it."""
    path = store / "sources.json"
    if not path.exists():
        return {}
    table = json.loads(path.read_text(encoding="utf-8"))
    return {address: (said["id"], said["reliability"]) for address, said in table.items()}


@dataclass(frozen=True)
class Store:
    binary: Path
    directory: Path
    # Given at each question: the limits the store was filled with.
    options: tuple[str, ...] = ()
    known: dict[str, tuple[str, float]] = field(default_factory=dict)

    def search(self, query: str, k: int = 5) -> list[Hit]:
        """The `k` passages that best match `query`, best first."""
        if k < 1:
            raise ValueError(f"k must be at least 1, got {k}")
        if not words(query):
            return []
        # After `--` the question is an operand, whatever it begins with.
        asked = ["find", "--store", str(self.directory), "--hits", str(k), *self.options]
        run = self._ask([str(self.binary), *asked, "--", query])
        if run.returncode != 0:
            raise Unanswered(f"sourcier find failed ({run.returncode}): {run.stderr.strip()}")
        # Lines end at "\n" only: a text may hold other line separators.
        lines = [json.loads(line) for line in run.stdout.split("\n") if line]
        return [self._hit(line) for line in lines if line.get("type") == "hit"]

    @staticmethod
    def _ask(command: list[str]) -> subprocess.CompletedProcess:
        try:
            return subprocess.run(
                command, capture_output=True, encoding="utf-8", timeout=SECONDS, check=False
            )
        except subprocess.TimeoutExpired:
            raise Unanswered(f"sourcier find: no answer after {SECONDS} s") from None

    def _hit(self, line: dict) -> Hit:
        name, reliability = self.known.get(line["url"], (line["url"], RELIABILITY))
        return Hit(name, line["title"], line["text"], reliability)
