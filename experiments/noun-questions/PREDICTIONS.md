# noun-questions: a question built from a lead and a noun (2026-12-20)

## Where it comes from

The relation-clauses arm (rc-1) lost val's own guild question on seed 3:
"What is the guild of {s}?" asked bare reads at 38.0, its reference at
99.1 (experiments/relation-clauses). The sentence is not the cause:
rewriting it with a seen clause leaves the rate at 24. The core answers a
number 602 times in 797, a member count 422 times. In training "What is
the ... of {s}?" asks a number 16,630 times and a name 4,929 times, with
two nouns only ("home city", "headquarters city", worldgen's
`what_names`): the core reads the lead, not the noun, and "guild" was
never the noun of a question.

## Hypothesis

A core reads the noun of a question when the lead cannot stand for the
kind of answer and the noun has been asked: with six leads each asking a
name about as often as a number, and each noun ("guild" too) asked by all
six, val's question is a new combination of two parts the core knows, and
is read as asking a name on every seed and epoch.

## Arm

One change against rc-1: `--noun-weight 0.5` at generation (worldgen's
`noun_questions`: "{lead} {noun} of {s}?", a question asking a name takes
a form at that share, one asking a number a quarter as often). No lead is
"What is" or "What was"; the elevation has no noun (ood's own question is
"What is the elevation of {s}, in metres?"); a lead writes no word the
sources write but "is" and "the", so the search reads a form as it reads
the question it replaces. A noun form is drawn before the "What is the
home (or headquarters) city of" form, which so falls from a half to a
quarter of the city questions. Code: branch `noun-questions-arm`, commit
2f52965 (the noun-questions commits on `relation-clauses-arm`). Everything else as rc-1,
`--clause-weight 0.25` included: the fall shows there, and one thing
changes at a time. Read as rc-1, seeds 3 and 4, each epoch's core kept
(`relation-clauses/keep_epochs.py`). References: rc-1's cores, by epoch.

val and ood take no form, so the arm's val is rc-1's wherever the worlds'
names did not move; checked before training (`cmp` of the two val files,
and the count of each lead in train).

Measure: `relation-clauses/by_wording.py` on qg-1's val, the questions
asked bare, as in the relation-clauses reading (calibrated there).

## Predictions

On qg-1's val, both seeds:

- **N1.** "What is the guild of {s}?" asked bare reads at 95 or above at
  epochs 2 and 3 (rc-1: 41.0 and 38.0 on seed 3, 95.2 and 89.2 on seed 4).
- **N2.** val's two other "What was the ... of {s}?" questions (founding
  year, birth year) stay at 97 or above at epochs 2 and 3 (rc-1: 97.6 to
  100).
- **N3.** The kept core's exact answer over all bare questions is at 86.0
  or above on seed 3 (rc-1: 84.6; the guild question alone is worth 2.5
  points) and not under rc-1's by more than 0.5 point on seed 4 (88.0).

Read with no prediction, since the arm does not touch them: the seat
("Which city is the seat of {s}?", 79.4 at epoch 3 on rc-1's seed 4), the
comparisons ("which lies higher" at 77.6 and 87.3 on rc-1's seed 3), and
rc-1's R5 table on the held clause.

## What follows

- N1 to N3 hold: the form enters the recipe; the seat and the comparison
  are read on these cores to say what is still owed, then five seeds.
- N1 missed: the core does not read the noun even when the noun was asked;
  read what it answers and under which lead before anything else.
- N2 or N3 missed: the forms cost elsewhere; read by wording where.
