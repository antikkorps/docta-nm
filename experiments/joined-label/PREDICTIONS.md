# joined-label: Evaluate's trap label A, on joined-cf (2026-12-13, 08:46, written before the run)

## Why

experiments/confront-core: with Confront in the core loop, what is left
between arms on traps is Evaluate stopping conflicts before Confront (wrong
abstentions). Its training label asks it to arbitrate blind: undecidable
traps "not enough", contradiction traps "enough" when the true source was
read, "not enough" when only a false one was. Franck chose option A this
morning: on a trap question, "enough" once any value for the asked fact was
read, true or false; Confront weighs, Plan searches.

## What changes

Branch confront-in-core-loop, ce93719: `trap_claims` gives each trap
question the sources stating its fact (origin, copies, true source; for an
undecidable trap, the contested fact about the subject it names), and
`enough()` labels a trap by them. Non-trap labels unchanged. On step-joined
train, 6,623 of 6,625 trap questions get their sources (2 undecidable ones
stay as before: their subject has two contested facts).
Data: step-joined worlds and databases as they are (Ryzen); Evaluate
examples rebuilt at ce93719 for train, val, test and seen-joined; then
counterfactual pairs as joined-cf (share 0.5, seed 0). Checked before
training: non-trap examples identical to step-joined's, only trap labels
moved. Arm **joined-label**: joined-cf's recipe, seeds 1-3; epoch kept by
the val-seen rule on the rebuilt seen set.

## Reading rule, fixed before

Reference: joined-cf s1-3 at kept epochs. Traps: step-joined test traps,
whole loop with `--confront` (e24fb48's change, here at ce93719 since
step-joined is v4), Read read-full sK.
1. Wrong abstentions on traps: median at least 5 points under joined-cf's.
2. Right on decidable traps: median at least 3 points above joined-cf's;
   fooled median no more than 3 points above.
3. Binding kept: swap probe and elimination check within joined-cf's
   limits (median 20 and 30, no seed above 30 and 40), on the rebuilt seen
   set; seen floor 85 held on every 1-hop and compare family.
val accuracy is not compared (its trap labels changed); reported only.

## Predictions (odds)

- criterion 1: 80 %
- criterion 2: 65 % (a core that says "enough" on any claim also lets
  lone false claims through: fooled may rise where search missed the truth)
- criterion 3: 80 %

## Added prediction (09:07, before the data is built and before training)

Franck: Confront fails at this first training, i.e. the trap criteria (1
and 2 above) are not both met by joined-label as trained here.
Recorded as his; the reading reports it beside the odds above. With the
rule (templates) and read (cores) Confront both measured, as in
confront-core step 2.

## Launch note (10:04)

Data rebuilt at ce93719 on the Ryzen (10:00). Checked against step-joined's
examples line by line: every field identical except the label, and only
trap labels moved, all "not enough" -> "enough" (train 4,091: undecidable
2,882, false consensus 1,121, contradiction 88; val 508; test 582; seen
377). Pairs: 26,155 copies, identical to joined-cf's. Balanced train
175,906 (joined-cf 184,088: balancing follows the moved labels). Training
started at 10:04, seeds 1-3 one at a time (run-joined-label.sh).
Meanwhile, on the Ryzen: joined-cf's trap reference (rule and read Confront).
