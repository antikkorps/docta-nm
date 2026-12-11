"""Local runs and CI test against the same Postgres: Dependabot follows the
image in docker-compose.yml, not the one CI declares as a service, so a bump
of one alone must fail here instead of letting the two drift apart."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FILES = ("docker-compose.yml", ".github/workflows/ci.yml")


def images(text: str) -> list[str]:
    return re.findall(r"^\s*image:\s*(\S+)", text, re.M)


def test_local_and_ci_use_the_same_postgres_image():
    found = {f: images((ROOT / f).read_text(encoding="utf-8")) for f in FILES}
    assert all(len(v) == 1 for v in found.values()), found
    assert found[FILES[0]] == found[FILES[1]], found


def test_the_check_catches_an_image_bumped_in_one_file_only():
    compose = "services:\n  db:\n    image: pgvector/pgvector:pg18\n"
    ci = "    services:\n      db:\n        image: pgvector/pgvector:pg17\n"
    assert images(compose) != images(ci)
