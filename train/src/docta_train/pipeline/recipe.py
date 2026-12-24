"""The recipe of record (recipes/loop.toml), read strictly.

A typo in a key would silently fall back to a default and train something
else than what the PR shows, so every unknown key is refused.
"""

import tomllib
from dataclasses import dataclass
from pathlib import Path

from docta_train.judged import KINDS


class RecipeError(ValueError):
    pass


@dataclass(frozen=True)
class Evaluate:
    pairs: tuple[str, ...]
    judged: tuple[str, ...]  # kinds of examples judged alone, see docta_train.judged
    fit: tuple[str, ...]
    device: str
    kept_epoch: int


@dataclass(frozen=True)
class Read:
    data: tuple[str, ...]
    fit: tuple[str, ...]
    device: str


@dataclass(frozen=True)
class Loop:
    splits: tuple[str, ...]
    args: tuple[str, ...]


@dataclass(frozen=True)
class Recipe:
    name: str
    seeds: tuple[int, ...]
    worldgen: tuple[str, ...]
    evaluate: Evaluate
    read: Read
    loop: Loop


SECTIONS = {
    "": {"name", "seeds", "worldgen", "evaluate", "read", "loop"},
    "worldgen": {"args"},
    "evaluate": {"pairs", "judged", "fit", "device", "kept_epoch"},
    "read": {"data", "fit", "device"},
    "loop": {"splits", "args"},
}


def _check_keys(raw: dict) -> None:
    for section, allowed in SECTIONS.items():
        table = raw if not section else raw.get(section)
        if not isinstance(table, dict):
            raise RecipeError(f"missing section [{section}]")
        unknown = set(table) - allowed
        missing = allowed - set(table)
        if unknown or missing:
            where = f"[{section}]" if section else "top level"
            raise RecipeError(f"{where}: unknown {sorted(unknown)}, missing {sorted(missing)}")


def _kinds(asked: list[str]) -> tuple[str, ...]:
    unknown = [k for k in asked if k not in KINDS]
    if unknown:
        raise RecipeError(f"[evaluate] judged: unknown {unknown}, known are {sorted(KINDS)}")
    if len(set(asked)) != len(asked):
        # Asked twice, a kind's examples would be read twice by the fit.
        raise RecipeError(f"[evaluate] judged: a kind is asked twice in {asked}")
    return tuple(asked)


def load(path: Path) -> Recipe:
    raw = tomllib.loads(path.read_text())
    _check_keys(raw)
    ev, rd, lp = raw["evaluate"], raw["read"], raw["loop"]
    return Recipe(
        name=raw["name"],
        seeds=tuple(raw["seeds"]),
        worldgen=tuple(raw["worldgen"]["args"]),
        evaluate=Evaluate(
            tuple(ev["pairs"]),
            _kinds(ev["judged"]),
            tuple(ev["fit"]),
            ev["device"],
            ev["kept_epoch"],
        ),
        read=Read(tuple(rd["data"]), tuple(rd["fit"]), rd["device"]),
        loop=Loop(tuple(lp["splits"]), tuple(lp["args"])),
    )
