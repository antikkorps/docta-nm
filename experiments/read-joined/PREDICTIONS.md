# read-joined: the Read core on step-joined's data (2026-12-14, written before the data is built)

## Why

experiments/read-weak-families: read-full, the Read core of every loop
measure since 2026-12-08, was trained on data/read (2026-12-02), which holds
no joined sentence. Its errors are 5 to 21 times higher when the answer sits
in a joined sentence (founded 4.0 -> 65.9 %, seat 13.6 -> 73.3 %). Read was
retrained at vocabulary step 2 (read-openers10, rule held) but the loop kept
read-full after loop-openers (Read carried an ood retrieve loss); steps 3-4
never retrained Read.

## What changes

Data: `read_data` on step-joined train and val, `--evaluate` step-joined's
Evaluate examples (traps are left out by read_data), dev 3ff88bc, explicit
paths. Recipe: read-openers10's (`fit_read --overlap --epochs 3`, lr 1e-3,
warmup 4000, dropout 0.1), seeds 1-5, GPU (Mac), about 56 min a seed.
Five seeds, not ten: the effect read here is 5-20x, far above the ~4-point
GPU noise on Read's median.

## Rule, fixed before launch

Measured as in read-weak-families (read_errors.py, seen-joined set rebuilt,
non-trap 1-hop retrieve "enough" examples, medians over seeds), against
read-full s1-5:
1. Joined sentences learnt: on at least 7 of 9 families, the error rate in
   joined sentences is at most twice the rate in single sentences.
2. Nothing lost: single-sentence error rate, median over the 9 families, no
   more than 2 points above read-full's (8.7 / 11.1 / 13.6 ... per family,
   median 6.2).
3. No seed under 60 % val exactness (its own val).
All held -> read-joined is the loop's Read on test and real text; whether
it also replaces read-full on ood is a separate reading (loop-openers showed
a Read change can cost retrieve there), proposed to Franck after this one.

## Predictions (odds)

- criterion 1: 75 % (Evaluate learnt the joins at step 4; Read points at a
  span, and the other clause offers a same-kind decoy)
- criterion 2: 70 %
- criterion 3: 80 %

Data note (08:17): the Ryzen went offline during the copy; built on the Mac from step-joined worlds (sizes checked: train 227,111,466, val 33,380,431 bytes) with `--evaluate` joined-label's rebuilt examples (non-trap lines identical to step-joined's, checked 2026-12-13; read_data leaves traps out), dev 8cc8332 (same train code as 3ff88bc).

## Exploratory loop on test (09:34), not part of the reading

Agreed with Franck while seeds 2-5 train: the whole loop on step-joined
test (1,923 worlds, all questions), Ryzen, dev 3ff88bc (core code identical
to 8cc8332), joined-pairs s1-3 epoch 8 with `--confront read`, Read
read-full sK against read-joined s1 (the only seed trained). Six runs. It
decides nothing: it shows how much of Read's joined-sentence gain reaches
the loop's answers, for the reading's discussion only. ood untouched.

Exploratory result (10:29, core_read; core_bridge still running, not needed),
medians over pairs s1-3, read-full sK -> read-joined s1: accuracy 63.8 ->
75.0; justified 59.7 -> 74.5; chain 51.1 -> 67.6; compare 62.6 -> 73.8;
retrieve 75.6 -> 84.4; wrong abstentions 20.1 -> 16.0; traps right on
decidable 72.7 -> 76.3, fooled 13.8 -> 14.1. One Read seed: decides nothing.

## Seed spread, hypothesis written before measuring (10:56)

