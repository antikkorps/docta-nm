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
