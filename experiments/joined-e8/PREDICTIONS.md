# joined-e8: vocabulary step 4, joined sentences at 0.25 (2026-12-11)

Decided with Franck 2026-12-11 (docs/design-joined-sentences.md, #160 JSONL v4, #161
generator). Written before launch.

Only change against the step 3 reference: the training data, regenerated with
`--joined-weight 0.25` (dev after #161, 1ec0e14's tree) on top of step 3's settings: seed 42,
20,000 worlds, split 0.7/0.1/0.1/0.1, frames 0.25, mentions 0, common forms 0.25, openers
0.25, hedges 0.25. Built on the Ryzen (~/step-joined), copied to the Mac with SHA256SUMS
checked; loaded into docta_joined. Val and ood must be step-hedges' byte for byte once
relabelled v3 and the null `joined` fields removed (joins are seen wording only).

Reference: hedges-e8 if step 3 passes its 5-seed confronting check (17:15 today), else
openers-e8, with step-openers data in place of step-hedges below. Recipe as hedges-e8 (`fit
--epochs 8 --overlap --keep-epochs --clip 1.0 --decay --name-runs --dropout 0.2
--weight-decay 0.1`, warmup 4000, seeds 1-3, `--device mps --threads 2`, widths rounded).

## Criteria, fixed before launch, each seed, kept epoch (AUC)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read
5. **Binding (new, test):** balanced accuracy on examples whose required fact is stated in a
   joined sentence about two entities, within 3 points of examples of the same families
   whose required facts are all stated alone (per family, weighted; families with fewer than
   100 joined examples pooled).
Three-seed rule, no waiver; the last epoch beside the kept one.

## Confronting check, as hedges-e8

step-joined test, trap questions only, whole loop, Read core fixed (read-full sK in both
arms), joined-e8 sK against the reference sK, K = 1-3, core_read. Degrades if the median
fooled share rises by more than 3 points or the median right share on decidable traps falls
by more than 3. If it sits within 1 point of a limit, seeds 4-5 for both arms before any
verdict (as step 3).

## Also measured (not a pass line)

- val and ood balanced accuracy against the reference (val and ood hold no join).
- The reference on step-joined test: what joins cost a core that never saw them.
- Coverage on the corpora measure half (the legal corpus's even articles, the probe), never ranked on.
- Share of Evaluate inputs over max_len (joined sentences are no longer, but check).

## Predictions (mine)

- Criteria 1-4 hold on all seeds: 3 in 5.
- Binding criterion holds on all seeds: 2 in 5 (the local heads see both subjects in one
  window; the overlap flag and name ranks may carry it).
- Reference loses at least 3 points on joined two-entity examples: 3 in 5.
- Median val within 2 points of the reference: 3 in 5.
- Confronting does not degrade: 3 in 5.

## Data check (2026-12-11, 14:40, before launch)

Built on the Ryzen from 1ec0e14 (#161, merged; its tree is dev's), copied to the Mac
(session scratchpad step-joined), all 8 SHA256SUMS verified. Loaded into docta_joined on the
Ryzen (20,000 worlds; the confronting check runs there).
- val and ood: byte for byte step-hedges' once "v4" is relabelled "v3" and the null
  `joined` fields removed; their Evaluate examples identical to step-hedges'.
- train and test differ (the joins). Worlds, questions and traps unchanged (test 1,923
  worlds, 17,307 questions, 909 traps).
- Evaluate examples: train 199,563 against 197,808, test 27,408 against 27,151. The extra
  examples are dug ones: with two entities in a joined sentence, `dug_name` brings in another
  name more often, and a dug example is kept when it adds an excerpt (as the design note says).
  Labels are ground truth, unchanged in kind.
- Joined sentences: about 5,500 about two entities in test (counted on 2,000 worlds: 552).
