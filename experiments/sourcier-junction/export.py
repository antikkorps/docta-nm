"""Writes each world's sources as files and reads them into a Sourcier store.

One folder a world under OUT: `files/<source_id>.html` (the title, then the
text as one paragraph), the store, and `sources.json`, which names each page
by its source id with its reliability, as `search()` gives them. Ground
truth (facts, required sources) is not written anywhere.

`python experiments/sourcier-junction/export.py WORLDS.jsonl OUT SOURCIER [N_WORLDS]`
"""

import html
import json
import shutil
import subprocess
import sys
from pathlib import Path

# The longest source text is under this; a source stays one passage.
OPTIONS = ("--passage-bytes", "400")


def worlds(path, limit):
    """Each world's sources, in file order, for the first `limit` worlds."""
    kept: dict[str, list[dict]] = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        if row["type"] == "world":
            if len(kept) == limit:
                break
            kept[row["world_id"]] = []
        elif row["type"] == "source":
            kept[row["world_id"]].append(row)
    return kept


def write(folder, sources):
    """The files of one world and what is said of each page."""
    # An earlier export may have left sources this one does not have.
    shutil.rmtree(folder / "files", ignore_errors=True)
    (folder / "files").mkdir(parents=True)
    said = {}
    for source in sources:
        page = f"<title>{html.escape(source['title'])}</title><p>{html.escape(source['text'])}</p>"
        (folder / "files" / f"{source['source_id']}.html").write_text(page, encoding="utf-8")
        said[f"file:w/{source['source_id']}.html"] = {
            "id": source["source_id"], "reliability": source["reliability"],
        }  # fmt: skip
    (folder / "sources.json").write_text(json.dumps(said), encoding="utf-8")


def read(binary, folder, expected):
    """Sourcier reads the files into the store beside them, all of them: it
    succeeds as soon as one file is read, so the count is checked here."""
    asked = ["find", "--store", str(folder), "--from-folder", str(folder / "files"),
             "--name", "w", "--time", "0", *OPTIONS, "--", "x"]  # fmt: skip
    run = subprocess.run([binary, *asked], capture_output=True, encoding="utf-8", check=False)
    if run.returncode != 0:
        raise SystemExit(f"sourcier failed on {folder.name}: {run.stderr.strip()}")
    pages = json.loads(run.stdout.split("\n")[0])["pages"]
    if pages != expected:
        raise SystemExit(f"{folder.name}: {pages} pages read of {expected}: {run.stderr.strip()}")


def main(argv):
    path, out, binary = argv[0], Path(argv[1]), argv[2]
    limit = int(argv[3]) if len(argv) > 3 else None
    kept = worlds(path, limit)
    for world_id, sources in kept.items():
        write(out / world_id, sources)
        read(binary, out / world_id, len(sources))
    print(f"{len(kept)} worlds under {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
