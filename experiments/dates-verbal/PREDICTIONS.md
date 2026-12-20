# dates-verbal: full dates and verbal forms, the whole chain retrained

Written 2026-12-16 14:08, before the run. Agreed with Franck the same day
(the step: "ok ça me va", and "je préfère que le cœur les lise": the core
reads dates itself, no tool reads them for it).

## Why

real-diag, real-search and real-unit (2026-12-16) looked for what loses the
questions on real text. Unknown words in a known structure cost little, and
shorter excerpts change nothing. What the supporting sentences show: 78 % on
cities write the year inside a full date ("born on December 9, 1966"); there
the cores are right 4 % of the time, against 22 % when the year stands alone,
and a third of their answers are a number of one or two digits, the day. The
templates only ever wrote a year alone after its verb.

## What changes

Branch `dates` (on `verbal-forms`, on `link-wordings`), recipe
`recipes/loop.toml` with `--verbal-weight 0.25 --date-weight 0.5`.

- **Full dates** (vocabulary step 6). A year given after "in", "since" or
  "to" may be written as a date; the fact and the answer stay the year. Seen:
  "March 29, 1432", "29 March 1432", "March 1432", "March 29th, 1432", "the
  29th of March 1432". val's own: "March of 1432", "29th March 1432". ood's
  own: "29 March, 1432", "March the 29th, 1432". A day never equals or nears
  a number the world states.
- **Verbal forms** (step 5): sentences on "be", the modals, "do", "made",
  "used", "given", "having"; val and ood write a seen structure with a modal
  train never pairs it with.
- **A fix carried with them**: a false claim now takes a common form as often
  as a true sentence (it took none, so the form marked the true side). train
  and test move for it; val and ood do not.

**The cost, said plainly.** For the first time a vocabulary step changes val
and ood: about a quarter of their sentences take a verbal form and a quarter
of their year sentences a date. Their totals are no longer comparable with
earlier runs. Every score is therefore read in three parts, by what the
question hinges on (a required fact written, in a required source, with a
date; else in a verbal form; else neither): the **plain** part stays
comparable with every earlier run, the two others measure the step.

## Calibration, before any training (2026-12-16)

A measure must move when it should and stay put when it should not. The
cores of record, which never met a date or a modal, were run on val with
and without the new forms (5 seeds, core_read, medians).

| part | without | with |
|---|---|---|
| retrieve plain | 79.2 | 79.5 |
| retrieve dated | 92.8 | 47.7 |
| compare dated | 85.9 | 69.3 |
| retrieve verbal | 82.6 | 82.4 |
| compare verbal | 74.9 | 70.2 |

- Dates: sound. What was asked beforehand (15 points lost on dated retrieve,
  10 on dated compare, 2 at most on plain) holds: −45.1, −16.6, +0.3.
- Verbal forms: **not** a measure of understanding. 10 points were asked on
  the verbal part; retrieve loses 0.4 and compare 6. A modal leaves the
  answer as it is, so a core may ignore it and be right. The forms go in for
  the words they bring; this run claims nothing about modals being read.

## Runs

- **Reference.** The link-wordings run (2026-12-15/16, same pipeline, five
  seeds): its cores on this step's val and test, read in the three parts.
  They stand for "the chain before the step".
- **Arm.** `just retrain-all` on the changed recipe, Mac, five seeds, then
  the loop on test and val.
- **Real text.** The arm's cores on cities and languages, as real-first.
- `ood` is not read.

## Predictions (core_read, val, medians over 5 seeds; odds)

1. Dated retrieve reaches at least 75 % (reference about 48). 65 %
2. Dated compare reaches at least 80 % (reference about 69). 55 %
3. No regression on the plain part: retrieve, compare and chain each within
   3 points of the reference, or above. 70 %
4. test accuracy stays within 2 points of link-wordings' (81.2), with dates
   and verbal forms now in test. 60 %
5. Real text, cities: the share of answers of one or two digits falls from
   32 % to under 15 %. 60 %
6. Real text, cities: retrieve accuracy at least doubles (3.9 % in
   real-first, so 7.8 % or more). 45 %
7. Chains, plain part: within 3 points of the reference (this step is not
   expected to move them). 65 % — Franck's question, 2026-12-16: nothing
   was changed for chains, so the same results? Yes on what did not change,
   up to the noise of a retrain, which this second run of five seeds also
   measures; link-wordings' reading is confirmed or not on it (val chains
   23.3 %, unanswerable chains answered 31.1 %).

## What it decides

The step goes in if predictions 1 and 3 hold.

