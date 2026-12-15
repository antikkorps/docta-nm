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

## Reading 2026-12-15 08:03

The run went from 07:18 to 08:03, with 4,165 answerable chains per seed.
Shares are % of answerable chains: median (lowest–highest) over 5 seeds.

| class | share |
|---|---|
| A right | 19.6 (14.7–20.3) |
| B1 abstained, hop-2 source never retrieved | 23.7 (22.7–28.7) |
| B2 abstained, both sources retrieved | 15.9 (10.0–22.0) |
| C1 wrong, hop-2 source never retrieved | 16.8 (12.1–18.1) |
| C2 wrong, value read from a source outside the chain | 18.7 (18.6–24.9) |
| C3 wrong, other | 4.1 (3.1–6.4) |
| Plan rounds ≥ 2 | 0.0 on every seed |
| bridge name in a later query | 0.0 on every seed |
| unanswerable chains answered anyway | 25.0 (18.8–27.6) |

1. **Held narrowly.** C at 40.3 is above B at 39.6 on the median, but only
   on 3 seeds of 5.
2. **Failed.** C2 (18.7) is the largest wrong class, not C1 (16.8).
3. **Held.** Plan never issues a second round, on any seed.
4. **Failed.** B2 (10.0–22.0) and C2 (18.6–24.9) move more than ±5 points
   across seeds.

Disclosure: before this reading, the reading script was tested on the
older read-full s1 `val` traces, a different Read. Those numbers were
seen: A 10.3, B1 23.5, B2 15.4, C1 17.4, C2 22.2, C3 11.2, and 0 second
rounds. The classes and predictions above were pushed before that test.

What it says:
- **The loop never searches the bridge.** In 40.5 % of chains (B1 + C1)
  the hop-2 source never comes back, and no step can fetch it.
- **In the other chains, reading binds the wrong entity.** In 18.7 % the
  answer is another entity's value. In 15.9 % the loop has both sources
  and abstains.
- Decomposing the chain in the loop targets both:
  1. Read extracts the bridge from hop 1;
  2. Plan searches it;
  3. each hop is read as a 1-hop question, where the loop scores 82–90 %
     on `ood`.

  This is to discuss with Franck before any change.
