# real-diag: where the loop loses a question on real text

Written 2026-12-16 09:52, before the classes are counted. Agreed with Franck
the same morning ("oui il faut"): diagnose real text before choosing the next
vocabulary step.

## Why

real-first put the loop of record at 5.7 % on cities and 2.1 % on languages,
with an abstention that carries no signal. The plan was to raise the
vocabulary next. A calibration run on 2026-12-16 (cores of record on val with
and without sentences built on "may", "can", "should", which they never met)
moved retrieve by 0.4 point and compare by 6: unknown words in a known
structure cost little. So missing words are no longer the obvious cause, and
the stage that loses the questions must be named before a step is chosen.

## What is counted

No new run: the traces of real-first (2026-12-15, commit ecd7b17, 5 seeds,
`core_read`), cities and languages, answerable retrieve questions only.
Labels are used to sort the traces, never as an input.

A paragraph **supports** a question when it belongs to the article of the
question's subject and holds one of the question's accepted values as a
number of its own. Each question falls in one class per seed:

- **right**: the accepted answer.
- **S**, search: no supporting paragraph among the excerpts consulted.
  Split by what the loop did then (abstained, or answered).
- **C**, confront: a supporting paragraph was consulted, Evaluate said
  enough, and the loop left by `unresolved_contradiction`.
- **J**, judge: a supporting paragraph was consulted and the loop left by
  `not_found` (Evaluate never said enough).
- **W**, wrong: a supporting paragraph was consulted and the answer is
  wrong. Split: the value comes from a supporting paragraph, or not.

Also reported, as descriptions: how often Evaluate says enough at round 1 on
answerable and on unanswerable questions; the length of the excerpts in
words and the number of distinct years they hold, against the training
sources; the share of right answers among supported questions below and
above the median share of known words in the supporting paragraph.

Each figure is the median and range over the 5 seeds.

## Disclosure

Two cities traces (q00000, q00006, seed 1) were read while looking at the
format, before this was written: both said enough at round 1 and left by
`unresolved_contradiction`. Prediction 2 leans on them.

## Predictions (odds)

1. Search finds a supporting paragraph for fewer than half of the
   questions, on both domains. 60 %
2. Among the questions with a supporting paragraph consulted, class C is
   the largest, and more than half. 65 %
3. Evaluate says enough at round 1 for more than 80 % of the questions,
   answerable or not, within 5 points of each other. 60 %
4. Among supported questions, the share of right answers differs by less
   than 3 points between the two halves by known words. 55 % (few right
   answers: weak power, said as such in the reading)

## What it decides

Nothing by a rule. The reading names the stage that loses the most and what
real paragraphs have that training sources lack; the next step (negation,
structures, longer sources, the search query) is proposed from it.
