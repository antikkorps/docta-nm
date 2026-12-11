# Read's retrieve cost on ood: diagnosis (2026-12-11, written before the run)

## What we saw

The cross grid (experiments/loop-openers) puts step 2's retrieve loss on
ood on the Read core: Evaluate 1 with Read 2 (read-openers10) scores 77.6
on retrieve against 83.0 with Read 1 (read-common10), same Evaluate.

## What runs

No new run: the traces and predictions of the grids already on the Mac.
On ood retrieve questions that have an answer, per question, the share of
cells answering right with Read 1 (main grid, common-e8-w64 cells) against
Read 2 (cross grid arm A, common-e8-w64 cells): same Evaluate seeds, only
Read differs. Grouped by:
1. the template of the sentence carrying the asked fact (ood holds its own);
2. that sentence plain or decorated (an opener or anything around the
   template);
3. where the answer sits in the sentence (first, middle, last third);
4. how Read 2 fails where Read 1 is right: wrong value or abstention.

Ground truth only selects and labels groups.

## Reading rule, fixed before

A group **concentrates** the loss when its Read 1 - Read 2 gap is at least
twice the overall gap on n >= 50 questions. Several groups may.

## Predictions (odds)

- Decorated sentences concentrate the loss: 40 % (read-openers10 learnt
  openers at the start of a sentence; ood's held openers differ).
- One or two held sentence templates concentrate it: 30 %.
- Answer position concentrates it: 15 %.
- Nothing concentrates it (spread): 15 %.
- Read 2's failures are mostly wrong values rather than abstentions: 60 %.

## Reading (2026-12-11, 20:20)

Script `scratchpad/diag_read_retrieve.py`, output
`scratchpad/read-retrieve-cost.out`. 4,028 answerable ood retrieve
questions, 27 cells (Evaluate s1-3 x Read s1-10 present in both grids),
right share averaged over cells. Overall: Read 1 80.5, Read 2 77.5, gap 3.0.

The sentence templates could not be grouped as planned: ood holds 6,673
distinct sentence templates (openers, hedges and tags are part of the
template), none with 15 questions. Grouped instead by the template's parts:
opener before the subject, clause inserted after it, tag after the value,
order, answer position. Largest gaps: tag after the value 3.7, answer in
the middle 3.7, inserted clause 3.2, against 3.0 overall.

**Verdict by the rule: nothing concentrates the loss** (no group at twice
the overall gap). Predictions: decorated 40 %, templates 30 % (not
measurable as planned), position 15 %: wrong; spread 15 %: came out.
Failures mostly wrong values (60 %): right, 5.5 points of wrong values
against 0.1 of abstentions.

Exploratory, beyond the rule (3 cells, 746 questions Read 1 got right and
Read 2 answered wrong): where Read 2's wrong value sits in the excerpts.
- 76 % (565): a value of the same kind from **another source** (another
  entity's population, guild).
- 10 % (76): a value of another kind from another source (a name answered
  to a height question).
- 14 %: elsewhere in the carrying source; under 1 % in the carrying
  sentence itself.

So Read 2 does not misread the sentence; it binds the answer to the wrong
excerpt: it finds a value of the asked relation but not the one of the
asked subject. A subject-binding fault, not a wording one. Next: test it
directly (Read's choice of excerpt when several state the same relation
for different subjects), then a fix as its own arm.
