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

## Reading 2026-12-16 13:33

`just retrain-all` ran on the Mac from 2026-12-15 12:24 to 2026-12-16 13:32:
5 seeds of every core, then the loop on test and val; failed none, skipped
none. Two loop steps were cut by a database restart of mine (08:07, 09:10)
and retried by the pipeline; their outputs are whole (17,307 and 19,026
predictions). Median and range over 5 seeds; the reference is the cores in
service on the same splits (Ryzen, `~/link-ref`).

| core_read | reference | link-wordings | difference |
|---|---|---|---|
| test accuracy | 82.1 (79.1–82.6) | 81.2 (75.9–82.8) | −1.0 |
| test retrieve | 88.7 (84.5–90.7) | 89.0 (83.6–90.6) | +0.2 |
| test compare | 79.0 (78.1–79.1) | 77.5 (74.0–79.3) | −1.5 |
| test chain | 77.3 (73.7–81.0) | 77.0 (68.2–79.3) | −0.3 |
| val accuracy | 58.7 (51.0–61.7) | 60.3 (54.7–64.5) | +1.6 |
| val retrieve | 80.8 (78.9–86.8) | 85.6 (77.6–89.9) | +4.8 |
| val compare | 76.1 (54.8–80.2) | 77.8 (54.4–78.1) | +1.7 |
| val chain | 19.6 (14.7–20.3) | 23.3 (21.2–25.4) | +3.6 |
| val abstention F1 | 77.4 (71.6–78.1) | 78.6 (78.2–79.1) | +1.2 |
| val unanswerable chains answered | 25 | 31.1 (26.4–33.2) | +6 |

| core_bridge | reference | link-wordings | difference |
|---|---|---|---|
| test chain | 53.7 (53.2–55.6) | 53.2 (47.0–54.0) | −0.5 |
| val accuracy | 64.4 (55.0–67.8) | 66.4 (61.1–70.7) | +2.1 |
| val chain | 36.1 (27.6–41.8) | 45.2 (40.5–46.9) | +9.1 |
| val chains answered wrong | 5 | 2.4 (1.9–3.0) | −2.6 |
| val unanswerable chains answered | 2.5 | 2.0 (1.7–2.4) | −0.5 |

1. **Failed.** val chains reach 23.3 %, not 30 %. Every seed is above the
   reference's best (21.2 at least, against 20.3 at most).
2. **Held.** test chains move by −0.3.
3. **Failed as written, by a rise.** val retrieve moves by +4.8, outside the
   2 points; test retrieve +0.2, test compare −1.5, val compare +1.7. No
   figure falls by more than 1.5.
4. **Failed.** Unanswerable chains answered rise to 31.1 % for core_read.

The rule written before the run (1 and 3 hold) is not met. What the figures
say beyond it: more link wordings help in the direction predicted, on every
seed, and cost nothing on test; but six wordings do not carry core_read to
30 %, and it answers more chains it should leave (right +3.7, wrong +4.7,
abstained −8, from chains_read). The loop that reads the bridge gains most:
45.2 % of val chains right, 2.4 % wrong, 2.0 % of unanswerable ones
answered. Whether the change goes in is Franck's call on these figures.
