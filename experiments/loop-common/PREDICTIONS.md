# loop-common: the whole loop with vocabulary step 1 cores (2026-12-10)

Agreed with Franck 2026-12-10 (~07:30): five clean core pairs, no Evaluate
seed used twice. Pairs 1-3 now on the CPU; pairs 4-5 once Evaluate s4 and s5
are trained (GPU, after openers-e8). Written before any run.

What runs: on step-common's data loaded in Postgres (database docta_vocab,
test 17,307 and ood 17,946 questions; val and ood byte for byte step 4's),
the rule models (`docta_orchestrator.baseline`) and the cores (`run_core`)
for pairs K = 1-5: Evaluate common-e8-w64 sK (model.pt, kept epoch) with
Read read-common10 sK (model.pt). Code: dev f01e94b, in a worktree of its
own. 4 chunks by world side by side, as loop-e4; scored by `docta_eval`.

Reference: loop-e4 (step 4 cores frames-e8-gpu + read-full, 3 pairs, step
4 data). Not one change: cores and test wording both move (test now has
common forms); ood is the same text in both, so ood is the comparison.

Reported: per model, median over the pairs (range in brackets): accuracy,
citation precision, abstention F1, share of answerable questions abstained
on (wrong abstentions); core_read by primitive.

## Predictions (mine)

- core_read's ood accuracy above loop-e4's 56.4: 3 in 5 (Read gained 4.7
  on val, Evaluate holds; ood wording is unseen in both).
- core_read's wrong abstentions on ood under loop-e4's 19.5: 2 in 5 (the
  common forms are seen wording, not ood's; Evaluate decides abstention).
- core_read's ood chains still under 20%: 4 in 5 (#144, not a vocabulary
  matter).
- Pair-to-pair range of core_read's ood accuracy over 5 pairs above 5
  points: 3 in 5.

## Note 2026-12-10, before pairs 4-5 started

Pairs 4-5 run on the Ryzen (x86, WSL2) to offload the Mac: same commit f01e94b, same test and ood
files (md5 checked), same four world chunks, test and ood worlds only in docta_vocab (search is per
world, ties broken by source_id, so the other splits never change a result), torch on 2 threads per
process. Hardware can move float rounding only; the rules and predictions above are unchanged.

Correction (2026-12-10, 20:05): the Ryzen dropped off the network at 12:09 (WSL stopped), so pairs
4-5 ran on the Mac after all (fallback, 16:44), as pairs 1-3: same machine for all five pairs.

## Reading (2026-12-10, 20:05; ood read once)

core_read, median over pairs 1-5 [range], against loop-e4 (3 pairs):

| | loop-e4 | loop-common |
| --- | --- | --- |
| ood accuracy | 56.4 [49.9-57.3] | 61.2 [57.4-61.5] |
| ood citation precision | 76.8 [75.3-81.1] | 78.3 [74.8-82.8] |
| ood abstention F1 | 72.0 [70.6-75.9] | 74.1 [72.9-76.2] |
| ood wrong abstentions | 19.5 [16.1-26.3] | 18.4 [14.0-23.0] |
| ood chains | 10.1 [5.0-13.7] | 18.1 [14.6-20.1] |
| ood retrieve | 79.8 [69.5-80.2] | 81.7 [76.1-83.5] |
| ood compare | 75.8 [75.4-81.7] | 80.9 [78.9-83.2] |
| test accuracy (wording moved) | 72.4 [68.6-74.6] | 80.1 [69.0-82.0] |

Every loop-common pair sits above loop-e4's median on ood accuracy (lowest 57.4).

Predictions: ood accuracy above 56.4 (3 in 5) right; wrong abstentions under 19.5 (2 in 5) right,
by 1.1 points, inside the pair spread; chains under 20% (4 in 5) right (18.1, #144 still open);
range above 5 points (3 in 5) wrong: 4.1 points (57.4-61.5), tighter than loop-e4's 7.4 over 3.
