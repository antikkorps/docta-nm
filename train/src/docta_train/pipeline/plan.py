"""Every step the recipe implies, in order, with where each writes.

Data steps are shared: one failing stops the run. A seed's steps only need
their own seed's cores, so one seed failing leaves the others running.
"""

from dataclasses import dataclass
from pathlib import Path

from docta_train.pipeline.recipe import Recipe

PY = ("uv", "run", "python", "-m")
SPLITS = ("train", "val", "test", "ood")
CORES = ("core_evaluate", "core_read", "core_bridge", "core_net", "core_chain")


@dataclass(frozen=True)
class Step:
    name: str
    commands: tuple[tuple[str, ...], ...]
    done: Path
    log: Path
    seed: int | None = None
    needs: tuple[str, ...] = ()
    resume: Path | None = None  # a fit's output folder, resumed from its last.pt
    outputs: tuple[Path, ...] = ()  # an exit code of 0 without these is a failure

    @property
    def argv(self) -> tuple[str, ...]:
        return self.commands[0]


def _step(root: Path, name: str, *commands: tuple[str, ...], **kw) -> Step:
    return Step(name, commands, root / "done" / name, root / "logs" / f"{name}.log", **kw)


def _fit_data(recipe: Recipe, root: Path) -> Path:
    """What the Evaluate fit reads: the pairs, or the pairs and the examples
    judged alone when the recipe asks for some."""
    return root / "data" / ("judged" if recipe.evaluate.judged else "pairs")


def _judged(recipe: Recipe, root: Path) -> list[Step]:
    if not recipe.evaluate.judged:
        return []
    d, out = root / "data", _fit_data(recipe, root)
    build = (*PY, "docta_train.judged", str(d / "worlds" / "train.jsonl"),
             str(d / "pairs" / "train.jsonl"), "--out", str(out / "train.jsonl"),
             "--kinds", *recipe.evaluate.judged)  # fmt: skip
    copy_val = ("cp", str(d / "pairs" / "val.jsonl"), str(out / "val.jsonl"))
    outputs = (out / "train.jsonl", out / "val.jsonl")
    return [_step(root, "judged", build, copy_val, outputs=outputs)]


def _data(recipe: Recipe, root: Path, recipe_path: Path) -> list[Step]:
    d = root / "data"
    w = [str(d / "worlds" / f"{s}.jsonl") for s in SPLITS]
    gen = ("cargo", "run", "--release", "-q", "-p", "docta-worldgen", "--")
    pairs = (*PY, "docta_train.counterfactual", w[0], str(d / "label" / "train.jsonl"),
             "--out", str(d / "pairs" / "train.jsonl"), *recipe.evaluate.pairs)  # fmt: skip
    label, twins, sums = d / "label", d / "twins", recipe_path.with_suffix(".sums")
    copy_val = ("cp", str(label / "val.jsonl"), str(d / "pairs" / "val.jsonl"))
    read = (*PY, "docta_train.read_data", w[0], w[1], "--evaluate", str(label),
            "--out", str(twins), *recipe.read.data)  # fmt: skip
    worlds = tuple(Path(x) for x in w)
    two = ("train.jsonl", "val.jsonl")
    return [
        _step(root, "worldgen", (*gen, *recipe.worldgen, "--out", str(d / "worlds")),
              outputs=worlds),
        _step(root, "load", (*PY, "docta_orchestrator.load", "--prune", *w), outputs=worlds),
        _step(root, "evaluate-data", (*PY, "docta_train.evaluate_data", *w, "--out", str(label)),
              outputs=tuple(label / f for f in two)),
        _step(root, "pairs", pairs, copy_val, outputs=tuple(d / "pairs" / f for f in two)),
        *_judged(recipe, root),
        _step(root, "read-data", read, outputs=tuple(twins / f for f in two)),
        _step(root, "sums", (*PY, "docta_train.pipeline.sums", str(d), str(sums)),
              outputs=(sums,)),
        _smoke(recipe, root),
    ]  # fmt: skip


