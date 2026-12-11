# Subject binding: does a core check whose fact a sentence gives? (2026-12-11, written before the run)

## Why

Two faults found today may share a root:
- Evaluate: entity-valued families (city, guild, seat) spread across seeds
  in every arm (guild 84.7-91.3 on seen wording, experiments/val-seen);
  numeric families do not. An entity-valued sentence holds two names (the
  subject and the value), a numeric one holds one.
- Read 2 (read-openers10) answers with the right relation's value from
  another excerpt, about another subject, in 76 % of the retrieve answers it
  loses (experiments/read-retrieve-cost).

Franck's question (2026-12-11, 23:00): would climbing the vocabulary fix it?
Step 4 (joined sentences, several subjects and values in one sentence) is
the climb that exercises binding; joined-e8 is training.

## What runs

No training. A counterfactual probe like the carrier-word check: on
"enough" examples of the seen sets (experiments/val-seen; never trained
on), the asked subject's name in the sentence carrying the asked fact is
replaced by another person's or entity's name of the same kind from the same
world. The excerpts then state the relation for someone else: a core that
binds says "not enough" (Evaluate) or does not answer that value (Read).
Ground truth only picks the sentence and the replacement.

1. **Evaluate**, per family: mean P(enough) as written -> subject swapped;
   share of examples still judged "enough" after the swap.
   Cores: openers-e8 and hedges-e8 s1-5 (epochs from val-seen), then
   joined-e8 s1-3 on seen-joined when it is trained.
2. **Read**, retrieve questions with an answer: share of examples where
   Read still returns the asked value from the swapped sentence.
   Cores: read-common10 and read-openers10, seeds 1-5.

## Reading rule, fixed before

- A core **binds** on a family when the swap brings mean P(enough) below
  0.5 and at most 20 % of examples stay "enough" (Read: at most 20 % still
  answer the value).
- The **shared-root hypothesis** is supported when entity-valued families
  bind worse than numeric ones (still-"enough" share higher by 10 points or
  more, median over seeds) and the seeds faulty on seen wording (hedges-e8
  s2 guild, s4 and s5 seat; openers-e8 s4 guild) bind worse on those
  families than the sound seeds.
- **Franck's vocabulary lead** is supported when joined-e8 binds better
  than hedges-e8 (its reference) by 10 points or more on the still-"enough"
  share, median over seeds, on entity-valued families.

## Predictions (odds)

- Evaluate does not bind on most families (most still "enough" after the
  swap): 60 %. It was never trained on a sentence about the wrong subject
  with the right relation; the carrier-word check shows it reads the
  relation, nothing yet shows it reads the subject.
- Entity-valued families bind worse than numeric ones: 55 %.
- Faulty seeds bind worse than sound ones on their family: 45 %.
- read-openers10 binds worse than read-common10: 65 %.
- joined-e8 binds better than hedges-e8 by 10 points: 40 %.
