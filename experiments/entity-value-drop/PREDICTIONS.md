# Entity-value drop: diagnosis (2026-12-11)

## What we saw

On one-hop questions whose answer is an entity (`1hop:city`, `1hop:guild`),
some Evaluate seeds fall 8 to 14 points below the others on test and ood,
never on numeric answers:

| seed | family | val | test | ood |
|---|---|---|---|---|
| hedges-e8 s4 | city | 91.1 | 76.5 | 74.8 |
| hedges-e8 s4 | guild | 87.8 | 80.0 | 77.2 |
| hedges-e8 s2 | guild | 81.8 | 81.0 | 77.9 |
| openers-e8 s1 | guild | n/a | 82.2 | 78.8 |
| others | city, guild | 82-91 | 87-91 | 87-91 |

(balanced accuracy, `scratchpad/auc_family.py`). The symptom is always the
same: the share of "enough" falls from about 55 % to 38-46 %, and AUC falls
too (0.86 against 0.94-0.97), so it is not only a threshold. The kept epoch
is chosen on val, and val does not show the s4 city drop.

We fix this before going on rather than letting the 5-seed median hide it.

## What runs

A diagnosis, no training. hedges-e8 s4 (epoch 6, the faulty seed) against
hedges-e8 s3 (epoch 8, a sound seed, same data and recipe), on the
`step-hedges` evaluate examples of val and test, families `1hop:city` and
`1hop:guild` only. **ood is not read**: it was read once already.

Ground truth only selects and labels groups (which sentence carries the
asked fact, its template), never enters the models.

For each group: n, and each seed's balanced accuracy, recall on "enough"
examples, and the gap s3 - s4. Groups:
1. question template;
2. template of the sentence carrying the asked fact (positives);
3. that sentence plain (template filled exactly) or decorated (opener,
   hedge, join: anything around it);
4. name shape of the value (characters, syllable-like vowel groups) and of
   the subject (one or two words);
5. split (val, test) share of each group, to see what test has that val
   lacks.

## Reading rule, fixed before

A hypothesis is **supported** when the s3 - s4 recall gap in one group is at
least twice the gap over the family, on n >= 50, and the group's share is
larger in test than in val (that would explain val missing it).
- H1 wording: a question or sentence template concentrates the gap.
- H2 names: a name-shape bin concentrates the gap.
- H3 decoration: decorated sentences concentrate the gap.
- H0 none concentrates it: the gap is spread evenly, a seed-level fault
  (initialisation, an unlucky optimum) rather than a data blind spot.

## Predictions (odds)

- H3 decoration supported: 35 %. hedges-e8 is the arm that adds hedges,
  and a hedge between name and value may cut the link the core reads.
- H2 names supported: 25 %.
- H1 wording supported: 20 %.
- H0: 20 %.

## What follows

- H1, H2 or H3: a fix in the data (the missing case trained), as its own
  arm, one change, three seeds, and val checked to hold the case so that
  epoch choice sees it.
- H0: a per-family check in epoch selection, or more seeds, and a report
  that says the instability is real.
