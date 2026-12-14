# read-twins: each joined sentence teaches both its clauses (2026-12-14, 11:55, written before any code; principle agreed by Franck)

## Why

read-joined (experiments/read-joined) cut Read's errors on joined sentences
but not their cause. On 1-hop retrieve whose asked fact sits in a joined
clause (948 examples, read_pred.py), every seed answers with the other
clause of the right sentence (87-94 % of errors another predicate's value
or no fact's value, 91-96 % from the right sentence). Error rate by clause
mate, same subject / other subject: s1 33.0 / 40.0, s2 29.8 / 4.0, s3 24.7
/ 21.1, s4 24.7 / 18.1. Telling clauses apart by subject is learnt by one
seed in four; by predicate, by none. In Read's training data 28,420 answer
examples point into 13,663 joined sentences, 1,031 of which (7.5 %) have
both clauses asked; 1,220 of the 28,420 clause mates have a question at all.
Nothing makes what is asked the only way to pick the clause.

## What changes

Read data only, train split only: for each answer example (head "answer")
whose answer is stated only in joined clauses of the excerpts, one twin:
same excerpts, a retrieve question on the clause mate's fact (a train
retrieve template of the mate's predicate, 3 per predicate, picked by a
hash of the example; the mate's subject name in it), target the mate's
value, its source. Mates are facts the world states (never a liar copy).
Val unchanged, so val exactness compares with read-joined's. ood untouched:
its question templates are held out and twins only use train's. Ground
truth builds targets only, never an input.

Code in docta_train (TDD), branch from dev; data rebuilt from step-joined's
train and val with the Evaluate examples read-joined used. Recipe and
seeds as read-joined (fit_read --overlap --epochs 3, seeds 1-5, Mac GPU).

## Rules, fixed before launch (read-twins against read-joined s1-5)

1. The cause is fixed: on the 948 joined examples, error rate median over
   seeds at most 10 % with the clause mate about the same subject, at most
   5 % with it about another subject, and no seed above 15 % overall
   (read-joined: 38.4 / 9.8 / 21.9 / 19.6 overall, s1-4).
2. Nothing lost: single-sentence error median over the 9 families no more
   than 1 point above read-joined's; no seed under 60 % val exactness.
3. The loop gains: on step-joined test, whole loop, joined-pairs sK epoch 8
   with --confront read, Read sK (K = 1-3): core_read accuracy median not
   below read-joined's, chain accuracy median at least 2 points above.
All held -> read-twins is the loop's Read on test and real text (ood: a
separate reading, as for read-joined).

## Predictions (odds)

- criterion 1: 55 % (twins force the choice; the predicate words differ
  between question and sentence, which the core must still map)
- criterion 2: 80 %
- criterion 3: 65 % (chains need the bridge's clause in joined sentences)

Agreed by Franck (12:00), as written.

## Data and launch note (12:01)

Code: branch read-twins 4c5412f (read_data --twins). The review found twins
whose excerpts held a liar claiming the mate's fact (135, 0.5 %): a trap
taught to Read through a side door; fixed in TDD (no twin then). Data:
167,219 train examples = read-joined's 139,225 unchanged (cmp) + 27,994
twins; val byte-identical to read-joined's. Every twin's target is in its
sources. Twins follow their originals: each Evaluate round and each compare
option of a joined answer gets one, as originals do. Training at dev
8cc8332 (fit_read unchanged), chained after read-joined s5 (run-read-twins.sh).

## Reading (17:11)

All five seeds trained (s1 13:17 … s5 17:09), each measured on the Ryzen
with read_errors and read_pred, the loop on s1–3 (loop-test-read.sh).

| seed | joined errors | same-subject mate | other-subject mate | single median / max | best val |
|---|---|---|---|---|---|
| s1 | 19 (2.0 %) | 0.0 | 2.6 | 0.4 / 1.7 | 82.5 |
| s2 | 41 (4.3 %) | 6.5 | 3.7 | 0.0 / 0.5 | 78.4 |
| s3 | 4 (0.4 %) | 0.0 | 0.5 | 0.2 / 0.9 | 82.4 |
| s4 | 27 (2.8 %) | 4.7 | 2.3 | 0.0 / 0.9 | 79.2 |
| s5 | 25 (2.6 %) | 4.7 | 2.0 | 0.0 / 0.9 | 76.9 |

read-joined, same measures: joined 38.4 / 9.8 / 21.9 / 19.6 / 32.2 %;
single median over families 0.0 (s2), 0.0, 0.2, 0.9 (s5).

Loop on step-joined test (core_read, joined-pairs sK epoch 8, --confront read):

| | accuracy | justified | chain | traps fooled |
|---|---|---|---|---|
| read-joined s1 / s2 / s3 | 74.7 / 80.6 / 77.5 | 74.2 / 80.3 / 77.0 | 67.6 / 75.3 / 69.5 | |
| read-twins s1 / s2 / s3 | 81.7 / 82.2 / 82.1 | 81.3 / 81.9 / 81.8 | 77.3 / 77.9 / 76.8 | 14.1 / 12.4 / 14.9 % |

1. **Held.** Same-subject mate median 4.7 % (≤ 10), other-subject 2.3 %
   (≤ 5), worst seed 4.3 % overall (≤ 15). Joined errors fall 5 to 50-fold
   by seed, and the seed spread closes (0.4–4.3 against 9.8–38.4).
2. **Held.** Single-sentence median over families 0.0–0.4 by seed, within
   read-joined's 0.0–0.9; lowest best val 76.9 (≥ 60).
3. **Held.** Accuracy median 82.1 against 77.5 (+4.6); chain median 77.3
   against 69.5 (+7.8, rule +2).

All three held, as were the odds (55 / 80 / 65 %): read-twins is the loop's
Read on test and real text. Its `ood` reading is a separate protocol, to
write before it runs.
