# real-search: how many questions the search can serve on real text

Written 2026-12-16 10:12, before any count. Agreed with Franck the same
morning ("Bien sûr vas-y"), after real-diag: search loses 46 % of the
answerable retrieve questions on cities and 60 % on languages before any
core reads.

## What is measured

No core runs: the search alone, on the frozen corpora (cities, languages)
loaded with `realtext.load` into a database of their own. For each
answerable retrieve question, whether a **supporting passage** (real-diag's
definition: a passage of the subject's article holding an accepted value as
a number of its own) is among the first k results, for k = 5, 10, 20.
Labels score the search; they are never part of a query.

Query forms, all built from the question's text alone:

- **Q0, whole question**: what the loop sends today (`search()` as it is).
- **Q1, names**: the question's capitalised words after its first word.
- **Q2, names required**: passages must hold every name word (in title or
  body); they are ranked by the whole question as in Q0.
- **Q3, names in the title**: passages whose title holds every name word,
  ranked by the whole question.

Also the ceiling: the share of questions for which any passage of the
corpus supports the answer.

## Predictions (odds)

1. Q0 at k = 5 gives real-diag's figures again: 54.2 % on cities and
   40.4 % on languages, within 1 point (same search, one round). 85 %
2. The ceiling is at least 95 % on both domains. 70 %
3. Q2 at k = 5 reaches at least 75 % on both domains. 60 %
4. Q0 at k = 20 reaches at least 70 % on cities. 50 %
5. Q3 at k = 5 is above Q2 at k = 5 on both domains. 55 %

## What it decides

If a query form built from the question alone clears 75 % at k = 5, it is
proposed as the loop's query on real text (a change to Plan, deterministic,
its own PR with tests), and real-first is run again with it. If none does,
the number of excerpts and the unit consulted come next.
