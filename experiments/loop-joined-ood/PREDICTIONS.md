# loop-joined-ood: the whole loop on ood with joined-pairs and Confront (2026-12-14, written before any ood run; to be agreed with Franck)

## Why

On test traps, joined-pairs with read Confront is right on 72.7 % of
decidable traps (joined-cf without trap label 43.7), fooled 13.8, wrong
abstentions 3.2 (experiments/joined-label, joined-pairs). Test shares the
seen wordings; only ood shows generalisation, and read Confront has a known
ood limit (chains told apart by seen link wordings only, accepted by Franck
2026-12-13). Before joined-pairs + read Confront becomes the loop, ood is
read once, here.

## What runs

step-joined ood (1,994 worlds, 17,946 questions: 937 traps, 5,959 two-hop),
database docta_joined, on the Ryzen, code dev 3ff88bc (Confront rule/read,
the too-close fix, pairs kept whole). Read core read-full sK. Pairs K = 1-3
at kept epochs. Four arms, 12 runs, `run_core` then `docta_eval` with traces:
- A: joined-cf (8, 7, 7), no Confront: the base before label A;
- B: joined-pairs (8, 8, 8), no Confront;
- C: joined-pairs, `--confront rule`;
- D: joined-pairs, `--confront read`.
Measured on core_read (core_bridge beside): overall accuracy, wrong
abstentions, per primitive; on traps: right on decidable, fooled,
undecidable exits; on non-trap questions: share exiting
`unresolved_contradiction` (Confront firing where sources agree).

## Rules, fixed before

1. Read Confront carries to ood on traps: D's right on decidable at least 10
   points above B's (median), fooled no more than 3 points above B's.
2. Read Confront costs nothing elsewhere: D's non-trap accuracy and non-trap
   chain accuracy each within 2 points of B's (median); D's non-trap
   contradiction exits at most 1 %.
3. Label A and pairs cost nothing on ood: B's non-trap accuracy within 2
   points of A's, B's wrong abstentions no more than 2 points above A's.
All three held -> joined-pairs + read Confront is the loop. Otherwise
Franck gets the differences per primitive and per trap kind.

## Predictions (odds)

- criterion 1: 70 % (claims are read by the cores, not templates; ood
  sentence wordings may still make the Evaluate core miss single sources)
- criterion 2: 55 % (the accepted limit: an ood chain confronted as one fact
  may exit or answer the bridge; chains are a third of ood)
- criterion 3: 75 %

Agreed by Franck (07:26), as written.

## Launch note (07:27)

Started 07:26 on the Ryzen (ood-joined-ryzen.sh, worktree ~/projects/docta-nm-ood at 3ff88bc, 12 runs in parallel, 1 torch thread each). ood.jsonl md5 fe1dcceb63ef...

## Reading (09:21)

All 12 runs done at 09:18 (the Ryzen lost the network, not the runs).
core_read, medians over s1-3 (per seed in brackets).

1. **Held.** Right on decidable traps: D 74.6 (74.0 / 76.2 / 74.6),
   B 34.2 (35.5 / 29.7 / 34.2): +40.4. Fooled: D 16.4 (16.4 / 16.4 /
   17.9), B 71.5 (68.4 / 75.9 / 71.5): 55 points lower. Undecidable traps
   exit 93.0 / 93.0 / 88.8 % in D, never in B (fooled 99 %). On test D
   was right on 72.7 %: read Confront carries to ood.
2. **Held.** Non-trap accuracy D 57.5, B 57.8 (-0.3); non-trap chain
   accuracy D 12.2, B 12.6 (-0.4); non-trap contradiction exits 0.21 /
   0.18 / 0.95 % (s3 close to the 1 % limit).
3. **Held.** Non-trap accuracy B 57.8, A 57.4 (+0.4). Wrong abstentions
   (core_read row) B 15.1, A 16.6 (-1.5). Said plainly: on non-trap
   questions alone B's wrong abstentions are 16.0 against A's 14.0
   (+2.0; per seed +2.0 / +0.9 / -1.2), at the limit had the rule been
   written on non-trap questions; it was not.

C equals B to the digit on every seed: rule Confront never fires on ood,
as expected (it spots claims by seen wordings, which ood seals). Chains
stay the weak spot on ood whatever the arm (non-trap chain 9-13 %).

Verdict: all three held. joined-pairs + read Confront is the loop. ood
read once, here.
