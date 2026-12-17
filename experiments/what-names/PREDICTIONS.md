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

## Stop rule inside the tour

Seed 1 is previewed on val as soon as its two cores are trained. If its
guild question is right under 35 % of the time, the tour stops there and the
diagnosis is taken up again: the first word was not the cause, or not the
whole cause.

## What it decides

The three steps (verbal forms, dates, "What" names) go in together if, on
this tour, dated retrieve reaches 75 % and the plain part holds: retrieve,
compare and chain each within 3 points of the reference, or above. That is
the dates-verbal rule, unchanged, applied to the corrected tour.

PR #180 is judged on the dates-verbal tour, five seeds, as agreed.
