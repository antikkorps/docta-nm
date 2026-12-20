# num-shape: a number read by its count of digits

Written 2026-12-18 13:09, before any training of the arm.

## What was found

Test, the reference tour (what-names), questions and sentences all seen in
train, year asked on a one-hop dated sentence:

| sentence | n | right, seeds 1 to 5 | a one- or two-digit number answered |
|---|---|---|---|
| day as an ordinal | 55 | 70.9, 34.5, 38.2, 72.7, 60.0 | 7.3, 40.0, 41.8, 9.1, 20.0 |
| day as a number | 66 | 71.2, 40.9, 31.8, 59.1, 54.5 | 13.6, 39.4, 53.0, 25.8, 30.3 |
| month and year only | 22 | 86.4, 86.4, 86.4, 90.9, 90.9 | 0 on every seed |

So the day is answered for the year on wordings Read trained on: it is not
a matter of val's unseen question. The cores read every number as one token
(`<num>`, `words.py`): in "on 3 July 1970" the day and the year differ
only by their place around the month. Day and month questions could not
teach a difference the core cannot see.

## The arm

One change: a number becomes `<num_1>` to `<num_5>` by its count of digits
(five or more together), for Read only (`fit_read --num-shape`, branch
`num-shape`). The shape of a word, no value: nothing of the number's
meaning enters the core. Same data as the reference (the what-names twins,
no day question), same Evaluate cores, same command otherwise; seeds 2 and
3 first (the reference's two low seeds), then seed 1. Val loops on the
Ryzen.

## Predictions

- N1. Year asked on val, sentence with a day: at least 85 % on seed 2 and
  on seed 3 (reference 41.4 and 42.3). Month and year sentences stay at
  90 % or more.
- N2. Plain retrieve by predicate: within 3 points of the reference on the
  same seed, the guild asked with "What" aside (reported, known to swing).
- N3. What could go wrong: "year asked, any four-digit number answered".
  Wrong answers that are another year, on the birth-year question: no more
  than 3 points above the reference on the same seed (9.9 and 4.5 % of the
  day sentences on seeds 2 and 3; 9.0 on seed 1).

## What it decides

N1 held on both seeds: seed 1 is trained, and number shapes are proposed to
Franck for the recipe (Evaluate reads `<num>` too; whether it takes them is
part of that decision), with the day and month questions in the same tour.
N1 missed: the hypothesis is wrong, the diagnosis is taken up again and
nothing else is trained on it.

## Read (2026-12-18 15:46, seeds 2 and 3)

| year asked on val, sentence with a day | seed 2 | seed 3 |
|---|---|---|
| reference: right | 41.4 | 42.3 |
| number shapes: right | 83.8 | 89.2 |
| reference: a one- or two-digit number answered | 43.2 | 48.6 |
| number shapes: the same | 0 | 0 |
| number shapes: another year | 10.8 | 6.3 |
| number shapes: abstention (Evaluate's) | 5.4 | 4.5 |

- N1 missed on seed 2 (83.8 for 85), held on seed 3. The threshold was set
  without the floor of the two other errors; it stays missed as written.
  Month and year sentences: 91.0 and 96.4, as the reference.
- N2 missed. Seed 2: population 89.8 to 79.9, three- and four-digit numbers
  answered (51 of them, 5 in the reference). Seed 3: every family within 3
  points except the seat of a guild (11.7 to 8.1).
- N3 held: another year at +0.9 and +1.8 points.
- The guild asked with "What", a number answered: 177 questions on seed 2
  (3 in the reference), none on seed 3 (95 in the reference). It comes and
  goes with the seed in the reference too.

As written, seed 1 is not trained. What the arm shows: the day was answered
for the year because the two were one token; telling them apart removes the
error whole. Length as the way to tell them apart is not kept: it gives a
shortcut (population, seed 2) and it would not read a year of two digits.
`experiments/date-roles` follows.
