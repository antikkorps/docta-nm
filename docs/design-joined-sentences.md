# Two facts in one sentence (vocabulary step 4)

Decided with Franck on 2026-12-11. This note records what the step writes,
why, and how it is judged.

## Why

Real text joins statements, and the worlds never do. The words that join
them ("and", "but", "while", "although", "both") are the most frequent
missing words across the real-text corpora measured for coverage: legal,
finance, a public-domain novel and the frozen probe. Those corpora are used
for evaluation only.
- "and" alone is about 3% of every corpus.
- Missing words are ranked on one half of the corpora and measured on the
  other half, so the choice is never tuned on what it is measured on.
- On the measure half, the 50 most shared missing words would raise the
  share of tokens the core handles by 6 to 8 points.

This is also palier 2's "two facts per sentence", the second lever against
template pairing.

## What the generator writes

- One entity: "{s} was founded in {o1}, and it lies at {o2} metres."
- Two entities: "{s1} lives in {o1}, while {s2} belongs to {o2}."
- Joiners: ", and", ", but", ", while", ", whereas", between two adjacent
  sentences of a true source. The second clause loses its capital unless it
  opens on a name, as behind an opener. A pair is not joined when the
  sentence after it is said by pronoun and the first clause names someone
  else that pronoun could stand for: as after a mention, a pronoun keeps
  one antecedent. "Although ..., ..." and
  "Both ... and ..." change the first clause too; they come later. A joiner
  asserts nothing checkable. "But" marks no contrast any fact records, as
  in much real text.
- Each clause is a sentence template the worlds already write, in seen
  wording only. `val` and `ood` keep their bytes.
- The rules of every vocabulary step hold:
  - no new fact;
  - every structure shared by all predicate pairs;
  - its own random stream, so weight 0 writes what the generator wrote
    before, checked against the committed digests;
  - the no-reading floors re-measured;
  - the share of inputs over `max_len` measured.
- Weight 0.25, as steps 1 to 3: the steps stay comparable, and most
  sentences stay single-fact while binding is tested. A 0.5 arm, measuring the dose, comes only after the
  step passes.
- Questions do not change: one change per step. An "and" in a question
  often asks two things, which is a new question type. The wordings where
  "and" asks one thing ("Between X and Y, which ...?") belong to palier 2's
  question-wording step.

## Format: JSONL v4

A phrasing is (fact, template, mention), and its `template` is a whole
sentence. A joined sentence cannot say what it is without changing what
`template` means, which would be a silent edit. So it gets a field of its
own:
- each fact keeps its own clause as `template`;
- each phrasing gains `joined`: null, or the other fact of its sentence and
  the joiner.

The loader checks it. No rule or scorer reads it yet: when a rule must read
past a joiner, it will take the joiners from the seen-templates export, as
it does the openers and hedges.
Ground-truth rules apply: `joined` is never a model input.

## What is measured, beyond the usual criteria

**Binding.** The core's local heads read within one sentence, cut at each
full stop (`model.sentence_ids`). That is how it learnt to tie a property to
the name it is stated for. A sentence about two entities puts both in one
window, so the Evaluate arm gets a binding criterion of its own: on joined
two-entity sentences, balanced accuracy within 3 points of single-fact
sentences of the same families. It is read on `test`: joins are drawn in
seen wording only, so `val` and `ood` hold none. Counted before launch, at
the arm's settings: about 5,500 joined two-entity sentences in `test` on
20,000 worlds (552 on 2,000), enough for the criterion. The core is not changed beforehand. If
binding breaks, the diagnosis comes first. A clause boundary for the local
heads is one candidate, decided then.

**What else moves:**
- Labels and targets are per source, so they stay right: `enough`, Read's
  answer positions and chain bridges.
- The baselines split on full stops or match whole seen sentences, so they
  get weaker on `test`. `ood` holds no joined sentence and stays the
  comparison.
- `evaluate_data.dug_name` may pick the other entity's name in a joined
  sentence. The labels stay right; the dug example differs.

## Steps

1. JSONL v4 with `joined` always null. A pure format change: the digests
   move by the schema alone.
2. The generator writes joined sentences at `--joined-weight`. Weight 0
   keeps step 1's bytes.
3. The arm: Evaluate against the step 3 reference (criteria 1 to 4,
   confronting, binding), then Read on 10 seeds, then the loop on the grid
   (Evaluate seeds by Read seeds 1 to 10, `ood`).
