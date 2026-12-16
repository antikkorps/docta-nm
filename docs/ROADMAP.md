# Roadmap and handoff

Where the work stands, what comes next, and how to pick it up on another
machine or in a fresh session. The living spec keeps the vision; this file
keeps the concrete state. Update it when a chantier moves, not only at
releases. Last update: 2026-12-16 (dates and verbal forms tour running).

## How we work

The method we ask of the core is the one we apply to the code:

- **Diagnose before tuning.** When a score stalls, find where it fails first
  (on `val`, broken down by wording or shape), state what the fix should
  move, then test it. No setting is changed at random.
- **`ood` is sealed.** Settings are chosen on `val` only; `ood` is looked at
  once, to confirm. `val` holds phrasings of its own for that purpose.
- **Three seeds at least** before a claim enters the CHANGELOG. Seeds vary a
  lot here (Read on the M3: 13 to 24 points between seeds of one setting).
- **Screen small, confirm at full size.** A 40k-example, 3-epoch screen on 3
  seeds, then the full data on the winner.
- **Labels are checked too.** Real-text labels come with the error found by
  hand next to the scores.
- **Reviews are weighed, not obeyed.** Outside reviews and agents' reports
  are checked against the code and the rules; only what shifts a priority
  changes the plan.

The project rules themselves (no pretrained model, ground truth never an
input, determinism, branches and releases) are in `CLAUDE.md` and
`CONTRIBUTING.md`.

## Where it stands

