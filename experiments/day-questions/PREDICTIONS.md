# Day and month questions: predictions and rules

Written 2026-12-17, before any code or data of this step.

## Why

The dates-verbal tour reads a year well when the sentence gives month and
year (val, five seeds: 90 to 97 % right) and badly when it also gives a day
(40 to 68 %): the core answers the day ("Her birth dates back to 23rd August
1947", answer 23). See `experiments/dates-verbal/PREDICTIONS.md`, reading.
In train every question about a dated sentence asks the year, so nothing
makes a core tell the day from the year: either number can be learnt as "the
number of the date", and which one is learnt swings with the seed.

## The step

A question may now ask the day or the month of a date, in train and test
only (seen wordings), as the "What" names step did.

- Agreed with Franck 2026-12-17: order 1 then 2. **1 (this step):** the day
  and the month stay decor, no fact records them; the question is asked only
  when exactly one sentence of the world writes the fact with a date, so the
  answer is one and the same whatever is consulted (train: 14 996 year facts
  have exactly one dated sentence with a day; 39 have more than one dated
  sentence). **2 (later, with date comparison):** the date becomes a property
  of the fact, a new schema version.
- Opt-in weight, default 0, own stream; weight 0 moves no byte. val and ood
  are identical by checksum before and after.
- A question on a fact under a trap (false claim, copy, undecidable) never
  takes these forms.
- The answer is the day as a number, or the month's name. How a day written
  as an ordinal ("23rd") is scored is settled when the code is written, and
  noted here before the data is built.

My proposals, not yet discussed: the wordings ("On which day of the month
was {s} born?", "In which month was {s} born?", and the same for founding);
the weight (half of the eligible year questions keep asking the year).

## Reference

The what-names tour (running since 2026-12-17 11:03), same pipeline, five
seeds, read on the Ryzen. Numbers below quoted "now" are the dates-verbal
tour's, the only ones read at the time of writing.

## Predictions (core_read, val, medians over 5 seeds; odds)

1. Year asked, sentence with a day: at least 80 % right (now 53; seeds 40 to
   68). 55 %
2. On that form, wrong answers of one or two digits: under 10 % of the
   questions on every seed (now 23 to 54 %). 50 %
3. Year asked, month and year only: stays at 90 % or above. 80 %
4. Dated retrieve as a whole: at least 75 % (now 73.9). 65 %
5. Dated compare: within 3 points of the reference, or above. 70 %
6. Plain retrieve, compare and chain: each within 3 points of the reference,
   or above. 70 %
7. Test, the new questions themselves: day right at least 70 %, month right
   at least 80 %. 50 %

## Calibration before the tour

As for what-names: the Read cores of seeds 1, 2 and 3 are trained first, in
the tour's folder, and run on val on the Ryzen with the reference's Evaluate
core of the same seed.

- C1. Year asked, sentence with a day, median of the three seeds: at least
  70 % (dates-verbal, same seeds: 48, 58, 68).
- C2. Plain retrieve families: each within 3 points of the reference on the
  same seeds, or above.

If C1 holds the tour goes on; if not, nothing more is trained and the
diagnosis is taken up again. C2 is read and reported.

## What it decides

Unchanged: the steps (verbal forms, dates, "What" names, day and month
questions) go in together if dated retrieve reaches 75 % on val and plain
retrieve, compare and chain are each within 3 points of the reference, or
above.

## Notes from writing the code (2026-12-17, before any data of the step)

- The questions are set after the traps, on their own stream: no source, no
  trap and no other question moves. Only the wording and the answer of the
  questions taken change.
- A day written as an ordinal: the answer is the number ("23" for "23rd").
  The reader splits "23rd" into "23" and "rd" and copies the digits, so the
  ordinal needs no rule of its own.
- Size. About one question in seventeen worlds can ask a part, so some 800
  in train; half take it: about 400 day or month questions, as many as the
  year questions left on such sentences. A question that can takes the day
  half of the time when its date has one, else the month.
- The weight stays 0.5 (my proposal above, kept): at 1 the reader would
  never meet a year retrieve question on a dated sentence out of a trap.
- A known side effect: a question under a trap never takes these forms, so
  among the year questions on a dated sentence the share under a trap rises.
  To be read on the tour (trap scores, dated part) with the rest.

## After the code review (2026-12-17, still before any data of the step)

A review of the first version (diff and spec only) found two real faults,
both fixed before any data was built:

- **A shortcut to an answer.** Every day or month question had an answer and
  none was under a trap, while about a third of the year questions have no
  answer: the wording alone said "there is one". Now a question about a year
  no source states may ask a part too, at odds set so that a part question
  goes unanswered about as often as a year question (a generator test holds
  the two shares within 0.12). Measured on train's first 1 200 worlds: 703
  answerable one-hop year questions, 88 of which can ask a part; 314
  unanswerable ones.
- **A day standing twice in the source** (two people born on a 24th in one
  source; 1 of 47 day questions): the reader counts every place the answer
  stands as right. A part is now asked only if its answer stands once in the
  required source.

What stays, known and written: no part question is under a trap (a false
claim would draw a date of its own). It goes with order 2, where the date
becomes a property of the fact. val has no part question, so the tour's
scores do not see it; it is a limit of train, not of the measure.

Test now holds questions earlier tours did not: test scores of this tour
are not comparable with theirs as a whole, only part by part.

## The reference, now read (2026-12-18 10:16)

The what-names tour is read (`experiments/what-names/PREDICTIONS.md`). On
val, core_read, five seeds: dated retrieve 69.8; year asked on a sentence
with a day 42.3 right (75.7, 41.4, 42.3, 33.3, 61.3), the day answered on
42.3 % of these questions; month and year only 97.3. The predictions above
keep their thresholds; "now" reads with these numbers.

## Launch note (2026-12-18 10:16)

Code: `day-questions` 2ff2e38 (`just test` on the Ryzen: 720 passed, 7
skipped). Data built on the Mac 09:01 to 10:07; the run stopped at the sums
check as expected. val and ood are identical byte for byte to the what-names
tour's; label, pairs, twins and worlds differ for train and test only, and
the new sums are recorded in 2ff2e38.

The built data, read before any training:

| | train | test |
|---|---|---|
| day questions | 357, of which 111 without an answer | 39, of which 8 |
| month questions | 471, of which 135 without an answer | 62, of which 29 |
| answerable ones whose answer is the date's and stands once in the required source | 582 of 582 | 64 of 64 |
| under a trap | 0 | 0 |
| year-form one-hop questions left | 6 198 (2 074 without an answer) | 778 (276) |

Without an answer: 30 % of the part questions in train, 33 % of the year
ones. Test holds 31 answerable day questions and 33 month ones: prediction 7
is read knowing one question weighs 3 points.

Calibration as written, with two precisions: the Evaluate cores are the
what-names tour's (the reference), epoch 8, same seed; the val loops run on
the Ryzen (code 2ff2e38, val by checksum `7fec2da1…`), each handed over as
soon as its Read core is trained on the Mac. C1 is read against the same
three seeds of the reference: 75.7, 41.4, 42.3 (median 42.3).

## Calibration read (2026-12-18 13:09, seeds 1 and 2; seed 3 added when its loop ends)

| year asked on val, sentence with a day | seed 1 | seed 2 |
|---|---|---|
| reference (what-names tour) | 75.7 | 41.4 |
| day and month questions in train | 39.6 | 32.4 |
| of which the day is answered | 50.5 | 53.2 |

C1 is lost whatever seed 3 gives: the median of three cannot pass 39.6. As
written, no tour is trained and the diagnosis is taken up again. C2: the
plain retrieve families are within 3 points of the reference, except the
guild asked with "What" (reference 84.4 and 94.1, here 57.1 and 32.9: a
number is answered). That wording already swung in the reference's own Read
report from one seed and one epoch to the next (0.92, 0.99, 0.59 at the kept
epoch; 0.32 at the last epoch of seed 3).

Seed 3, read at 13:43: 12.6 (reference 42.3); median of the three 32.4.

The diagnosis moves to `experiments/num-shape`.
