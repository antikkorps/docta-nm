# Counterfactual pairs: closing the elimination shortcut (2026-12-12, written before the run)

## Why

experiments/subject-binding (follow-up) found the cause of the entity-family
seed faults: every entity has exactly one fact no source states, so on a
1-hop question the excerpts show all of the subject's other facts exactly
when the asked one is missing. Most cores use that count instead of reading
the asked sentence: deleting ONE unrelated fact of the subject from a
natural "not enough" example flips it to "enough" (hedges-e8 s5: city 18 ->
96, guild 16 -> 83, seat 22 -> 89), in every arm (openers-e8, joined-e8);
only seed 1 resists. Changing which facts are withheld cannot close it: the
subject's total visible facts equal its other facts plus the label, so
silencing one count makes the other speak (agreed with Franck, 11:00).

## What changes

Only Evaluate's training examples. A new module writes, for a share of the
"enough" examples of train, a copy without the clause stating one of the
question's required facts (picked by a seeded draw), labelled "not enough".
Everything else in the pair is identical: the subject's other facts, titles,
mentions, excerpt count. No count can tell the pair apart; only reading
whether the asked fact is stated can.

- Clause, not sentence: in a joined sentence (step 4) only the asked
  clause goes, the other is written back as a sentence of its own.
- A copy that would leave a pronoun without its antecedent is not made (a
  dangling "She ..." would be a cue of its own).
- Trap questions are left out (Confront's step).
- Each copy keeps its source example's round (first search or after a dig):
  balance groups by round, and a round-2 copy counted as round 1 would tie
  excerpt count to the label. Question id `<id>#cf<round>`.
- val, test, ood and the seen sets are untouched.
- Share 0.5 of "enough" examples: in 1-hop groups, where "enough" is the
  majority (2 to 1), this about evens the labels, so balancing drops little.

Arm **hedges-cf**: step-hedges data (experiments/val-seen) plus the pairs,
recipe of hedges-e8 otherwise (same flags, 8 epochs), seeds 1-5; epoch kept
by the val-seen rule (mean of val and seen accuracy).

## Reading rule, fixed before

Reference: hedges-e8 s1-5 at their val-seen epochs.

1. **Shortcut closed**: elimination check (elimination_causal.py, natural
   "not enough" with one other fact of the subject removed), share judged
   "enough": median over seeds 30 or less on each of city, guild, seat, and
   no seed above 40.
2. **Binding**: swap probe (subject_swap.py), still-"enough" share on city,
   guild, seat: median 20 or less, no seed above 30.
3. **No cost**: val accuracy median at kept epochs no more than 1 point under
   hedges-e8's; numeric 1-hop families still bind (swap probe 10 or less,
   median); no seed under the seen floor (85) on any 1-hop or compare family.

All three: hedges-cf's data becomes the base of the next steps (the pairs
go into the data recipe). 1 and 2 without 3: Franck gets the cost. 1 fails:
back to diagnosis.

## Predictions (odds)

- Criterion 1 holds: 70 %. The pairs give the count zero value on a third
  of negatives; a core may still lean on it for the natural ones.
- Criterion 2 holds: 55 %. Closing the count does not by itself teach the
  core whose sentence it reads; seed 1 suggests it does once nothing else pays.
- Criterion 3 holds: 60 %. More negatives of one kind could tip the core
  toward "not enough" on val.
- Seed spread on entity families (seen accuracy, max minus min) at most half
  of hedges-e8's: 50 %.

## Launch note (2026-12-12, 11:50)

Code: counterfactual-pairs 434562f (module + rounds() reading `#cfN`;
training code otherwise as 1e19584, only type annotations differ), worktree
docta-nm-cf. step-hedges is schema v3, which the current reader refuses:
the copies were built by passing its records as plain JSON to
`counterfactuals()` (scratchpad build_cf_v3.py), which reads only fields v3
has. val copied, checked byte-identical.

