# joined-pairs: counterfactual pairs kept whole and made on traps (2026-12-13, 15:02, written before s2 is read and before any data is built)

## Why

joined-label s1 (kept epoch 8): swap probe 16.0 / 11.2 / 13.2 on city /
guild / seat, against joined-cf's seeds 7.4-8.7 / 3.5-5.2 / 4.9-8.8. Inside
joined-label's criterion 3 limits (median 20), but out of joined-cf's seed
range on all three families: the core says "enough" more often when the
subject is swapped. Elimination check went the other way (8.2 / 2.4 / 6.8,
joined-cf s1 19.0 / 15.3 / ...; populations differ, trap "not enough"
examples left it). Franck: if s2 confirms, we correct.

Diagnosis so far (scratchpad diagnostics, ground truth only selects):
- ruled out: trap sentences that state a value without naming the subject.
  On step-joined train, 1-hop "enough" examples, a stating sentence names the
  subject in 99.8 % of undecidable traps, 99.8 % of contradictions, 90.2 %
  of false consensus, 94.7 % of plain questions.
- measured: balancing per shape drops originals of kept copies. Of 23,604
  kept copies (seed 1), 4,187 lose their original in joined-cf, 5,643 in
  joined-label: the 4,091 trap labels moved to "enough" in shapes where
  "enough" was already the majority, so plain "enough" examples were sampled
  down further.
- not measured: under label A, trap "enough" examples (4,091 more) have no
  copy, so nothing contrasts them with the same text minus the claim.

## Confirmation rule (for joined-label s2, fixed now)

The regression is confirmed if joined-label s2's swap probe is above
joined-cf's highest seed (8.7 / 5.2 / 8.8) on at least two of city, guild,
seat. If not, joined-pairs is not launched and this file says so.

## What changes

Branch pairs-kept-whole, 68d7320 (from dev fcd598a; see the 15:07 note):
- `balance()` keeps the original of each kept copy; the "not enough" draw is
  unchanged, the "enough" draw takes those originals then fills at random;
  groups without copies draw as before.
- `counterfactuals()` copies trap examples too: the copy loses every value
  of the asked fact, true or false (trap_claims.asked_fact), and says "not
  enough". Plain examples keep the same draws.

Data: joined-label's Evaluate examples as rebuilt at ce93719 (Ryzen), then
counterfactual pairs at 68d7320 (share 0.5, seed 0). Checked before
training: the plain copies identical to joined-label's 26,155; trap copies
counted; after balance (seeds 1-3) no kept copy without its original.
Arm **joined-pairs**: joined-cf's recipe at 68d7320, seeds 1-3; epoch kept
by the val-seen rule on the rebuilt seen set. Both changes go in together:
the arm says whether the pair fixes bring binding back, not which one does.

## Reading rule, fixed before

Reference: joined-label s1-3 and joined-cf s1-3, at kept epochs.
1. Binding back: swap probe median at or below joined-cf's highest seed
   (8.7 / 5.2 / 8.8) on at least two of city, guild, seat.
2. Traps kept: with rule and read Confront, wrong abstentions and right on
   decidable within 3 points of joined-label's medians; fooled no more than
   3 points above.
3. Nothing else lost: elimination check medians no more than 3 points above
   joined-label's; seen floor 85 held on every 1-hop and compare family;
   truncation cue ruled out as before.

## Predictions (odds)

- criterion 1: 55 % (the measured cause is small: 7.5 % fewer whole pairs;
  the unmeasured one, traps without twins, may weigh more or not at all)
- criterion 2: 75 % (trap copies teach "not enough" only when no value was
  read, which label A already says)
- criterion 3: 80 %

## Note (2026-12-13, 15:07): code review, and what the trap pairs can reach

The review of the diff found two defects, both fixed in TDD (68d7320):
- worldgen writes a liar's copies with no phrasings (7,682 of 7,682 on
  step-joined train), so a trap copy could cut the true source and keep a
  copy's false value while saying "not enough". A trap example reading a
  source that states the fact with no place now gets no copy.
- balance drew "not enough" first in every group, so groups without copies
  no longer drew as before; they now do, and only groups with copies change.

Data built at 68d7320 on the Ryzen (~/joined-pairs): 26,358 copies, of which
the 26,155 plain ones are byte-identical to joined-label's and 203 are trap
copies (false consensus 89, contradiction 65, undecidable 49). Few, because
a liar's origin is a single sentence (6,625 of 6,625) that cutting would
empty, and its copies cannot be placed: clause cutting cannot contrast most
trap examples. So this arm tests the whole pairs (balance) with a token of
trap pairs; the cause "traps without twins" is not tested by it.

## Confirmation (2026-12-13, 15:58): regression confirmed, launch prepared

joined-label s2 (kept epoch 7, val 85.9, seen 88.5, floor held, lowest
compare:founded 93.5): swap probe 14.5 / 12.0 / 13.2, above joined-cf's
highest seed (8.7 / 5.2 / 8.8) on all three families. The rule above
launches joined-pairs. Elimination 5.6 / 3.1 / 6.2; truncation cue ruled
out.

Before training: PR #171 merged (dev 3ff88bc, same tree as 68d7320).
Train data (md5 12489a91...) copied to the Mac; val is joined-label's (no
pairs, md5 identical). After balance, every kept copy keeps its original:
seed 1 23,865 of 23,865, seed 2 23,754 of 23,754, seed 3 23,782 of 23,782.
Training starts once the Mac is free (Franck needs it after joined-label s3);
read with night-joined-pairs.sh as joined-label was.

## Launch note (2026-12-13, 19:23)

