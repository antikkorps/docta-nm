# date-roles: the numbers of a date read as its day and its year

Written 2026-12-18 15:20, before any training of the arm. Follows
`experiments/num-shape`, whose first seed removed the day answered for the
year (48 of 111 to 0) and brought a shortcut by length with it: population
lost 10 points, three- and four-digit numbers answered.

## The arm

A deterministic reader (`docta_train/dates.py`, branch `date-roles`,
commit cdc9a26, after an independent review) finds the numbers of a date by the date's grammar and gives
each its role, `<day>` or `<year>`; every other number stays `<num>`, as in
the reference. Read only (`fit_read --date-roles`). A role, not a length:
"3 July 20" still holds a year. Eras are not read yet.

The reader against the generator's templates, before training: every source
outside traps read right (train 221 018 of 221 018, val 33 507 of 33 507,
test 30 343 of 30 343); trap sources set aside because their text states
another year than the fact, on purpose.

Data: the day-questions data (`/Volumes/dd_mac/runs/day-1`), the one the
tour would train on. Evaluate: the what-names cores, same seed. Seeds 2 and
3 first, then seed 1. Val loops on the Ryzen. The same seeds read so far, on
"year asked on val, sentence with a day":

| | seed 2 | seed 3 |
|---|---|---|
| reference | 41.4 | 42.3 |
| day and month questions alone | 32.4 | 12.6 |
| number shapes alone (reference data) | 83.8 | 89.2, read after this note was pushed |

Known limits, stated before the run: the flag that marks excerpt words the
question also holds would count a role as such a word, and no question holds
a date (0 of 162 054 in train, val and test); the date forms kept for ood
are not read by the reader, which is Franck's call before any ood read, and
does not touch this arm (val only).

## Predictions

- R1. Year asked on val, sentence with a day: at least 80 % on seed 2 and
  on seed 3, the day answered in 2 % of them or fewer. The ceiling is known
  this time: about 5 % are abstentions decided by Evaluate and about 10 %
  another year.
- R2. Plain retrieve by predicate: within 3 points of the reference on the
  same seed. Population in particular (number shapes lost 10 points there).
- R3. The guild asked with "What": expected not to be settled by this arm.
  It was answered with a number with no shape at all (calibration, seeds 1
  and 2). Reported, and diagnosed apart.

## What it decides

R1 and R2 held on both seeds: seed 1 is trained and the full tour is
launched on the day-questions data with `--date-roles` for Read, its own
rule unchanged (`experiments/day-questions`). Otherwise nothing more is
trained and the diagnosis is taken up again.

## The reader and ood (2026-12-18 16:00)

Franck's decision: the two date forms kept for ood ("3 July, 1970" and "July
the 3rd, 1970") are added to the reader: a date reader has no reason to
ignore common ways to write a date. It is said here so the ood score is
read knowing it: on dates, ood no longer measures an unseen form for the
reader, only for the core. Commit 4b7410c (branch `date-roles-ood`), the
tour's code if the arm holds. The reader on every source outside traps:
train, val and test unchanged (all read right), ood 31 237 of 31 237. The
arm's cores are trained at cdc9a26; the two commits read train and val
alike.

## Seed 2 read, and the population diagnosis (2026-12-18 17:55)

Seed 2, val: year asked on a sentence with a day 83.8 (reference 41.4), the
day answered 0 times: R1 held. R2 missed: population 89.8 to 74.0 (the
altitude of the same city or a year answered); every other family within 3
points; the guild asked with "What" at 94.9, no number answered.

Franck's decision: the population loss is treated before any tour.

What the training reports already show (val questions never seen in train,
score at epochs 1, 2, 3 of each Read core trained so far):

| "How many inhabitants does _ have?" | epochs 1, 2, 3 |
|---|---|
| reference, seeds 1 to 5 | all between 91 and 100 |
| day questions alone, seeds 1 to 3 | all between 98 and 100 |
| number shapes, seed 2 | 72, 94, 85 |
| number shapes, seed 3 | 99, 100, 100 |
| date roles, seed 2 | 92, 94, 83 |
| date roles, seed 3 | 100, 100, 100 |

Other unseen questions swing as much from one epoch to the next in every
run, the reference included (the guild: 4, 40, 92 on seed 1; 99, 99, 63 on
seed 2). Two readings are open: the swing of unseen wordings fell on
population on seed 2, or telling date numbers apart costs something on
population that only shows on some seeds.

The test, written before it runs: Read with date roles on seeds 1, 4 and 5,
same command, and the same line of the training report (no loop needed).

- P1. If the kept epoch is at 95 or more on at least two of the three new
  seeds, the loss is the swing of unseen wordings: it is treated by more
  question wordings in train (next vocabulary step), and the median of five
  seeds is expected to hold in the tour.
- P2. If it is at 90 or less on two or more, date roles cost on population:
  the cause is looked for in the tokens before any tour.
- Between the two: both seeds are read in full and nothing is concluded.