def _short(args: tuple[str, ...]) -> tuple[str, ...]:
    """The same training for one epoch on a few hundred examples."""
    i = args.index("--epochs") + 1
    # No warmup: a few steps could never clear the recipe's thousands, and
    # --decay refuses a run that ends inside its warmup.
    return (*args[:i], "1", *args[i + 1 :], "--max-train", "512", "--warmup", "0")


def _smoke(recipe: Recipe, root: Path) -> Step:
    # A crash an hour into seed 1 would cost the night: try each core's whole
    # path (data, device, checkpoint) on a sliver first.
    d, out = root / "data", root / "smoke"
    evaluate = (
        *PY,
        "docta_train.fit",
        "--data",
        str(_fit_data(recipe, root)),
        "--out",
        str(out / "evaluate"),
        "--device",
        recipe.evaluate.device,
        *_short(recipe.evaluate.fit),
        "--max-val",
        "256",
    )
    read = (
        *PY,
        "docta_train.fit_read",
        "--data",
        str(d / "twins"),
        "--out",
        str(out / "read"),
        "--device",
        recipe.read.device,
        *_short(recipe.read.fit),
    )
    done = (out / "evaluate" / "last.pt", out / "read" / "model.pt")
    return _step(root, "smoke", evaluate, read, outputs=done)


def _fits(recipe: Recipe, root: Path, k: int) -> list[Step]:
    d, m = root / "data", root / "models"
    ev, rd = m / "evaluate" / f"s{k}", m / "read" / f"s{k}"
    seed = ("--seed", str(k))
    data = str(_fit_data(recipe, root))
    evaluate = (*PY, "docta_train.fit", "--data", data, "--out", str(ev), *seed,
                "--device", recipe.evaluate.device, *recipe.evaluate.fit)  # fmt: skip
    read = (*PY, "docta_train.fit_read", "--data", str(d / "twins"), "--out", str(rd), *seed,
            "--device", recipe.read.device, *recipe.read.fit)  # fmt: skip
    return [
        _step(
            root,
            f"evaluate-s{k}",
            evaluate,
            seed=k,
            resume=ev,
            outputs=(ev / f"epoch-{recipe.evaluate.kept_epoch}.pt",),
        ),
        _step(root, f"read-s{k}", read, seed=k, outputs=(rd / "model.pt",)),
    ]


def _loop(recipe: Recipe, root: Path, k: int, split: str) -> Step:
    gold = str(root / "data" / "worlds" / f"{split}.jsonl")
    out, traces = root / "loop" / split / f"s{k}", root / "traces" / split / f"s{k}"
    m = root / "models"
    run = (*PY, "docta_train.run_core", gold,
           "--checkpoint", str(m / "evaluate" / f"s{k}" / f"epoch-{recipe.evaluate.kept_epoch}.pt"),
           "--reader", str(m / "read" / f"s{k}" / "model.pt"),
           *recipe.loop.args, "--out", str(out), "--traces", str(traces))  # fmt: skip
    score = (*PY, "docta_eval", gold, *(str(out / f"{c}.jsonl") for c in CORES),
             "--traces", str(traces), "--json", str(out / "scores.json"))  # fmt: skip
    needs = (f"evaluate-s{k}", f"read-s{k}")
    return _step(root, f"loop-{split}-s{k}", run, score, seed=k, needs=needs,
                 outputs=(out / "scores.json",))  # fmt: skip


def plan(recipe: Recipe, root: Path, recipe_path: Path = Path("recipes/loop.toml")) -> list[Step]:
    fits = [s for k in recipe.seeds for s in _fits(recipe, root, k)]
    loops = [_loop(recipe, root, k, split) for split in recipe.loop.splits for k in recipe.seeds]
    return _data(recipe, root, recipe_path) + fits + loops