Training started at 19:23 on the Mac (run-joined-pairs.sh, 68d7320, seeds
1-3 one at a time); reading chain night-joined-pairs.sh. Balanced train
176,312 (joined-label 175,906: the trap copies and the kept originals).

## Diagnostic plan (2026-12-13, 23:05, before s2/s3 are read and before any measure)

If criterion 1 fails, before any new arm: where do the extra swap failures of
label A come from? On the swap probe's examples (1-hop city/guild/seat, seen
set rebuilt), per example, with joined-cf s1-3 against joined-label s1-3 and
joined-pairs s1-3 at kept epochs. Ground truth only selects the groups.
- H1, the predicate stated elsewhere: group the examples by whether, besides
  the swapped carrier, another excerpt states the same predicate (any entity),
  as trap examples always do. Prediction: label A's excess "still enough"
  (label A minus joined-cf, median over seeds) is at least twice as large in
  the "stated elsewhere" group as in the other.
- H2, the credited shape: group by whether an excerpt has the shape of a
  liar's copy ("According to <Title>, ..."), which only trap worlds hold and
  label A now calls enough. Prediction: excess at least twice as large where
  that shape is present.
Neither holds -> no new arm from this; more diagnosis first. H1 holds ->
trap-swap protocol (draft, replace each stating excerpt by a same-subject
source that does not state the fact) to settle with Franck.

Time correction (23:21): the diagnostic plan above was written at 23:20 by the clock, not 23:05.

## Reading (2026-12-14, 07:10)

Kept epochs 8, 8, 8 (val 85.8 / 86.6 / 85.8, reported only). Trap check on
the Ryzen at 590e55b, 04:23-04:27, as joined-label's.

1. Swap probe city/guild/seat, s1/s2/s3: 14.4/15.0/13.3, 12.0/12.7/11.6,
   11.3/10.9/11.6 -> medians 14.4 / 12.0 / 11.3, none at or below joined-cf's
   highest seed. **Not held.**
2. Traps, median (joined-label beside): rule wrong abstentions 2.3 (2.1),
   right on decidable 68.4 (68.6), fooled 27.5 (27.6); read wrong
   abstentions 3.2 (3.0), right 72.7 (72.5), fooled 13.8 (14.3). **Held.**
3. Elimination 5.2 / 3.1 / 5.5 (joined-label 7.8 / 3.1 / 6.2); seen floor
   held on every seed (lowest 93.3, s1 1hop:seat); truncation cue ruled
   out. **Held.** Numeric binding, as written: 14.6 (joined-label 14.3).

Odds: criterion 1 (55 %) wrong; 2 (75 %) right; 3 (80 %) right.

## Diagnostic (2026-12-14, 07:10), as planned at 23:20

Swap probe per example, 1-hop city/guild/seat (1,496 examples), nine
checkpoints (joined-cf, joined-label, joined-pairs s1-3 at kept epochs);
scratchpad swap_groups.py. Excess = label A arm minus joined-cf, medians.
- H1 (another excerpt states the asked predicate): excess 4.8 where it does
  (1,178 examples), 16.0 where it does not (318). Predicted the reverse.
  **H1 refuted.**
- H2 (an excerpt has a liar copy's credited shape, by `credited`'s rule; the
  first grouping used `CREDIT` alone, which matches any comma, and put every
  example in one group: discarded): excess 71.0 where present (159
  examples: joined-cf 3.8, joined-label 74.8, joined-pairs 74.8), -0.1 where
  absent (1,337). **H2 held.**

Why: 116 of the 159 are false-consensus trap questions where, after the
swap, a liar's copy still states the asked fact for the asked subject. The
probe swaps the name only in sentences with phrasings, and worldgen writes
copies without phrasings. Under label A "enough" is then the right label (a
value was read); under joined-cf's label it was not. The regression is the
probe's, not the core's binding.

Swap probe on non-trap questions only (city 509, guild 443, seat 257),
medians: joined-cf 9.2 / 4.1 / 6.6; joined-label 8.4 / 4.3 / 8.2;
joined-pairs 6.9 / 4.1 / 6.2. Numeric 1-hop families, non-trap, median of
per-seed medians: joined-cf 9.05, joined-label 7.65, joined-pairs 8.2.
Label A costs no binding. joined-cf's numeric 10.3 (its criterion 3) was
inflated the same way; that decision stands as taken, recorded here only.

Consequences: the trap-swap draft is not needed and is dropped. From now
on the swap probe is reported on non-trap questions (trap questions apart).

Time correction (06:41): the reading and diagnostic above were written at 06:41 by the clock, not 07:10.

## Seeds 4 and 5 (2026-12-14, 21:19)

Franck's rule from today: every core of the loop on 5 seeds, so noise can be told
from trends. joined-pairs had s1–3. s4 and s5 are trained now with the same
recipe, commit (68d7320) and data: evaluate/train.jsonl sha256 fef40f8f,
val 885f1d83, both untouched since 15:58 on 12-13, before s1. On the Mac GPU,
one seed after the other, the kept epoch chosen as for s1–3. They complete
the loop's Evaluate for the 5-seed real-text and `ood` readings to come.
No new rule: this arm's reading stands on s1–3.

Seeds 4 and 5 done (2026-12-15 07:28). Val accuracy by epoch:
- s4: 67.9, 68.9, 75.2, 82.7, 79.8, 83.1, 84.6, 84.1
- s5: 68.8, 73.4, 83.3, 84.8, 85.9, 85.4, 85.9, 85.6

Both took off as s1–3 did. At epoch 8 they end a little below s1–3
(84.1 and 85.6, against 85.8–86.6). Their best epochs are 84.6 and 85.9. Epoch 8 is kept for every seed (agreed with Franck
for real-first: no epoch picked per seed).
