# real-unit: consulting sentences instead of passages on real text

Written 2026-12-16 10:24, before any count or run. Franck, the same morning:
the direction is right, and it must be validated by a measure.

## Why

real-diag and real-search (2026-12-16) name two losses on real text. Search
puts a supporting passage in the first 5 for about half of the questions,
and in the first 20 for three quarters or more; and with a supporting
passage in hand the cores answer right about 7 % of the time. A passage
holds 50 to 86 words (median), a training source 23; the Read core takes
576 tokens, question and excerpts together, so depth cannot be bought with
passages. One sentence per excerpt is both: closer to what the cores were
trained on, and three times as many excerpts in the same reading.

## What changes, and what does not

Only the unit and the number of excerpts. The corpora are cut one sentence
per source (`passages.chunks` with a limit of one word: a sentence stays
whole), each keeping its article and section title; the redactions apply to
the articles first, as before. Same cores of record, frozen (joined-pairs
epoch 8, read-twins, seeds 1–5), same query (the whole question), same
`--confront read`, same labels and scorer. The probe is a script outside
the repo calling the loop with another number of excerpts: no change to the
loop is merged on this reading alone.

## Stage 1, search alone

Share of the answerable retrieve questions with a supporting sentence (of
the subject's article, holding an accepted value as a number of its own)
among the first k sentences, k = 5, 10, 15, 20, for the whole question.

## Stage 2, the loop

- **U5**: sentences, 5 excerpts (the unit alone).
- **U15**: sentences, 15 excerpts (unit and depth; `readable` still drops
  what does not fit 576 tokens).
- Reference: real-first (passages, 5 excerpts), read on 2026-12-15.

Reported as real-first's table, median and range over 5 seeds, and
real-diag's classes for U15.

## Predictions (odds)

1. Stage 1: a supporting sentence is among the first 15 for at least 65 %
   of the questions on cities and 50 % on languages (passages at 5: 54.2
   and 40.4). 55 %
2. U15 at least doubles the core's retrieve accuracy on cities (3.9 %, so
   7.8 % or more). 50 %
3. U5 alone is above real-first on cities retrieve accuracy. 55 %
4. U15's abstention precision on cities is above 0.40 as a median (0.33 to
   0.36 in real-first: no signal). 35 %
5. Chains stay at 0 % in both arms. 85 %

## What it decides

If U15 at least doubles retrieve accuracy on both domains, consulting
sentences is proposed to Franck as the loop's way on real text (its own PR,
with tests), and the synthetic splits are scored the same way before
anything is kept. If not, the cores' training comes next: longer sources
holding several facts.