| Chantier | State | Numbers |
|---|---|---|
| Measurement chain (phase 0) | Done | `just baseline` |
| Whole chain retrained per change | Done: `just retrain-all` rebuilds the data, trains every core on 5 seeds and runs the loop (`recipes/loop.toml`) | a tour takes about a day on the M3 |
| Whole loop (`core_read`) | Link wordings tour read (PR #180, draft) | medians of 5 seeds: `val` retrieve 85.6%, compare 77.8%, chains 23.3%; `test` chains 77.0% |
| Chains | Seen wordings read; unseen wordings are the gap | `core_bridge` on `val` chains: 45.2% |
| Vocabulary steps | Common forms, openers, hedges, joined sentences done; link wordings read; verbal forms and full dates in the running tour | rules and predictions in `experiments/` (branch `protocols`) |
| Real-text probe | Diagnosed per stage on cities and languages | search misses the supporting passage on 46% and 60% of questions; 78% of supporting sentences on cities hold a full date, which the cores could not read: hence the dates step |
| Plan, Confront | Rules for Plan; Read fills Confront in the loop of record | — |
| API and its events | Designed (`docs/design-api.md`) | no code yet |

The sections below keep the diagnosis history of the Evaluate core.

### Evaluate on unseen wordings (the current priority)

On `ood`, `core_read` loses to `keyword` because Evaluate says "not enough"
on answerable questions (30% wrong abstentions against keyword's 7%, with
the same reading recall, 0.847). Plan and Confront are not the cause:
Plan already brings the right sources, and Confront never sees what
Evaluate abstained on.

Diagnosis on `val` (2026-11-27): the core paired question templates with
sentence templates. "What is the guild of X Y?" was wrongly judged not
enough 86% of the time although train holds thousands of "the guild of X Y
is Z".

Fix: an overlap flag (`fit --overlap`, PR #86), DrQA-style, marking the
excerpt words the question also holds. Full data, 6 epochs, 3 seeds:
balanced `val` accuracy 80.6–84.1% (median 83.3%) against 68.8–76.7%
without. `ood`, looked at once (Evaluate classifier alone): median 82.2%
against 77.1% for the 0.0.2 core; the seed chosen beforehand on `val` (mean
accuracy per wording) wrongly abstains on 4.9% of answerable examples against
23.1%. Seeds still vary on `ood` (75.5–84.0%).

What remains (diagnosed 2026-11-28): wordings stuck near 50%, different on
each seed and flickering between epochs, all frozen on "not enough". Most
have AUC near 0.5 (the core does not separate them: guild chains, "the guild
of", two comparisons); two have AUC above 0.9 (a threshold shift), but a
global threshold chosen on `val` gains under a point and its best value
differs between seeds, so it was dropped. One guild chain wording stays near
chance on `ood` for every seed. Prediction for palier 2: if these come from
template pairing, more wordings per relation should make them disappear.

## Next, in order

Vocabulary and sentence structure come first: every other item waits for a
free machine or a free day, never the other way round.

**Language (the priority)**

1. **Dates and verbal forms tour**: read it against the reference (the
   earlier cores on the same data), in three parts (dated, verbal, plain).
   The rule written before the run decides the step and PR #180.
2. **Real text after each tour**: the tour's cores on cities and languages,
   stage by stage (search, then reading), next to the previous tour.
3. **Search with the subject's name**: a small orchestrator change; on real
   text it lifts the supporting passage into the excerpts far more often.
4. **Next steps, driven by real text**: questions on the month and the day
   and comparing full dates; a `val` founding wording that can carry a date;
   negation; then the words and structures the coverage ranks highest. Each
   step follows the same path: calibrate the measure on existing cores, run
   a tour on 5 seeds, read it in parts.
5. **Source-faithfulness bench, first version**: a real text turned into
   sources, then edited (a value changed, a provision removed, one added);
   the core must follow the document. Evaluation only, never training.

**Product (in parallel, small PRs)**

6. **API v0** (`docs/design-api.md`): the loop hands out its events (#125),
   `just ask` (#124) is the first client, then the HTTP binding and the
   conformance set.
7. **Document connection, first slice**: a local folder (text, Markdown, PDF
   with a text layer) turned into sources, with a report of what was read
   and what was not.
8. **Add-ons**: a contract per kind (source packs, deterministic tools,
   lexicons), a manifest and a conformance test; first a source pack, then a
   date-gap tool. See Plugins and Embedded tools below.
9. **Clarifying question**: Frame learns to spot an ambiguous request and
   asks back (the contract is in `docs/design-api.md`).
10. **Demo page** on the API (#127), throwaway, with energy per question
    (#128).
11. **Rust serving runtime**, after the vocabulary tours: what ships to a
    user (the loop, the cores' forward pass, the search) as one small binary
    with an embedded index. Training stays in Python on our machines. Today
    the cores weigh about 5 MB, PyTorch about 600 MB and the Postgres image
    about 680 MB, so frugality is won on the runtime. It goes in on a
    measure: the same answers as the Python loop on `test`, then disk, RAM,
    start-up time and energy per question side by side. Three options are
    measured, not two: today's runtime, the Python loop with the cores'
    forward pass written by us in numpy instead of PyTorch, and the Rust
    binary with the same forward pass written by us. No third-party
    inference engine in either: a small core served on the CPU needs a few
    fixed operations, and code we own follows the core when it changes. A
    test compares our forward pass with PyTorch's on the same inputs, number
    by number, so training and serving cannot drift apart.

**Machines**

- Mac Studio, when it arrives: bench on day one against the
  M3 reference (#122), then tours run there.
- A tour split across machines (plain ssh hosts, detached jobs), so two
  steps can be tried in the time of one.

## Later ideas (not scheduled)

- **Language packs**: languages downloaded on demand, English pre-installed
  beside the system language, consent once. Needs a shared core plus light
  per-language parts; test with French, core frozen, against a template
  translator.
- **Neutral form**: per-language readers into (subject, relation, value,
  certainty), the core reasoning on it beside the text.
- **Plugins**: data packs loaded like a library, tools run confined like
  programs; one package manager (manifest with the compatible core version,
  signature, consent).
- **Embedded tools**: deterministic tools ship with the core and run on the
  machine (arithmetic, date gaps, unit conversion, then text tools such as
  grep, wc and pipes; network tools such as curl only once the "no external
  API" rule changes). Small, exact, offline; the core learns when to call
  them, the tool computes. A tool holds no facts: a unit converter is method,
  a table of city populations is knowledge and stays a source. Borderline
  cases (calendars, constants) are Franck's call. Confined like plugins;
  measured on whether the core calls the right tool, not only on its output.
- **Notebook memory**, **looped core**, **demo app** (the loop shown live on
  one subject), **footprint** per release (kWh, RAM, disk, parameters).
- Real text: keep the infobox at collection (birth years and release years
  live there), and a lever for questions sharing no word with the text.

## Open issues

| Issue | About | Belongs to |
|---|---|---|
| #74 | No memory cap on macOS; log peak RAM per run | training, footprint |
| #21 | CI: double runs, `check.sql`, uv cache | CI |
| #14 | CI: the training chain end to end on a tiny dataset | CI |
| #17 | worldgen: document the invariants behind `index`/`expect` | worldgen |

Also pending: dependabot (monthly, grouped), three worldgen files over ~200 lines
(`pronouns.rs`, `grammar.rs`, `traps.rs`).

## Moving to another machine

Git holds the code, the CHANGELOG and the step snapshots (`scores/`), but
only for branches pushed to `origin`: push every branch in progress first
(`git branch -vv` shows the ones with no remote), or copy the whole repo.
Everything else is rebuilt or copied:

| Not in git | Copy or rebuild |
|---|---|
| `data/ref-0.0.2/` (the 0.0.2 worlds, 214 MB, own `SHA256SUMS`) | **copy**; or `git checkout v0.0.2 && just gen` |
| `data/*.jsonl` (worlds of the current generator) | `just gen` (same seed and generator, same bytes); worldgen changed since 0.0.2 (pronouns), so these are not the worlds the current models learned on |
| `data/evaluate`, `data/read` (~540 MB, built from the 0.0.2 worlds) | **copy**, since the current cores and the overlap runs train on them; rebuilding needs those worlds loaded first (`just load` on them), then `just evaluate-data` and `just read-data`, which read the database |
| `data/real/` with its `.cache` (~57 MB) | **copy** the whole folder, then `shasum -a 256 -c SHA256SUMS` inside it (the checksums are not in git); collecting again fetches today's revisions, a different corpus |
| Postgres volume | `just up && just reset-db && just load` |
| `models/` (~40 MB) | **copy** to compare old and new on the same footing; retraining takes hours |
| `predictions/` | `just baseline`, `just core`, `just real` |
| `.env` | from `.env.example`; keep `POSTGRES_PORT=5442` |

Then, on the new machine:

- Install Docker, rustup (`rust-toolchain.toml` picks the version), uv and
  just; run `uv sync`.
- `just up && just test` before anything else.
- **Remeasure what depends on the hardware**: the thread bench (on the M3,
  training stops gaining past 6 threads: 0.96 s/step on 1, 0.445 on 6), the
  time per epoch (Evaluate full data: ~35 min on the M3 at 6 threads), and
  seed variance, which the M3 runs were meant to settle first.
- Session memory does not travel: what a fresh session must know is in this
  file, `CLAUDE.md`, the CHANGELOG and `docs/`.