Deviation from the text above, found when building, before training: the
share 0.5 is the draw; copies that would empty an excerpt, leave a title
about no one left in its source, or orphan a pronoun are not made (each is
a shape no natural source has, so it would tell the label). Made: 26,263
copies of 110,020 "enough" train examples (24 %), not about 50 %. Balanced
train: 182,802 examples (hedges-e8: 141,102). Two seeds at a time on mps
(hedges-e8 ran one at a time): lanes s1, s3, s5 and s2, s4.

## Correction (2026-12-12, 12:35), before any reading

A code review (diff and this protocol only) found that a copy could open on
another subject than its title's: removing a source's first fact left its
title naming that subject while the text opened on someone else, which no
natural source does (worldgen titles a source after its first fact's
subject and opens on it). The first launch (434562f, 20 minutes in) was
stopped and its output deleted. Fixed in 9566afc (test first), checked on
the rebuilt data: 100 % of changed excerpts open on their title's subject,
as 100 % of natural ones. Rebuilt: 25,973 copies (24 %); balanced train
182,334; 23,427 copies kept by balancing, 93 % with their source question
also kept. read_data now skips copies. Relaunched on 9566afc, same lanes.
Noted for the reading: a copy keeps an excerpt where search found it,
though the clause that matched the query may be gone (a mild ranking cue).

## Correction of times (2026-12-12, 08:30)

The clock times in the notes above (and in experiments/subject-binding's
reading and follow-up) were estimated, not read from the clock, and are
wrong; the order of events is right. From file times: subject-binding
reading pushed about 07:00, follow-up about 07:45, this protocol about
07:55, first launch about 08:00, its stop and the relaunch on 9566afc
08:14. Every step still came before the run it governs.
Exact, from the protocols branch's commit times: subject-binding reading
07:35, follow-up 07:53, this protocol 08:04, launch note 08:10 (first
launch just before it), correction and relaunch 08:15.

## Schedule note (2026-12-12, 09:15)

Two seeds at a time on mps ran at 53.5 minutes an epoch, slower than one
after the other (hedges-e8: 15 minutes for 141,102 examples). Stopped at
09:13 once s1 and s2 had saved epoch 1, restarted one seed at a time
(s1 to s5), each resuming from its last epoch (fit --resume), as hedges-e8's
script did after an interruption. Nothing else changed.

## Added check before reading: truncation cue (2026-12-12, written before it runs)

Seen so far (exploratory, s1-s3 only, not the reading): criteria 1 and 2
look met. A copy differs from a natural example in one more way: an
excerpt is one sentence or clause short of the source search returned.
A core could learn "a source looks cut, so not enough" instead of binding
the subject, which the swap probe (nothing cut) would not catch.

Check: on seen "enough" 1-hop examples (compare excluded), delete one
sentence that does not carry the asked fact, never a source's first
sentence (copies never do it either), never a sentence that also carries a
required fact. The right answer stays "enough". Two variants: (a) a
sentence stating another fact of the asked subject; (b) a sentence about
another entity. Measured: "enough" share as written -> after, per family,
at each seed's kept epoch, hedges-e8 at its kept epochs as reference
(it never saw a copy, so its drop is the cue-free baseline).
Ground truth only picks the sentence; the model reads text as usual.

Rule: the cue is ruled out if, for hedges-cf, the median drop over
families is at most 5 points above hedges-e8's in both variants, and no
family of any seed loses more than 15 points.
Prediction: ruled out, 70 %.
Script: scratchpad truncation_cue.py (session folder), output in
subject-binding/truncation-cue-*.out.

## Next if all three criteria hold: confronting check (2026-12-12, written before it runs)