Joined-sentence errors per family: s1 26-57 %, s2 0-18 %, s3 9-36 %
(single sentences 0-1.4 % on all three). Franck: the spread says the main
problem is not fixed. Errors by the fact the copied value belongs to: weak
seeds (s1, s3) copy another subject's fact or a non-value name (61 / 55 %
of errors), the good seed (s2) mostly the asked subject's other fact
(63 %). So weak seeds do not bind the value to the asked subject.
Hypothesis P: they read by clause position, not by subject: on s1 and s3
the joined error rate is at least twice as high for one clause (first or
second, the asked fact's) as for the other; on s2 the two are within 2x.
Diagnostic only, on read_errors' set; it decides nothing by itself.

P measured (10:57, read_clause.py, 1-hop retrieve whose asked fact sits in a
joined clause): first clause -> second clause error rate s1 38.9 -> 38.0,
s2 6.8 -> 12.5, s3 23.4 -> 20.6 (read-full s1 55.4 -> 53.3); no joiner
stands out (s1 32-43 % for all four). **P refuted**: weak seeds fail on
both clauses alike, not by position.

## Hypothesis Q, written before measuring it (10:57)

Samples of s1 errors (founded, city): a founding question answered with a
height (190) or a population (233432) from the sentence that names the
subject; a home question answered with the other clause's name. Single
sentences hold one value, so "the value in the sentence naming the
subject" is always right there (0-1.4 % errors); a joined sentence holds
two. Q: weak seeds read the subject, not the asked predicate. Measured on
joined-sentence errors: on s1 and s3, at least 70 % of wrong answers are a
value of another predicate than the asked one (or no fact's value), and at
least half come from the sentence holding the right answer; on s2 the
first share is lower by at least 20 points.

Q measured (10:58, read_pred.py, 948 examples whose asked fact sits in a
joined clause). Wrong answers that are another predicate's value or no
fact's value: s1 87.1 %, s2 93.6 %, s3 87.5 % (read-full s1 87.8 %); from
the right answer's sentence: s1 95.9, s2 93.5, s3 90.9 (read-full 55.0).
Errors 364 / 93 / 208 (read-full 515). **First half held, second half
refuted**: every seed fails the same way, the other clause of the right
sentence; seeds differ in how often, not in how. read-joined learnt to
find the subject's sentence (55 -> 91-96 % of errors stay in it), not to
pick the clause by what is asked.

Hypothesis R, before measuring (10:59): the subject is what read-joined uses to
pick a clause. Where the other clause is about another subject, the subject
tells the clauses apart; where it is about the same subject, only the
predicate can. R: joined errors at least twice as high when the clause mate
has the same subject, on every seed.

R measured (11:00): joined error rate, clause mate about the same subject
(215 examples) / another subject (733): s1 33.0 / 40.0, s2 29.8 / 4.0,
s3 24.7 / 21.1 (read-full s1 35.8 / 59.8). **R held on s2 only, refuted on
s1 and s3.** Reading: two skills. Telling the clauses apart by subject is
learnt by s2 alone (4 % errors), not by s1 or s3. Telling them apart by
predicate is learnt by no seed (25-33 %, read-full 36 %). The joined data
raised the odds of the first; nothing in it forces either.

Read's training data, counted (11:45, read_data_joins.py on read-step-joined
train): 125,915 answer examples, 28,420 (22.6 %) with the answer only in a
joined clause; clause mate about the same subject 6,434, another subject
21,986. Those examples point into 13,663 joined sentences, of which 1,031
(7.5 %) have both clauses asked. A sentence almost never teaches its two
clauses against each other: nothing in the data makes the asked subject or
predicate the only way to pick the clause.

## Reading (12:20)

Seeds 1-5 done 12:18; best val exactness 74.4 / 80.3 / 83.6 / 80.0 / 78.4.
read_errors.py on the seen-joined set, medians over s1-5, error rate in a
sentence of its own -> in a joined sentence: birth 0.8 -> 21.2, city 0.0 ->
25.7, elevation 0.9 -> 11.6, founded 0.0 -> 35.9, guild 0.0 -> 24.2, height
0.5 -> 11.5, members 0.0 -> 16.7, population 0.0 -> 24.3, seat 1.4 -> 35.0
(read-full: 31.2-73.3 joined). Seeds on joined sentences spread widely
(guild 2.3 to 47.7, s2 best on every family).

1. **Not held**: 0 families of 9 within 2x (single sentences fell to about
   0, so the rule asked for about 0 on joined ones).
2. **Held**: single-sentence median 0.0 against read-full's 6.2.
3. **Held**: lowest val 74.4.

Odds: criterion 1 (75 %) wrong; 2 (70 %) right; 3 (80 %) right.
Not the loop's Read. Cause diagnosed (P refuted, Q, R above: no seed picks
the clause by predicate, one in five by subject; s5 same 25.6 / other 34.1);
the fix is experiments/read-twins, launched 12:19.
