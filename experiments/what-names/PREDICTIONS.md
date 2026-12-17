# what-names: "What" questions asking a name

Written 2026-12-17 07:06, before the data of this tour exists. Code: branch
`what-names` (on `dates`), commit 0f7004f or its reviewed successor, named in
the launch note below.

## Why

On the dates-verbal tour (val, previews of four seeds, Ryzen), plain retrieve
fell under the reference by more than 3 points, and the whole loss sits in
one family: val's guild question, "What is the guild of {s}?".

| plain retrieve on val, core_read | reference | dates-verbal tour |
|---|---|---|
| guild question, right | 65.2 % | 22.2 % |
| guild question, wrong | 30.7 % | 70.8 % |
| the other eight families | level | level or better |

The wrong answers are numbers (410 of 414 on seed 3), mostly years. In train
every question starting with "What" asks a number (13 270 of 13 270); names
are asked with "Which" or "In which". The cores learnt the first word.
Sentence order plays a smaller part (answer first 23.5 %, subject first
36.8 %), and answer-first sentences are read well in the other families.

## The change

`--what-weight 0.5`: half of train's and test's questions about the city a
person lives in, or a guild is based in, are asked "What is the home city of
{s}?" / "What is the headquarters city of {s}?". The guild gets no such seen
question. val and ood do not change by a byte, so this tour is read on the
very questions of the reference and of the dates-verbal tour.

Left out on purpose, for a later step: a val founding wording that can carry
a date, and the test that every dated predicate is dated in every split.
Changing val now would blur this reading.

ood is not touched (Franck, 2026-12-17): it never crosses "What" with a
name, and stays as it is.

## Measure

Same as dates-verbal: core_read, val, medians of five seeds, loops run on the
Ryzen with the tour's checkpoints (hashes recorded), read in three parts
(dated, verbal, plain) and plain retrieve by family.

The measure is known to move: the guild family went from 65.2 to 22.2
between the reference and the dates-verbal tour while the other eight
families stayed level.

## Predictions

1. Guild question, right answers: at least 60 % (reference 65.2, tour 22.2).
   55 %
2. Guild question, wrong answers that are numbers: under a quarter of the
   questions (tour: about 70 %). 55 %
3. Plain retrieve as a whole: at least 80.0 %, that is within 3 points of the
   reference (83.0). 60 %
4. Dates are kept: dated retrieve at least 72 % and dated compare at least
   78 % (tour, four seeds: 74.5 and 82.5). 65 %
5. Plain compare and plain chains: within 3 points of the dates-verbal tour.
   65 %
6. The seat-of-a-guild family (right 6.1 % in the reference, 25.5 % in the
   tour) rises again, since its seen questions gain a "What" form: at least
   35 %. 40 %

## Calibration before the tour (written 2026-12-17 07:11, before the data exists)

Two things learnt since the lines above, both before any data of this tour:

- A review of the change raised a real doubt: both new questions hold the
  word "city". A core may learn "city asks a name" and keep "What is the"
  for numbers; val's guild question would stay wrong.
- The guild family swings between seeds. Right answers, seed by seed: the
  reference 10.8, 94.3, 65.2, 60.6; the dates-verbal tour 40.7, 31.5, 12.9,
  8.1. One seed says little.

So the tour is reordered, not lengthened: the Read cores of seeds 1, 2 and 3
are trained first, with the tour's own command, into the tour's own folder,
and each is run on val on the Ryzen with the dates-verbal Evaluate core of
the same seed. The wrong answers come from Read: in the examples the year
given is not even in the supporting sentence.

- C1. Guild question, right answers, median of the three seeds: at least
  55 % (dates-verbal, same three seeds: 31.5).
- C2. The other eight plain retrieve families: each within 3 points of the
  dates-verbal tour on the same three seeds, or above.

If C1 holds, the tour goes on with these three Read cores kept (their steps
are marked done) and the rest trained as usual. If C1 fails, nothing more is
trained: the first word was not the cause, or the two "city" questions are
not enough, and the diagnosis is taken up again. C2 is read and reported; it
does not stop the tour alone.

## What it decides

The three steps (verbal forms, dates, "What" names) go in together if, on
this tour, dated retrieve reaches 75 % and the plain part holds: retrieve,
compare and chain each within 3 points of the reference, or above. That is
the dates-verbal rule, unchanged, applied to the corrected tour.

PR #180 is judged on the dates-verbal tour, five seeds, as agreed.

## Launch note (2026-12-17 07:28)

Code: `what-names` 712866e (reviewed; `just test` 720 passed, 7 skipped; six
mutations of the code caught by its tests). Data build started on the Mac at
07:28 (root `what-0`), expected to stop at the sums check, since train and
test change. The dates-verbal pipeline was stopped at 07:19 with its five
seeds trained.

## Calibration read (2026-12-17 11:41)

Read cores of seeds 1, 2 and 3 trained on the new data (Mac, 08:34 to 11:01),
run on val on the Ryzen with the dates-verbal Evaluate core of the same seed.
val is identical by checksum to the dates-verbal tour's. Plain retrieve, by
family, right answers, dates-verbal → this data:

| family | seed 1 | seed 2 | seed 3 | median |
|---|---|---|---|---|
| guild (member_of) | 40.7 → 85.4 | 31.5 → 83.3 | 12.9 → 71.2 | 31.5 → 83.3 |
| seat (based_in) | 0.4 → 0.4 | 39.7 → 33.6 | 19.8 → 14.6 | 19.8 → 14.6 |

Guild, wrong answers: 56.1 → 11.6, 55.5 → 3.8, 85.4 → 25.9.

- C1 held: 83.3 for a threshold of 55. The tour was launched at 11:03, once
  two seeds were read (85.4 and 83.3: the median of three is then at least
  55 whatever the third gives), with the three Read cores kept.
- C2 held for seven families of eight (each within 1.2 points on the three
  seeds' median). It is missed for the seat: 19.8 → 14.6, the abstentions
  level (70.0 → 70.4), the wrong answers up (4.9 → 10.9, medians). As
  written, C2 does not stop the tour; the seat is read again on five seeds.