Step 3 (hedges) is on hold for the entity-value spread (val-seen reading).
If hedges-cf passes, the same confronting check as hedges-e8's is run on it:
step-hedges test, trap questions only (scratchpad confront-hedges/traps.jsonl,
unchanged), whole loop (`run_core`, loop worktree f01e94b, database
docta_hedges; the core code is identical between f01e94b and 9566afc), Read
core read-full sK, hedges-cf sK at its kept epoch, K = 1-5, scored by
`docta_eval` on core_read. References already measured: openers-e8 and
hedges-e8 at their val-seen epochs (fooled 60.7 and 58.6, right on decidable
traps 30.5 and 26.7, medians).
Rule (step 3's): against openers-e8, the median fooled share may not rise by
more than 3 points, the median right share on decidable traps may not fall
by more than 3 points. Held: step 3 passes with hedges-cf's data and comes
off hold. Not held: Franck gets the numbers.
Predictions: fooled within limit 70 %; right on decidable traps within
limit 55 % (hedges-e8 was at the edge, -2.9; binding should help chains of
claims a little, not the hedges themselves).
Runs on the Mac CPU, two at a time, beside joined-cf on mps; not started
unless the reading below says all three criteria hold.

## Reading (2026-12-12, 23:07)

Kept epochs (val-seen rule, seen scored on the Ryzen): s1 7, s2 8, s3 8,
s4 6, s5 8. Scripts: elimination_causal.py, subject_swap.py,
truncation_cue.py, score_seen.py + reselect.py (session scratchpad);
outputs subject-binding/*-cf-* and *-hedges-cf-s5*, val-seen-cf/.

1. **Elimination check** ("enough" share after one other fact of the
   subject is removed, natural "not enough"), s1-s5:

| | s1 | s2 | s3 | s4 | s5 | median | hedges-e8 median |
| --- | --- | --- | --- | --- | --- | --- | --- |
| city | 8.3 | 11.9 | 9.9 | 12.8 | 11.9 | 11.9 | 74 |
| guild | 12.7 | 16.4 | 10.4 | 16.1 | 16.7 | 16.1 | 91 |
| seat | 4.8 | 8.5 | 9.1 | 9.7 | 9.1 | 9.1 | 38 |

   Limit median 30, no seed above 40: **held** (max 16.7).
2. **Swap probe** (still "enough"):

| | s1 | s2 | s3 | s4 | s5 | median | hedges-e8 median |
| --- | --- | --- | --- | --- | --- | --- | --- |
| city | 1.6 | 1.4 | 1.4 | 1.3 | 1.0 | 1.4 | 47.4 |
| guild | 2.4 | 1.5 | 2.0 | 1.5 | 2.4 | 2.0 | 62.4 |
| seat | 1.3 | 1.3 | 1.6 | 1.9 | 0.6 | 1.3 | 19.6 |

   Limit median 20, no seed above 30: **held**. "Enough" on the written
   examples stays 89-100 %: the core did not just say "not enough" more.
3. **No cost**: val at kept epochs 82.6, 84.3, 87.1, 84.9, 84.5 (median
   84.5; hedges-e8 81.4, +3.1). Numeric 1-hop families on the swap probe at
   most 6.1 (limit median 10). Seen floor 85 held on every 1-hop and
   compare family of every seed (lowest 90.0; hedges-e8: s2, s4, s5
   flagged). **Held.**

Truncation cue: largest drop of any family, any seed, 1.7 points (limit
15); median drop within 0.5 of hedges-e8's in both variants. **Ruled out.**

Predictions: criterion 1 (70 %) right; criterion 2 (55 %) right;
criterion 3 (60 %) right; truncation cue ruled out (70 %) right. Seed
spread halved (50 %): right on the entity families (swap city 1.0-1.6
against 10.6-96.9), not on val (82.6-87.1 against 80.9-82.6).

**All three hold.** hedges-cf's data becomes the base of the next steps;
the pairs go into the data recipe. The confronting check (section above)
starts now.

## Confronting check, reading (2026-12-12, 23:19)

Run 23:07-23:18 (confront-cf.sh, outputs scratchpad confront-hedges/hedges-cf-sK-eE).

| | s1 | s2 | s3 | s4 | s5 | median | openers-e8 | hedges-e8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fooled | 38.9 | 64.9 | 34.1 | 60.9 | 49.6 | 49.6 | 60.7 | 58.6 |
| right on decidable traps | 22.5 | 29.1 | 15.6 | 28.4 | 24.0 | 24.0 | 30.5 | 26.7 |
| wrong abstentions | 39.9 | 12.6 | 48.9 | 20.2 | 33.1 | 33.1 | 19.7 | 24.9 |

Fooled -11.1 against openers-e8 (limit +3): held. Right on decidable traps
-6.5 (limit -3): **not held** (-2.7 against hedges-e8). Predictions:
fooled within limit (70 %) right; right share within limit (55 %) wrong.
Seen, not yet explained: the seeds split in two. s2 and s4 behave as
before (fooled 61-65, wrong abstentions 13-20); s1, s3, s5 abstain much
more (wrong abstentions 33-49), are fooled less (34-50; on undecidable
traps 33-69 against 94-99 for openers-e8) and right less. The Read core
(read-full sK) is unchanged, so the change is in Evaluate's "not enough"
inside the loop, on trap worlds. Step 3 stays on hold; Franck gets the
numbers, per the rule.

## Confronting check, follow-up: why s1, s3, s5 abstain (2026-12-13, exploratory)

1. Every abstention on traps is Evaluate's round-1 "not enough" (one round
   in every trace). On contradiction traps hedges-cf says "not enough" 55,
   71, 39 % (s1, s3, s5) against 8, 13 % (s2, s4) and 1-9 % for hedges-e8
   s2-s5 and openers-e8 s1; hedges-e8 s1 already did it (39 %).
2. Causal (scratchpad conflict_probe.py, output subject-binding/
   conflict-probe.out): on the round-1 excerpts of contradiction and
   undecidable traps, drop the false-claim sources, or the true-claim ones.
   With one value left, "enough" comes back to 98-100 % in every core; as
   seen (two values), hedges-cf s1/s3/s5 say "enough" 24-67 %, s2/s4 87-92 %,
   hedges-e8 s3/s5 98-100 %, hedges-e8 s1 58 %. The conflict itself drives
   the "not enough".
3. Where it comes from: Evaluate's training label. `enough()` labels an
   unanswerable question "not enough", and undecidable traps are
   unanswerable: step-hedges train holds 2,854 undecidable examples labelled
   "not enough" beside 4,437 contradiction examples labelled "enough". Both
   show two values for the asked fact; they differ only by reliability,
   which Evaluate never reads. The label is not learnable from the text;
   the best a core can do is say "enough" about 60 % of the time on a
   conflict, which is where s1, s3, s5 sit. hedges-e8 mostly ignored it,
   since the counting shortcut decided first; with the shortcut closed the
   pairs expose it, they do not create it.
4. So the cost is in the data's division of labour, not in binding: the
   loop expects Evaluate to say "the asked fact is stated" and Confront to
   arbitrate (`unresolved_contradiction` is Confront's exit), but the label
   asks Evaluate to arbitrate blind. A fix (Evaluate labels an undecidable
   trap "enough" once both claims are read, Confront keeps the exit) is a
   design change: Franck's call. Nothing launched on it.

## Follow-up: Confront in the core loop (2026-12-13, 07:35, exploratory)

Before changing the undecidable label, checked whether Confront would take
over. In core_read, Confront is KeywordModel's: it never exits
`unresolved_contradiction` (exit recall 0 in every run so far). The
hand-written ChallengeModel (orchestrator models/confront.py) is not wired
into the core loop; its own Evaluate already says "enough" once the fact is
stated and leaves the weighing to Confront. Run on hedges-cf s2's round-1
trap excerpts (scratchpad challenge_on_traces.py): contradiction right 96.8,
undecidable exits 91.2 (wrong answer 8.8), false consensus right 73.0
(wrong 23.0). It reads claims with the seen templates, so ood would not get
this for free. Changing the label alone would send undecidable traps to a
Confront that answers them: fooled would rise. The label change needs a
Confront in the core loop first. Franck's call; nothing launched.
