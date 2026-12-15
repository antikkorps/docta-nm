# real-first: the loop on real text, first reading

Written 2026-12-14 21:21, before any run. Agreed with Franck 2026-12-15 06:31.

## Why

Real text is the must for end of February. The labels are now checked by hand:
150 labels, then 30 fresh natural absences after the date rule (#176), 0 wrong
of 30. The loop of record has never been scored on cities or languages. This
is the first reading: it measures, and decides nothing yet. Its predictions
are written down so that a surprise is visible.

## What runs

- Data: `data/real/{cities,languages}` after #176 and #177 (cities 873
  questions, languages 364). The frozen corpora match SHA256SUMS. Loaded
  with `realtext.load`. The cores are frozen at inference: never trained or
  tuned on real text.
- Loop of record, 5 seeds (K = 1–5): Evaluate joined-pairs sK epoch 8 for
  every seed (the rule fixed on `ood`; no epoch picked per seed), Read read-twins sK, `--confront read`. Next to it, `keyword` and
  `rule_evaluate`.
- Checkpoint hashes are recorded next to the scores.
- Reported per domain: accuracy and justified accuracy on answerable
  questions, abstention P/R/F1, wrong abstentions, by shape (retrieve,
  chain, compare) and by kind of absence (natural, redacted). Each core
  number is the median and range over the 5 seeds.
- The label error measured by hand is printed next to the scores.

## Predictions (odds)

1. The core's abstention F1 is above keyword's on both domains, as a
   median over seeds. 65 %
2. The core's justified accuracy on answerable retrieve questions is at
   least keyword's on cities. 50 % (real wordings are far from the
   training templates; coverage 59 % for cities, 49 % for languages)
3. The core's chain accuracy is below 15 % on both domains. 80 %
4. The seed range of the core's accuracy is wider on real text than on
   step-joined test. 70 %
5. Languages score below cities for the core. 70 % (lower coverage,
   release years)

No pass/fail rule: this reading sets the baseline that later steps (chains,
vocabulary) will be judged against on real text.

## Launch note 2026-12-15 06:31

On the Mac CPU at commit ecd7b17 (dev, after #177), in a worktree of its own.
The 5 seeds of one domain run in parallel, one thread each. The corpora
match SHA256SUMS. Script: `run-real-first.sh`. It logs the checkpoint
sha256 to `hashes.txt`.

## Reading 2026-12-15 07:28

The run went from 06:31 to 07:24 with no failure. Each core figure is the
median over 5 seeds, with the range in brackets. Justified accuracy shows
"—" on real text, because a paragraph carries no fact ids. Prediction 2 is
therefore read on plain accuracy.

| | cities | languages |
|---|---|---|
| core accuracy | 5.7 (4.0–8.1) | 2.1 (1.2–4.9) |
| core retrieve accuracy | 3.9 (2.9–6.1) | 1.9 (0.6–5.8) |
| core chain accuracy | 0.0 (all seeds) | 0.0 (all seeds) |
| core abstention F1 | 0.47 (0.40–0.52) | 0.43 (0.39–0.52) |
| core abstention precision | 0.33–0.36 | 0.31–0.36 |
| core wrong abstentions | 74 % (50–85) | 63 % (44–94) |
| keyword accuracy / retrieve | 6.9 / 7.4 | 3.3 / 3.2 |
| keyword abstention F1 | 0.25 | 0.45 |
| always_abstain abstention F1 | 0.50 | 0.50 |

1. **Failed.** The core's F1 is above keyword's on cities (0.47 against
   0.25), but below it on languages (0.43 against 0.45).
2. **Failed.** On cities retrieve the core scores 3.9 against 7.4.
3. **Held.** Chains are at 0 % for every seed.
4. **Held.** The accuracy range on cities is 4.1 points, against 0.5 on
   test (81.7–82.2, read-twins 3 seeds). Wrong abstentions range 50–85 %.
5. **Held.** Languages score below cities, 2.1 against 5.7.

Main finding: **abstention carries no signal on real text.** Its precision
sits at the share of unanswerable questions (0.33) for every seed. The core
abstains just as often on answerable questions as on the others. Seeds
differ only in how much they abstain, and that alone moves F1. Natural and
redacted absences get the same recall. The core does not see, in real
text, what makes a question answerable.

This is the baseline that chains and vocabulary will be judged against.
