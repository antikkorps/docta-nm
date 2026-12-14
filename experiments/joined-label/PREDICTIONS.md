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

## Reference measured (10:11): joined-cf on step-joined test traps

897 trap worlds; Ryzen, 590e55b, Read read-full sK, joined-cf at kept
epochs (8, 7, 7). Per seed s1/s2/s3, then median:

| Confront | right on decidable | fooled | undecidable exits | wrong abstentions |
| --- | --- | --- | --- | --- |
| rule | 47.2 / 46.0 / 59.8 -> 47.2 | 19.0 / 18.3 / 20.6 -> 19.0 | 42.0 / 42.0 / 65.6 -> 42.0 | 34.1 / 34.4 / 20.3 -> 34.1 |
| read | 41.7 / 43.7 / 50.5 -> 43.7 | 18.7 / 14.3 / 23.1 -> 18.7 | 48.8 / 51.2 / 65.2 -> 51.2 | 33.5 / 33.8 / 20.2 -> 33.5 |

joined-label's criteria 1-2 are read against these medians, per Confront.

## Note (2026-12-13, 15:02): reading scripts, s1

The swap probe and truncation cue stopped on s1: under label A, undecidable
traps are "enough" examples with no required fact, and both scripts took
the first required fact of every "enough" example. They now skip those
examples (271 in the swap probe), which is the population joined-cf was
read on, and were rerun on s1; s2 and s3 use them as fixed. The elimination
check reads "not enough" examples only and was not affected; its population
shrinks with the moved labels (e.g. 1hop:birth n=270, joined-cf 291).

s1 (epoch 8, val 86.3, seen 88.7, floor held): swap probe 16.0 / 11.2 /
13.2, inside criterion 3 (median 20) but above joined-cf's three seeds on
city, guild and seat. Follow-up in experiments/joined-pairs, with the rule
deciding on s2 before it is read.

## Reading (2026-12-13, 19:35)

Kept epochs 8, 7, 8 (val 86.3 / 85.9 / 85.1, reported only). Trap check on
the Ryzen at 590e55b, 18:19-18:23, Read read-full sK, step-joined test traps
(897 worlds), as the joined-cf reference. Per seed s1/s2/s3 -> median, with
joined-cf's median beside:

| Confront | measure | joined-label | median | joined-cf |
| --- | --- | --- | --- | --- |
| rule | wrong abstentions | 2.1 / 2.4 / 2.1 | 2.1 | 34.1 |
| rule | right on decidable | 68.6 / 67.8 / 68.6 | 68.6 | 47.2 |
| rule | fooled | 27.6 / 26.8 / 27.8 | 27.6 | 19.0 |
| rule | undecidable exits | 72.4 / 72.4 / 72.4 | 72.4 | 42.0 |
| read | wrong abstentions | 2.9 / 3.3 / 3.0 | 3.0 | 33.5 |
| read | right on decidable | 72.5 / 70.9 / 73.1 | 72.5 | 43.7 |
| read | fooled | 14.3 / 14.6 / 13.6 | 14.3 | 18.7 |
| read | undecidable exits | 87.6 / 86.0 / 87.6 | 87.6 | 51.2 |

1. Wrong abstentions: -32.0 (rule), -30.5 (read). **Held** with both.
2. Right on decidable +21.4 (rule), +28.8 (read); fooled +8.6 (rule),
   -4.4 (read). **Held with read Confront, not with rule** (fooled limit +3).
3. Swap probe city/guild/seat 16.0 / 12.0 / 13.2 (seeds 11.2-16.7, none
   above 30); elimination 7.8 / 3.1 / 6.2 (none above 40); seen floor held
   on every seed (lowest 93.5, s2 compare:founded). **Held**, within its
   limits, but swap is above joined-cf's three seeds on every family
   (follow-up: experiments/joined-pairs). Numeric binding, reported beside:
   14.3 (median of per-seed medians), joined-cf 10.3.

Odds: criterion 1 (80 %) right; criterion 2 (65 %) right with read, wrong
with rule, and for the reason given: with rule Confront, fooled rose (a core
saying "enough" on any claim lets lone false claims through, which the
template reader does not dispute as often as the cores do); criterion 3
(80 %) right on its limits.

Franck's prediction (Confront fails at this first training: criteria 1 and
2 not both met): right with rule Confront, wrong with read Confront.

What it says: label A removes the wrong abstentions on traps (34 -> 2-3):
Evaluate no longer stops conflicts before Confront. With read Confront the
loop is right on 72.5 % of decidable traps (joined-cf 43.7) and fooled less
(14.3); with rule Confront, more fooled. The price is binding: swap and
numeric binding drift up, which joined-pairs tests.
