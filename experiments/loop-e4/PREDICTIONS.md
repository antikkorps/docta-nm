# loop-e4: the whole loop, cores against rules, test and ood (2026-12-08)

Plan approved by Franck 2026-12-08 (~11:20, again ~13:30: "on enchaine").
Written before any run on these splits. ood read once.

What runs: on the step-4 data loaded in Postgres (scratchpad step4-frames,
17,307 test and 17,946 ood questions), the seven rule models
(`docta_orchestrator.baseline`: random, always_abstain, keyword,
rule_evaluate, dig, majority, challenge) and the cores (`run_core`:
core_evaluate, core_read, core_bridge, core_chain) for three pairs fixed
now: Evaluate frames-e8-gpu sK (kept epoch, model.pt) with Read read-full sK
(model.pt), K = 1, 2, 3. Code: dev d300858. Scored by `docta_eval` on the
whole split. Runs split by world into 4 chunks side by side (the loop waits
on Postgres, not on the CPU); predictions concatenated before scoring.

Reported: accuracy on answerable questions, abstention precision / recall /
F1, citation precision / recall, per model, median over the three pairs.

## Predictions (mine)

- core_read's accuracy on answerable questions above keyword's on test: 3
  in 5; on ood: 2 in 5 (unseen wordings, where Evaluate abstains wrongly).
- core_read's abstention F1 above keyword's on test and on ood: 3 in 5.
- The best core within 5 points of keyword's accuracy on ood: 4 in 5.

## Reading (2026-12-08, 19:45; ood read once)

Ran 13:44-19:37, every chunk complete (17,307 test and 17,946 ood
predictions per model and pair, no failure). Median over the three pairs
(core_read accuracy per pair: test 74.6, 68.6, 72.4; ood 49.9, 57.3, 56.4):

| Model | test acc | test cite P | test abst F1 | test wrong abst | ood acc | ood cite P | ood abst F1 | ood wrong abst |
|---|---|---|---|---|---|---|---|---|
| keyword | 45.5 | 41.1 | 17.9 | 8.3 | 47.0 | 43.8 | 18.3 | 8.2 |
| dig | 62.4 | 50.1 | 20.6 | 7.3 | 47.0 | 43.8 | 18.3 | 8.2 |
| challenge | 52.2 | 78.2 | 78.0 | 27.8 | 47.0 | 43.8 | 18.3 | 8.2 |
| core_evaluate | 43.3 | 61.2 | 73.6 | 22.2 | 44.3 | 62.5 | 70.0 | 23.5 |
| core_read | 72.4 | 92.1 | 78.2 | 22.2 | 56.4 | 76.8 | 72.0 | 19.5 |
| core_bridge | 67.4 | 90.2 | 75.7 | 26.0 | 57.4 | 82.4 | 71.8 | 24.9 |

core_read by primitive (accuracy): test retrieve 80.3, compare 75.4,
chain 58.3; ood retrieve 79.8, compare 75.8, chain 10.1 (keyword: test
69.9 / 65.4 / 0.1; ood 71.7 / 68.0 / 1.2).

On ood every rule model scores as keyword (their rules read seen wordings
only); core_chain scores as core_evaluate on ood. Checked 19:55: on ood
the four rule models' predictions are byte-identical to keyword's, and
core_chain's to core_evaluate's (on test they differ). By design: the
rules read the seen templates and fall back to keyword where none fits;
core_chain's decomposition is cued by the seen chain wording, which ood
never uses (dig.py, decompose.py, rule_evaluate.py docstrings). So on ood
only keyword and the cores are distinct models.

Predictions: core_read accuracy above keyword on test (3 in 5): right
(72.4 against 45.5); on ood (2 in 5): right (56.4 against 47.0). Abstention
F1 above keyword on both (3 in 5): right (78.2 / 72.0 against 17.9 / 18.3).
Best core within 5 points of keyword on ood (4 in 5): exceeded, 10.4
points above (core_bridge). Limits: the cores abstain wrongly on about a
fifth of answerable questions (keyword 8%); chains on ood stay at 10%.
