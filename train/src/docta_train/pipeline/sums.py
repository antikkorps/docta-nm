"""The built data against the sums recorded next to the recipe.

Same recipe and same code must give the same bytes. If they do not, the
cores would train on data nobody decided on: the run stops before any
training. A deliberate change records new sums (`--record`), in the same PR
as the change.

`python -m docta_train.pipeline.sums DATA SUMS [--record]`
"""

import hashlib
import sys
from pathlib import Path


def _digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def _built(data: Path) -> dict[str, str]:
    return {p.relative_to(data).as_posix(): _digest(p) for p in sorted(data.rglob("*.jsonl"))}


def _recorded(sums: Path) -> dict[str, str]:
    pairs = (line.split(maxsplit=1) for line in sums.read_text().splitlines() if line.strip())
    return {name: digest for digest, name in pairs}


def record(data: Path, sums: Path) -> None:
    sums.write_text("".join(f"{d} {n}\n" for n, d in _built(data).items()))


def compare(data: Path, sums: Path) -> list[str]:
    built, want = _built(data), _recorded(sums)
    problems = [f"{n} missing" for n in want if n not in built]
    problems += [f"{n} differs" for n in want if n in built and built[n] != want[n]]
    problems += [f"{n} not in the recorded sums" for n in built if n not in want]
    return problems


def main(argv: list[str]) -> int:
    data, sums = Path(argv[0]), Path(argv[1])
    if "--record" in argv:
        record(data, sums)
        print(f"recorded {sums}")
        return 0
    problems = compare(data, sums)
    for p in problems:
        print(p)
    print("data identical to the recorded sums" if not problems else f"{len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
