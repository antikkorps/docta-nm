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

## Reading 2026-12-16 09:59

Counted right after the protocol was pushed (09:59, same minute). Script: `real_diag.py`
(session scratchpad). Share of the answerable retrieve questions, median
and range over the 5 seeds.

| class | cities (n=380) | languages (n=156) |
|---|---|---|
| a supporting paragraph was consulted | 54.2 (same for every seed) | 40.4 (same) |
| right | 3.9 (2.9–6.1) | 1.9 (0.6–5.8) |
| S, no supporting paragraph: abstained | 35.8 (25.5–41.1) | 26.9 (16.7–56.4) |
| S, no supporting paragraph: answered | 10.0 (4.7–20.3) | 32.7 (3.2–42.3) |
| C, left by a contradiction | 18.9 (0.3–35.0) | 12.8 (0.0–32.7) |
| J, left by not found | 13.4 (6.1–46.1) | 14.1 (0.6–35.3) |
| W, wrong, value from a supporting paragraph | 5.5 (1.3–11.3) | 3.2 (1.9–7.7) |
| W, wrong, value from elsewhere | 5.8 (3.2–7.6) | 1.3 (0.6–3.8) |

Evaluate says enough at round 1 for 72.5 % (14.9–83.3) of the answerable
questions and 64.6 % (5.8–79.4) of the unanswerable ones on cities; 74.1 %
(7.4–99.6) and 62.8 % (1.7–100.0) on languages.

Excerpts consulted hold 86 words (median; 90th percentile 112) on cities and
50 on languages, against 23 (90th percentile 40) for a training source; 52 %
of the cities excerpts hold two years or more.

Among supported questions, right answers by half of known words in the
supporting paragraph: cities 7.8 % and 7.8 % (cut at 74.8 % known);
languages 6.5 % in the less-known half, 3.1 % in the more-known one.

1. **Failed.** Search finds a supporting paragraph for 54.2 % of the
   questions on cities (above half) and 40.4 % on languages.
2. **Failed.** C is the largest class among supported questions on cities,
   but about a third of them (18.9 of 54.2), not more than half; on
   languages J is larger (14.1 against 12.8). No single exit dominates.
3. **Failed.** Enough at round 1 is 72.5 % and 64.6 % on cities: under
   80 %, and 8 points apart (11 on languages). A weak signal, not none.
4. **Held on cities** (0 point apart), **failed narrowly on languages**
   (3.4 points, the less-known half ahead). With about 15 right answers per
   seed and domain, this only says: nothing shows known words helping.

What the reading names:

- **Search loses about half before any core reads** (46 % on cities, 60 %
  on languages). It is deterministic code: the query is the whole question
  and five paragraphs come back.
- **With a supporting paragraph in hand, about 7 % are answered right.**
  The rest spreads over the three exits. The seeds disagree wildly (C from
  0.3 to 35.0 %): out of what they were trained on, each core behaves its
  own way.
- **Real paragraphs are four times longer than a training source** and half
  of them hold several years. Known words do not separate right from wrong.

So the step that follows is not chosen by word frequency. Two cheap,
deterministic probes come first, without training: the search query (recall
by query form and by number of excerpts), and the unit consulted (sentences
or short windows instead of whole paragraphs, closer to what the cores were
trained on).