Link-wordings (PR #180), agreed with Franck 2026-12-16 after its reading and
before this run: it stays a draft until this run is read, and goes in if, on
this run's plain part, val chains for core_read are again above the old
reference (19.6 %; link-wordings gave 23.3 %) and unanswerable chains answered
do not exceed link-wordings' 31.1 %. If the gain is gone, or the wrong answers
rise again, it does not go in and the chain work is taken up another way.
Franck decides on the two runs side by side.

## A limit found after the launch, before any reading of the run (2026-12-16 15:24)

On val no founding sentence carries a full date (0 of 9 472; births: 3 618 of
9 590). Val's own founding wording, "{s} has a founding year of {o}", has no
"in", "since" or "to" before the year, which is where a date is spliced. So on
val:

- predictions 1 and 2 are read on birth years only (222 retrieve questions,
  732 compare questions);
- there is no dated chain. Dated chains are read on test only (219 questions,
  seen wordings), as a description, with no threshold.

The thresholds and the rule are unchanged. The reference (link-wordings cores
on this data, Ryzen, 15:19) gives on val: dated retrieve 56.8 %, dated compare
69.9 %, plain retrieve 83.0 %, plain compare 75.7 %, plain chains 24.7 %; on
test, plain 82.6 %, dated 38.8 %.

For the next step: a val founding wording that can carry a date, and a
generator test that every dated predicate is dated in every split.

## Change of plan before the official reading (2026-12-17 06:35)

Agreed with Franck this morning: the loops of this tour run on the Ryzen, not
on the Mac. The pipeline on the Mac is stopped once the fifth seed's cores are
trained; its `loop-test` and `loop-val` steps do not run.

Why: a preview of four seeds on val (Ryzen, same code eb3776c, same data by
checksum, the tour's own checkpoints) already shows prediction 3 failing on
plain retrieve, whatever the fifth seed gives, and the cause is found (below).
A corrected tour is needed either way, and the Mac is the machine that trains
it. The reference itself was run on the Ryzen, so the comparison stays like
for like.

What is read, and counts as the reading of this tour: val and test, five
seeds, on the Ryzen, with the checkpoints' hashes. The thresholds and the
rules above are unchanged, for the step and for PR #180.

What was seen before this note, so nothing is hidden: val, seeds 1 to 4
(medians: dated retrieve 74.5, dated compare 82.5, plain retrieve 79.1, plain
compare 74.7, plain chains 25.6). Test has not been read.

The cause found on val: every train question starting with "What is the" asks
for a number (13 270 of 13 270); val's own guild question is "What is the
guild of {s}?". The cores answer it with a number (right answers 65.2 % in the
reference, 22.2 % in the tour). The other eight plain retrieve families are
level or better.

## Reading (2026-12-17, Ryzen, five seeds, core_read, medians)

Val, reference → tour:

| part | reference | tour | rule |
|---|---|---|---|
| dated retrieve | 56.8 | 73.9 | prediction 1 (75): missed |
| dated compare | 69.9 | 83.5 | prediction 2 (80): held |
| plain retrieve | 83.0 | 79.3 | prediction 3 (within 3): missed |
| plain compare | 75.7 | 75.4 | held |
| plain chains | 24.7 | 23.2 | held (predictions 3 and 7) |

Unanswerable chains answered: 31.4 → 29.0. PR #180's rule held (chains above
19.6, unanswerable chains answered under 31.1); it was merged.

Test, reference → tour (min–max over seeds for the tour):

| part | reference | tour |
|---|---|---|
| accuracy, all questions | 77.8 | 81.4 |
| plain, all | 82.6 | 84.1 (81.8–84.8) |
| verbal, all | 76.0 | 80.5 (78.2–81.2) |
| dated, all | 38.8 | 52.9 (51.2–71.8) |
| dated retrieve (143) | 21.0 | 46.2 (44.1–78.3) |
| dated compare (472) | 48.9 | 61.9 (59.3–75.0) |
| dated chains (219) | 29.2 | 37.9 (34.2–62.6) |
| plain chains | 77.5 | 80.0 |

Prediction 4 held: 81.4 against 81.2, within 2 points.

Dated questions on test are under val's (retrieve 46.2 against 73.9), and
they swing between seeds. Split by the form of the date (retrieve, right
answers per seed 1 to 5):

| | month and year | day, month and year |
|---|---|---|
| val (111 / 111) | 96, 90, 96, 97, 97 | 48, 58, 68, 53, 40 |
| test (22 / 121) | 91, 86, 91, 82, 91 | 36, 77, 73, 40, 37 |

With a day in the sentence the core often gives the day as the year: of the
wrong answers on that form, a number of one or two digits is 47, 28, 25, 46,
60 on val and 58, 7, 15, 53, 56 on test. With no day the year is read. Test
has mostly sentences with a day (121 of 143), val half; that is the gap
between the two. This is the limit on dated retrieve, and the "What" names
step does not touch it.

Verdict by the rule written above: predictions 1 and 3 do not both hold, so
the step does not go in as it is. The corrected tour (`what-names`) is judged
with the same rule.
