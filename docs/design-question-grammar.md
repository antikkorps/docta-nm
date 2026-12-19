# Design: a grammar for questions

Draft for Franck's review. Nothing here is built. The decision to make
this the core's next piece of work is his (2026-12-19); the choices marked
"proposal" below are mine and are his to change.

## Why (measured 2026-12-18 and 2026-12-19, `experiments/` on the `protocols` branch)

A source sentence is written by a grammar: each predicate's clauses in
every frame and aside, 1 228 to 4 930 seen forms per predicate. A question
is written from a short list: three seen wordings per predicate, one for
val, one for ood.

| | seen forms per predicate |
|---|---|
| sentences | 1 228 to 4 930 |
| questions | 3 (6 or 7 with the added wordings) |
| comparisons | 3 (6 with the added wordings) |

What that costs, on Read:

- val asks each predicate in one sentence train never shows. Its score on
  that sentence moves by tens of points from one epoch to the next and from
  one seed to the next (population 83 to 100, guild 9 to 100, comparisons
  23 to 100).
- Three more train wordings per predicate (`question-wordings`), then per
  comparison (`comparison-wordings`), lift the questions they are written
  for and do not make val's sentence hold: the swing moves to a wording the
  arm did not touch.
- The reading is there. val's comparisons asked again in a seen wording,
  with the same excerpts, are read at 98 % or more by cores that are at 49
  or 71 % on val's wording (`reworded.py`).

This is what the sentence grammar was built for, on the other side:
"four or five hand-written phrasings per predicate let a core recognise
strings instead of reading" (`worldgen/src/grammar.rs`).

It is also a matter of measure. One held sentence per predicate is a coin:
a core passes it or not. A set of held structures gives a rate.

## The rule

A question is a **clause** (what is asked of whom) in a **form** (what is
said around it).

- A clause is today's wording, bare: "How many inhabitants does {s} have?",
  "{s} or {o}: which lies higher?". Each predicate keeps several seen
  clauses, one of val's and one of ood's: the wordings that exist now
  become the clauses, so earlier scores stay readable on the bare form.
- A form wraps a clause without touching its words: a lead ("Tell me: ",
  "One question: ", "I wonder: "), a close (", I wonder?", ", do you
  know?"), or both. Proposal: about ten leads and six closes, so a clause
  has about 75 forms; with six seen clauses a predicate has some 450 seen
  questions where it has 6.
- A chain's link still fills `{s}`, and a comparison still names its two
  options around "or", which is how the rules know one.

Every clause and every form is seen in train; not all their pairings are.

## What a form may not do (each learnt on an arm, each to be a test)

- **Write a word the sources write.** The search reads the question's own
  words and weighs the rare ones most. "Now, is it {s} or {o} that lies
  higher, would you say?" gave Read its two examples for 37 % of its
  comparisons where a bare wording gives 84 %. A form's words are absent
  from every source template, so a form changes what is read, never what
  is found.
- **Fit another question's template**, or the rules read part of it as a
  name ("My question concerns Varnelle").
- **Use a hedge, an opener or a month** of the sources.
- **Part the two options** of a comparison.
- **Change the words of the clause** ("lie" for "lies").
- **Lower a first word that is no common word**: a name, or "I".
- **Echo its clause** ("I wonder: I wonder whether ...").

## Sealed sets

As for sentences (`grammar.rs`):

- ood: its own clause in every form.
- val: its own clause in every form.
- One lead and one close are also kept from train for val, and one of each
  for ood, so each judges a form never read beside a clause never read.
  They are made of the seen forms' words in an order of their own
  ("Please, my question: ", ", I am curious?"): a core learns its words
  from train only, and a word train never says would test vocabulary, not
  the form.
- No (clause, form) pairing of a seen clause is held for ood: ood asks only
  its own clauses, so every pairing it says is already unseen, and asking
  a seen clause there would break its seal.

val's score on a predicate is then a rate over some 75 questions of
different structures, and its swing can be read structure by structure.

## What changes around worldgen

- **Rules** (`models/templates.py`, `rule_evaluate.needs`, `keyword`): they
  read a seen question as a seen form around a seen clause. The export
  gains the leads and closes; the rules strip a seen form, then match the
  clause as today. val's and ood's held forms are not exported: a rule must
  not pass ood for free.
- **Real-text and delexicalised question builders**: they keep drawing the
  bare seen clause, so the questions they froze do not move.
- **Read's input**: the option a comparison asks about is named after the
  question mark; a close ends on the question mark, so that stays true.
- **Determinism**: the forms have their own stream and a weight
  (`--question-form-weight`); 0 writes today's questions, byte for byte.
- **Read's twins** (`read_twins.py`): they draw uniformly over the
  templates train says, so with forms nearly every twin would be formed
  where half the questions are. They draw the clause, then a form at the
  questions' rate; settled before the first arm.
- **Schema**: `template` already carries the wording that wrote a question.
  No new field; v3 stays.

## Measures, written as predictions before each run

- Per predicate, val's rate over its structures, and its lowest structure,
  at each epoch, on five seeds.
- The swing: the largest move of a predicate's val rate between two
  epochs of one seed. Today it reaches 90 points on one sentence.
- `reach.py`: every form reaches Read as often as the bare clause.
- ood once, at the end, beside test.

## Steps (one pull request each)

1. This note, reviewed.
2. Leads and closes, the composition, its stream and weight; the guards
   above as tests; weight 0 moves no byte.
3. The sealed sets and their tests (`worldgen/tests/ood.rs`, `val_held.rs`).
4. Export and rules; every seen question read back by the rules.
5. A short arm on Read, two seeds, predictions written first.
6. The option in the loop of record and the full tour: every core, five
   seeds, the loop.

## Decided (Franck, 2026-12-19)

1. More forms than the first ten leads and six closes. The lists grow under
   the same guards; the first arm runs on ten and six.
2. val and ood each hold a lead and a close of their own.
3. Today's val and ood wordings stay as their clauses, so earlier scores
   stay readable.
4. A polite or wordy question finds its sources less well, by the search
   alone. Treated after the grammar, or beside it provided the measures tell
   which of the two failed: `reach.py` reads the search (does the question
   reach Read's examples), `by_form.py` reads Read (is a question that got
   its excerpts answered).
