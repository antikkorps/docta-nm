# Confront in the core loop (2026-12-13, 07:41, written before it runs)

## Why

experiments/counterfactual-pairs, follow-ups: step 3's confronting check
fails on hedges-cf (right on decidable traps -6.5 against openers-e8)
because Evaluate is asked to arbitrate conflicts it cannot see (undecidable
traps labelled "not enough"), and core_read's Confront is keyword's, which
never exits. The hand-written challenge rule, on the same round-1 excerpts,
would get contradiction traps right 96.8 %, exit undecidable ones 91.2 %.
Franck (07:40): put a real Confront in the core loop, first the challenge
rule as is, then Read reading the claims instead of templates, then the
undecidable label.

## What changes (step 1 of 3)

Branch confront-in-core-loop: `run_core --confront` runs core_read and
core_bridge with `confront_core.Confronted`: when the excerpts state more
than one value for the asked fact (`claims`, seen templates), code weighs
the sources (`weigh`: copies join their origin, reliability, too close
within 0.05) and Conclude answers the settled value, or Confront exits
`unresolved_contradiction`. Agreeing excerpts leave the Read core's answer
as before. Evaluate cores unchanged (no retraining). The challenge rule's
"copies alone are hearsay" doubt is not carried over (Evaluate's job).

## Measure

Same traps as the confronting check (scratchpad confront-hedges/traps.jsonl,
step-hedges test), same database and Read cores (read-full sK), loop at this
branch. With --confront: hedges-cf sK at kept epochs (7, 8, 8, 6, 8) and
openers-e8 sK at val-seen epochs (s1 e7, s3 e7, others model.pt), K = 1-5.
Without --confront: the runs already made (counterfactual-pairs).
ood is not read here (read once; this is step 1 of 3, and the template
reading is known not to carry to ood wordings).
Also: on test's non-trap questions, how many have disagreeing claims in
their excerpts (no model; should be near 0, else Confront touches them).

## Reading rule, fixed before

1. Step 3's rule, both arms confronted: hedges-cf against openers-e8,
   fooled median may not rise more than 3 points, right on decidable traps
   median may not fall more than 3 points. Held: step 3 passes with Confront
   in the loop (the label change of step 3/3 is still to come).
2. Confront acts: undecidable traps exiting `unresolved_contradiction`,
   median over hedges-cf seeds, above 25 % (0 today). Evaluate still stops
   many conflicts before Confront on s1, s3, s5, so not near the rule's 91 %.

## Predictions (odds)

- right on decidable traps rises in every seed of both arms: 85 %
- criterion 1 holds: 60 % (Confront lifts the arm that lets more conflicts
  through, openers-e8 and hedges-cf s2/s4, so the gap may stay)
- criterion 2 holds: 70 %
- non-trap questions with disagreeing claims under 1 %: 85 %

Note before launch (07:45): the loop worktree used so far is at f01e94b;
this branch (38f9a0a) is dev plus Confront. To isolate Confront, both arms
run again without --confront at 38f9a0a too; the comparison is with and
without the flag at the same commit (yesterday's runs are kept as context).
Correction before any result (07:50): dev's reader refuses the v3 traps
(step-hedges is v3); every run stopped at load, nothing was measured. The
same commit is applied on the loop commit instead: e24fb48 = f01e94b +
Confront (cherry-pick of 38f9a0a, tests green there). Plain and confronted
runs both at e24fb48, so plain should reproduce yesterday's numbers.
Correction of times (07:44): the two notes above say 07:45 and
07:50; both were pushed at 07:42 (commit times), and "Franck (07:40)" in
Why means this morning's message, time not read. Order unchanged: protocol
07:41, both notes 07:42, runs relaunched 07:43, before any result.

## Reading (2026-12-13, 07:58)

Runs 07:42-07:58 at e24fb48 (session confront-core.sh, outputs scratchpad
confront-core/). Plain runs reproduce the confronting check's numbers
(hedges-cf identical seed by seed). Medians over 5 seeds:

| | right on decidable | fooled | undecidable exits | wrong abstentions |
| --- | --- | --- | --- | --- |
| hedges-cf, plain | 24.0 | 49.6 | 0.0 | 33.1 |
| hedges-cf, confront | 48.7 | 18.5 | 47.6 | 33.7 |
| openers-e8, plain | 29.6 | 60.7 | 0.0 | 19.7 |
| openers-e8, confront | 59.3 | 23.2 | 66.4 | 20.3 |

Per seed, hedges-cf confronted, right: 42.6, 63.3, 35.5, 59.6, 48.7 (s2,
s4 at openers-e8's level; s1, s3, s5 below). Non-trap test questions with
disagreeing claims: 0 of 25,600, so Confront changes nothing outside traps.

1. Step 3's rule, both confronted: fooled -4.7 (held); right on decidable
   -10.6 (limit -3): **not held**.
2. Undecidable exits 47.6 (above 25): **held**.
Predictions: right rises in every seed of both arms (85 %) right (doubles);
criterion 1 (60 %) wrong; criterion 2 (70 %) right; non-trap under 1 %
(85 %) right.
Reading: Confront doubles the right share and cuts fooled by about two
thirds in both arms. What is left between the arms is the wrong
abstentions, unchanged by Confront (33.7 against 20.3): Evaluate stopping
conflicts before Confront on s1, s3, s5, the label of step 3/3.

## Step 2 of 3: Confront read by the cores (08:48, written before it runs)

Branch confront-in-core-loop 590e55b (on the loop commit: 01d061a):
`--confront read` reads who says what without templates. For each excerpt
alone, the Evaluate core judges whether it states the asked fact, and the
Read core reads its value there; a copy is joined to the title it credits
(found by shape, "According to <Title>, ..."). Weighing unchanged (`weigh`).
Retrieve questions only, as the rule.

Measure: same traps, hedges-cf and openers-e8, K = 1-5, same epochs, with
`--confront read`; against `--confront` (rule) above. Cost outside traps:
the first 400 test worlds of step-hedges, non-trap questions only, plain
against `--confront read`, for hedges-cf s2 and openers-e8 s1 (the rule
touched none; the cores may see a dispute where there is none).

Rule, fixed before:
1. Right on decidable traps, median per arm, within 5 points of the rule's
   (48.7, 59.3); undecidable exits median at least 25 in both arms.
2. Non-trap accuracy (core_read) with read confront at most 1 point under
   plain, both models.
Predictions: 1 holds 55 % (the Read core may misread single sources it
never saw alone); 2 holds 75 %.

### Step 2 reading (09:05)

Runs 08:49-09:04 at 01d061a (session confront-core-read.sh, outputs
scratchpad confront-core-read/). Medians over 5 seeds, `--confront read`
(rule in brackets):

| | right on decidable | fooled | undecidable exits | wrong abstentions |
| --- | --- | --- | --- | --- |
| hedges-cf | 45.8 (48.7) | 18.7 (18.5) | 50.8 (47.6) | 33.1 (33.7) |
| openers-e8 | 53.3 (59.3) | 23.7 (23.2) | 55.6 (66.4) | 24.6 (20.3) |

Non-trap sample (3,411 questions), core_read accuracy plain -> read:
hedges-cf s2 71.2 -> 70.9 (8 answers changed, 4 Confront exits);
openers-e8 s1 72.8 -> 70.8 (48 answers changed, 22 exits).

1. hedges-cf -2.9 (held), openers-e8 -6.0 (**not held**); undecidable exits
   above 25 in both (held).
2. hedges-cf -0.3 (held); openers-e8 -2.0 (**not held**).
Predictions: 1 holds (55 %) wrong; 2 holds (75 %) wrong.
Seen, not yet tested: read confront costs where the Evaluate core binds
badly. It judges each source alone, and openers-e8 (no pairs, the
counting shortcut) takes sources about someone else for claims on the
asked fact: disputes where there are none (22 exits outside traps against
4). hedges-cf, which binds (swap probe 1-2 %), loses 0.3 outside traps and
2.9 on traps against the template rule, with no template.

## Note after the code review (10:52)

Fixed on the branch after these runs (no rerun): when two sources are too
close to call, `answer` fell back to the Read core's pick; if that pick was
empty or not a stated value, Evaluate exited `not_found` before Confront
could exit `unresolved_contradiction`. It now returns one of the claims, so
Confront is reached. The numbers above (and joined-label's trap check, run
at 590e55b with its joined-cf reference) predate this fix; they may count a
few undecidable traps as wrong abstentions that would now exit correctly.
Open, for Franck: `--confront read` skips chains with `split_chain`, which
knows only seen link wordings, so on ood a chain may be confronted (rule
mode is not: `needs()` refuses held-out wordings). Not met in any run so
far (test traps are one-hop; the non-trap sample has seen wordings only).
Decision (11:15): Franck accepts the ood chain limit of `--confront
read`; documented in the code (ReadConfronted), to be measured on ood
before it is relied on.
