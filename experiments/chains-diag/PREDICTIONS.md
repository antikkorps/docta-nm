# chains-diag: where the loop of record breaks on chains

Written 2026-12-15 07:18, before any run. Franck set chains as the next chantier on
2026-12-14. On `ood` the loop answers 9–13 % of chains, and the small LLMs
answer 10–28 %. This run is a diagnosis: it changes nothing and trains
nothing. It tells which step a fix must target.

## What runs

- The loop of record runs on `val` only, so `ood` stays sealed. It is
  restricted to its 2-hop questions (6,290, answerable and not), on the
  Ryzen at commit 3ff88bc:
  - Evaluate is joined-pairs sK at epoch 8;
  - Read is read-twins sK;
  - Confront is `--confront read`.
- It runs on 5 seeds (K = 1–5), one thread pool each.
- The traces are read afterwards. Ground truth (`required_sources` in
  order, `answer`) only labels the outcome. It is never a model input.

## Classes, for each answerable chain

- **A, right**: the answer is right.
- **B, abstained**:
  - **B1**: the hop-2 source was never retrieved;
  - **B2**: both sources were retrieved and the loop still abstained.
- **C, wrong answer**:
  - **C1**: the hop-2 source was never retrieved (a false "enough");
  - **C2**: both were retrieved, and the answer comes from a source outside
    `required_sources` (it read another entity's value);
  - **C3**: both were retrieved, and the answer is otherwise wrong.

Also reported:
- the number of Plan rounds per chain;
- whether the bridge name appears in any later query;
- on unanswerable chains, the share answered anyway.

Each figure is the median and range over the 5 seeds.

## Predictions (odds)

1. Among answerable chains, wrong answers (C) outnumber abstentions (B).
   75 %
2. Within C, C1 (the hop-2 source never retrieved) is the largest class.
   50 %
3. Plan issues a second round on fewer than 20 % of answerable chains.
   60 %
4. Each class share stays within ±5 points across seeds: the failure is
   structural, not noise. 65 %

No pass/fail rule. The largest class picks the first fix, which is
discussed with Franck before any change.
