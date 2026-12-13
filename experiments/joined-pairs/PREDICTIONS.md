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
