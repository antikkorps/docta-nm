# link-wordings: more seen wordings for chain links

Written 2026-12-15 09:42, before any data is built or run. Chosen by Franck the same day
after chains-diag.

## Why

On `test`, where links use their seen wording, the loop of record answers
77 % of chains. On `val` it answers 20 %, and on `ood` 9–13 %. Both of
those word links only in held-out ways. In `worldgen/src/phrasings.rs`
each link (`based_in`, `lives_in`, `member_of`) has a single seen
phrasing, while each question has three. The core can learn one string per
link instead of the relation. chains-diag shows that on held-out wordings
Plan never searches the bridge, and that Read binds the wrong entity.

## What changes

- Each link gets **5 new seen phrasings**, written by hand, 6 in all.
- A seen phrasing never takes the shape of a held-out one, and never borrows
  its content words. A worldgen test guards both:
  - the ood shape is a reduced relative: "the city {s} resides in";
  - the val shape puts the subject after a verb: "the city that is home to
    {s}";
  - in a seen phrasing, {s} comes right after "where", "which" or "that".
- The link phrasing is drawn from **an RNG stream of its own**, derived
  from the world seed. Every other byte of the data stays the same: non-chain
  records are identical to the data of record, which is checked before
  training.
- \`just templates\` refreshes the seen phrasings the rules read.

| link | ood held-out | val held-out | seen (1 now + 5 new) |
|---|---|---|---|
| based_in | the city {s} keeps its seat in | the city that holds the seat of {s} | the city where {s} is based; the city where {s} has its headquarters; the city in which {s} is based; the city that {s} operates from; the city from which {s} operates; the city where {s} is located |
| lives_in | the city {s} resides in | the city that is home to {s} | the city where {s} lives; the city in which {s} lives; the city where {s} dwells; the city that {s} inhabits; the city that {s} lives in; the city where {s} has settled |
| member_of | the guild {s} is a member of | the guild that has {s} as a member | the guild that {s} belongs to; the guild to which {s} belongs; the guild that {s} joined; the guild in which {s} is enrolled; the guild that {s} serves; the guild in which {s} takes part |

Correction (09:43, before any data or run): the first table had the
ood and val columns swapped. Four of its proposed seen phrasings also took a
held-out shape: "the city {s} lives in" and "the guild {s} belongs to"
took ood's, and "the city that hosts {s}" and "the guild that counts {s}
among its ranks" took val's. They would have made \`val\` and \`ood\` easier
without testing anything. They are replaced above.

## Runs

- **Reference.** The cores in service (joined-pairs sK epoch 8, read-twins
  sK, K = 1–5) run the loop on `test` and `val`, `--confront read`. Their
  data is the data of record, rebuilt byte for byte by `recipes/loop.toml`,
  so they stand for a retrain of the current recipe. They run on the Ryzen
  at commit 3ff88bc, as the readings so far.
- **Arm.** `just retrain-all` on the changed recipe: every core on seeds
  1–5, then the loop on `test` and `val`, on the Mac.
- `ood` is not read in this step.

## Predictions (odds)

1. Chain accuracy on `val` (core_read loop), median over seeds, rises from
   the reference to at least 30 %. 60 %
2. Chain accuracy on `test` stays within 3 points of the reference median,
   or rises. 75 %
3. Retrieve and compare accuracy on `test` and `val` each stay within 2
   points of the reference medians. 70 %
4. On `val`, unanswerable chains answered anyway fall below the reference
   (chains-diag: 25 %). 55 %

No pass/fail rule fixed yet. If prediction 1 holds and 3 holds, the change
goes in, and `ood` is read once at the next release.
