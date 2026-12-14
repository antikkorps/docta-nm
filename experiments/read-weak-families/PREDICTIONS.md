# read-weak-families: where the Read core in the loop (read-full) fails, by family (2026-12-14, diagnostic, no training)

## Measured first (seen-joined set rebuilt, non-trap 1-hop retrieve "enough" examples, read-full s1-5, medians)

Right as written: birth 85.3, city 77.4, elevation 91.5, founded 81.6,
guild 75.6, height 88.3, members 80.6, population 81.7, seat 75.1. The
three entity-valued families are the three lowest.
Still answering the value after the subject is swapped out of its sentence
(binding): elevation 26.9, founded 22.8, members 20.0, seat 10.0; others
3.2-4.6.

## Hypotheses for the entity-family errors, written before the error count

On the wrong answers as written (1-hop city, guild, seat):
- M (dropped before measuring: step-joined holds no `mention` at all,
  0 of 60,384 test and 62,369 ood phrasings).
- E: Read answers another entity's full name present in the excerpts.
  Prediction: at least 40 % of entity-family errors.
- S: Read copies a part of the right name (multi-word span cut). Prediction:
  at least 20 % of errors are a strict part of the right answer.
- L: the answer overruns the right name (right name plus words).
- O: the rest.
Numeric families are the comparison (no mention can be a number).
Ground truth only classifies the errors.

## Error classes measured (07:36)

read_errors.py, read-full s1-5, medians over seeds, share of each family's
errors. Entity families (city / guild / seat): errors 23.5 / 23.4 / 25.5 %
of examples; another entity's full name 54.5 / 46.9 / 45.3 % of them (E:
**held**, >= 40 %); a part of the right name 0 (S: **refuted**); right
name plus words 0. By the fact the copied value belongs to: a name that is
no fact's value (a subject, e.g. a person, or a word) 39.5 / 58.8 / 48.6 %.
Numeric families: the same subject's other fact 22-57 %, the same predicate
for another subject 4-42 %.

## Hypothesis J, written before measuring it

Samples of guild errors (s3) put the right answer in a joined sentence
("X ..., while Y ...", "..., but ..."), the core copying a name of the
other clause. J: Read's error rate is at least twice as high when the asked
fact sits in a joined sentence as when it has a sentence of its own, on the
entity families; on numeric families the ratio is smaller.

## J measured (07:39)

Error rate, asked fact in a sentence of its own -> in a joined sentence
(read-full s1-5, medians): birth 6.2 -> 52.2, city 8.7 -> 58.8, elevation
1.5 -> 31.2, founded 4.0 -> 65.9, guild 11.1 -> 59.4, height 4.7 -> 50.6,
members 11.5 -> 61.9, population 5.0 -> 63.1, seat 13.6 -> 73.3. Ratio 5.3
to 21.4. J **held** on the entity families (5.3 / 6.8 / 5.4); its second
half wrong: the ratio is larger on numeric families, not smaller.

Why: read-full's training data (data/read, built 2026-12-02) holds no
joined sentence (", while " / ", whereas " / ", but ": 0 each; step-joined
Evaluate train: 66,596 / 66,119 / 67,866). The Read core in the loop never
saw the step-4 wording. ood holds no joins either (joined-e8 protocol), so
loop-joined-ood is not affected; test and real text are.
