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

## Launch note 2026-12-16 10:25

Protocol pushed first (c269156). Stage 1 counted on the Mac (10:29); stage 2
on the Ryzen, dev 79f41ed, 10:25 to 11:16, no failure, checkpoint hashes in
`hashes.txt`. Sentences: 97,434 on cities and 23,133 on languages, 17 and 15
words as medians.

## Reading 2026-12-16 11:17

Stage 1, a supporting sentence among the first k (whole question):

| | k=5 | k=10 | k=15 | k=20 |
|---|---|---|---|---|
| cities | 39.7 | 48.2 | 55.5 | 60.3 |
| languages | 35.3 | 50.0 | 54.5 | 59.0 |

Stage 2, `core_read`, median and range over 5 seeds (real-first: passages,
5 excerpts):

| | real-first | U5 | U15 |
|---|---|---|---|
| cities accuracy | 5.7 (4.0–8.1) | 3.8 (3.3–9.5) | 5.0 (4.0–8.1) |
| cities retrieve | 3.9 (2.9–6.1) | 4.5 (3.2–8.7) | 4.2 (3.7–6.6) |
| cities chain | 0.0 | 0.0 | 0.0 |
| cities abstention precision | 0.33–0.36 | 0.35 (0.34–0.37) | 0.35 (0.33–0.37) |
| cities wrong abstentions | 74 (50–85) | 72.7 (51.7–85.4) | 58.2 (49.3–85.9) |
| languages accuracy | 2.1 (1.2–4.9) | 4.9 (0.4–6.2) | 3.7 (0.4–6.6) |
| languages retrieve | 1.9 (0.6–5.8) | 3.8 (0.6–6.4) | 4.5 (0.6–7.1) |
| languages chain | 0.0 | 0.0 (0.0–5.0) | 0.0 (0.0–5.0) |

1. **Failed.** A supporting sentence is among the first 15 for 55.5 % on
   cities (65 asked) and 54.5 % on languages (50 asked, held alone).
2. **Failed.** U15 gives 4.2 % on cities retrieve, against 3.9 %.
3. **Held, inside the seed range.** U5 gives 4.5 % against 3.9 %.
4. **Failed.** Abstention precision stays at 0.35: no signal.
5. **Held on the medians.** Chains are at 0 %; one language seed reaches 5 %.

So the unit is not the cause. In U15 the excerpts read hold 24 words and one
year (medians), as a training source does (23 words), and with a supporting
sentence consulted (55.5 % of the questions on cities) the cores are right
for 4.2 %: the same share as with passages. Sentences are not proposed for
the loop on this reading.

What the supporting sentences show (U15; `real_unit_dates.py`):

| how the sentence writes the year | cities: share, right | languages: share, right |
|---|---|---|
| in a full date ("December 9, 1966") | 77.7 %, 4.3 % | 55.3 %, 4.3 % |
| after in / since / of ("in 1869") | 19.0 %, 22.5 % | 23.5 %, 5.0 % |
| month and year | none | 7.1 %, 0.0 % |
| other | 3.3 % | 14.1 %, 8.3 % |

Of the answers the cores give, 32 % on cities and 39 % on languages are a
number of one or two digits: the day of the month, read in place of the
year. The templates only ever wrote a year alone after its verb.

Not a prediction: these counts were made after the reading, to understand
it. They name a form of real text the cores were never shown (full dates,
and the opening "Name (born Month D, YYYY) is ...") where a single measured
habit, copying the number next to the verb, gives the wrong answer. On
cities, where the year stands as in training, the cores are right five
times as often (22.5 % against 4.3 %).
