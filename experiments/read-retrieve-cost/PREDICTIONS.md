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
