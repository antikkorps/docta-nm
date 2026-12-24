# subject-net: a net under the answer of the loop

Written 2026-12-20 21:54, before the loop is run with the net. Decided by Franck the
same day: a deterministic check warns the core, the core reads again; the
code never answers.

## Why

On `val`, whose chains word their link in a held-out way, the last full
tour (what-names, five seeds, medians) reads:

| model | chain accuracy | chain false abstention |
|---|---|---|
| core_read (splits a chain by its seen wording) | 24.6 | 26.6 |
| core_bridge (no rule on the wording) | 46.7 | 50.0 |

Diagnosis on the Read examples of `val`: every wrong final answer of a
chain is the right relation said of another entity, while the bridge itself
is read right 99 % of the time. core_bridge already refuses an answer no
sentence ties to the subject; it then abstains.

## What changes

`core_net` is core_bridge with one more step. The Read core answers first.
Code checks that the answer is said in a sentence about the question's
subject, or about the bridge the core itself pointed at (a sentence that
names no one stays with the one before; no list of pronouns). If not: a
warning, written in the trace; the bridge is searched if only its link was
read; the core then reads again the sentences about that bridge alone, its
link left out, and the Evaluate core judges that second reading before it
is stated. No link wording is read. Code: branch `subject-net`, commit
e958ea1 (the second commit holds what an independent review of the first
found: a pronoun list that glued sentences about other entities, the link's
source not cited, the link read again, a second reading nobody judged).

## Calibration, before the loop (`probe.py`, no retraining)

The same rule on the Read examples of `val` (the excerpts already hold the
bridge's sentences; the Evaluate core's judgement is not played; ground
truth only scores). First reading → after the warning and the second
reading:

| Read core | chains (5,901) | one hop (6,226) |
|---|---|---|
| noun-questions s3 | 60.5 → 95.8 | 99.3 → 99.3 |
| noun-questions s4 | 59.9 → 95.5 | 99.1 → 99.0 |
| what-names s1 (older data than this val) | 57.2 → 92.5 | 66.2 → 67.0 |

It moves where it should and stays put where it should: on noun-questions
s3, 2,128 warnings on chains (first reading right in 0.7 % of them, second
in 98.6 %) and 20 warnings on one-hop questions. Left alone, unverified: the
512 chains (60 % right) whose link sentence names its subject by a pronoun,
so no bridge is tied to the subject. Three defects of the probe were found
and fixed before these numbers: a pronoun inside a sentence was not seen,
families were labelled by a missing bridge example, and the pronoun list
glued sentences that name their own subject.

Upper bound, not adopted: replacing the link in the question by the bridge,
the link found by a structural rule, reads 99 % of the final answers. It
would pass `ood` by a rule; it stays a bound.

## The measure

The loop on `val` and `test` of the what-names tour
(`/runs/what-1/data/worlds`), with that tour's cores (Evaluate epoch 8 and
Read, seeds 1 to 5, paired), `--confront read`, code e958ea1. One run
scores core_bridge and core_net on the same cores and the same searches, so
the only difference is the net. core_bridge must reproduce the tour's own
numbers within 1 point (the code moved since): if not, that is read first.
`ood` is not read.

## Rule

core_net replaces core_bridge in what a full tour reports if, on `val`,
medians over the five seeds: chain accuracy rises by 10 points or more,
overall accuracy does not fall, abstention F1 does not fall by more than 2
points, and chain accuracy is higher on at least four seeds of five. Both
scores stay reported side by side either way.

## Predictions (odds)

1. `val` chain accuracy, core_net ≥ core_bridge + 10 points. 75 %
2. `val` chain accuracy, core_net ≥ 65. 40 %
3. `val` retrieve accuracy within 1 point of core_bridge. 80 %
4. Comparisons: the same predictions, to the question (the net skips them). 95 %
5. `val` abstention F1 not more than 2 points under core_bridge. 55 %
   The risk: a chain no source answers gets an answer read again about the
   bridge, when the Evaluate core says enough.
6. `test` chain accuracy, core_net ≥ core_bridge + 10 points. 70 %
7. Warnings on answerable one-hop questions: under 3 % of them. 75 %

## Reading of the first measure (stopped after one seed)

Run at e7c5deb (e958ea1 plus a type narrowing, no behaviour change). The
measure was stopped once seed 1 of `val` and of `test` were scored: the cause
below is a defect of the code, and four more hours would have measured it
four more times.

core_bridge reproduces the tour on seed 1 to the decimal (`val` chain 47.9,
retrieve 82.5, overall 70.1, abstention F1 79.4).

| seed 1 | chain, core_bridge | chain, core_net | overall | abstention F1 |
|---|---|---|---|---|
| `val` | 47.9 | 51.0 | 70.1 → 71.2 | 79.4 → 79.9 |
| `test` | 53.4 | 57.7 | 72.8 → 74.2 | 79.1 → 79.6 |

Prediction 1 (and 2, 6) missed on this seed: +3.1 on `val`, +4.3 on `test`,
where 10 was predicted. Retrieve is the same to the decimal (82.5), the
comparisons too (79.5), and 0.4 % of answerable one-hop questions are warned
(17 of 4,302): predictions 3, 4, 5 and 7 hold on this seed.

Why. Of the 4,165 answerable chains of `val`, 46.0 % are warned; 26.3 % are
warned, read again at every evaluation, and still end as not found. Replayed
on what the loop gathered (`judged.py`, 400 of them): the second reading is
right 99 % of the time, and the Evaluate core refuses it every time. It was
handed the bridge's sentences alone. It was taught that a chain is enough
with its link: without the link sentence it says, rightly, not enough. The
calibration before the measure did not play that judgment (it said so), and
the judgment was added after the code review without a measure of its own.

| second reading judged on | answerable (400) | no source answers (400) |
|---|---|---|
| the bridge's sentences alone | 0 stated | 0 stated |
| everything read | 396 right, 4 wrong | 392 wrong |
| the bridge's sentences and its link | 289 right, 0 wrong | 0 stated |

A judgment is needed (everything read lets 98 % of the unanswerable chains
through: the sentence that misled the first reading passes for the missing
fact), and it must see the link.

## Second measure: the second reading judged with its link

One change: the Evaluate core judges every sentence naming the bridge (its
link and what is said of it); the Read core still reads the bridge's
sentences without the link. Same data, same cores, five seeds, same rule.
The corrected model, played on the warned questions of `val` seed 1: 295 of
400 answerable chains now right, none wrong; 0 of 400 unanswerable answered.
That would put `val` chain accuracy near 71 on that seed.

Predictions (odds):

1. `val` chain accuracy, core_net ≥ core_bridge + 10 points. 90 %
2. `val` chain accuracy, core_net ≥ 65. 70 %
3. `val` retrieve accuracy within 1 point of core_bridge. 90 %
4. Comparisons: the same accuracy to the decimal. 95 %
5. `val` abstention F1 not more than 2 points under core_bridge. 85 %
6. `test` chain accuracy, core_net ≥ core_bridge + 10 points. 75 %
7. Warnings on answerable one-hop questions: under 3 % of them. 90 %
8. `val` false abstention on chains falls by 15 points or more. 70 %

Watched, from the review of the change: the judgment sees more than is read.
A link sentence that itself carries a value of the asked kind, or a sentence
naming both the bridge and the subject, could make the Evaluate core say
enough on a chain no source answers. The count of unanswerable two-hop
questions answered, with and without the net, is read next to the rule.

## Reading of the second measure

Run at f95e112, five seeds, the what-names tour's data and cores, core_bridge
and core_net in the same execution. Medians over the five seeds:

| | chain | false abstention on chains | retrieve | compare | overall | abstention F1 |
|---|---|---|---|---|---|---|
| `val` core_read | 24.6 | 26.6 | 82.8 | 79.5 | 63.8 | 79.7 |
| `val` core_bridge | 46.7 | 50.0 | 80.1 | 79.5 | 69.9 | 79.2 |
| `val` core_net | 74.9 | 24.1 | 80.1 | 79.5 | 77.3 | 84.7 |
| `test` core_read | 77.2 | 18.3 | 88.8 | 78.5 | 81.6 | 84.6 |
| `test` core_bridge | 51.9 | 37.8 | 85.9 | 78.5 | 72.4 | 79.1 |
| `test` core_net | 71.9 | 19.4 | 85.9 | 78.5 | 79.3 | 83.9 |

Chain accuracy by seed, core_bridge → core_net: `val` 47.9 → 75.5, 42.0 →
68.3, 49.1 → 76.9, 46.7 → 74.9, 44.3 → 65.0; `test` 53.4 → 75.5, 46.8 → 63.0,
50.1 → 71.5, 51.9 → 73.8, 52.5 → 71.9.

The rule holds: on `val`, chain accuracy +28.2 (10 asked), overall accuracy
+7.4, abstention F1 +5.5, chain accuracy higher on five seeds of five.
core_net replaces core_bridge in what a tour reports; both stay side by side.

Predictions:

1. Held: +28.2.
2. Held: 74.9 (lowest seed 65.0).
3. Held: the same to 0.1 point on every seed.
4. Held: no comparison answered differently, on any seed, `val` or `test`.
5. Held: +5.5.
6. Held: +20.0.
7. Held: 0.4 to 2.2 % on `val`, 0.2 to 0.5 % on `test`.
8. Held: −25.9 points.

All eight held, the first seven given 70 to 95 %: after the calibration on
the corrected code the odds could have been higher.

Watched: unanswerable two-hop questions that get an answer, core_bridge →
core_net, by seed: `val` 39 → 7, 113 → 105, 40 → 20, 39 → 30, 95 → 73 (of
2,125); `test` 165 → 96, 164 → 118, 142 → 91, 136 → 74, 161 → 95 (of 1,931).
Fewer on every seed: the judgment on the link and the bridge is stricter
than the one on everything read, and the holes the review named do not show.

What is left. On `val`, a quarter of the answerable chains still end as not
found, and on `test` core_net stays 5.3 points under core_read, the model
that knows the seen link wordings. `ood` is not read here: it waits for a
full tour.

## What is left on `val` chains, and a tie by pronoun

Diagnosis on the second measure's traces, `val` seed 1 (ground truth only
labels). Of the 4,165 answerable chains, 995 still end as not found. Two
blocks hold nine in ten of them:

- 503 (12.1 %) stop at the first evaluation: no name is searched. Replayed,
  300 of them: the link's source was not found by the search in 93; in 194
  it was read, but the link is said without naming the subject ("Kimias
  Zaezousvol ... Robith is guild to her."), and in 184 of those the core
  points at the true bridge, which code refuses because no sentence naming
  the subject brings it in; in 13 the core points elsewhere.
- 389 (9.3 %) search the bridge and read everything, and the Evaluate core
  never says enough (300 replayed: the bridge pointed right in 297, the
  reading on the bridge's sentences right in 260; enough on everything read
  in 0, on the link and the bridge in 58). The Evaluate core never saw
  these link wordings: left to the full tour, whose recipe adds question
  forms it was never trained on.

The tie. A run starts at a sentence naming the question's subject with no
pronoun of its own. In it, a sentence that names one name, holds a
third-person pronoun and states no number ("Varnelle is his home.") ties
that name to the subject. Sentences naming no one go on; any other sentence
naming someone ends the run. core_net only; core_bridge and the keyword
baselines keep their rule. The pronouns are a closed list of grammar words,
the same in every split, not a wording of the generator.

Calibration on what the first search returned (1,000 questions per family,
`val` seed 1; the core's pointer, kept or not by each tie):

| tie | chains: true bridge searched | chains: another name searched | unanswerable two-hop: a name searched |
|---|---|---|---|
| a sentence naming the subject (today) | 85.2 % | 2.4 % | 66.9 % |
| the sentence after one naming the subject | 92.8 % | 2.9 % | 76.2 % |
| any later sentence of the source | 93.1 % | 3.0 % | 78.3 % |
| a pronoun run from the subject | 93.1 % | 2.6 % | 73.4 % |

The pronoun run finds as many true bridges as the loosest tie, with the
fewest other names and the fewest searches on questions no source answers.

In the loop, on 2,500 `val` questions of seed 1 (the same cores; before =
the second measure's own decisions on these questions; core_bridge gives
the same 2,500 decisions in every run):

| | chains right (1,200) | chains wrong | unanswerable two-hop answered (800) | one hop right (300) |
|---|---|---|---|---|
| before | 76.1 % | 0.4 % | 0.4 % | 79.0 % |
| every pronoun sentence goes on about the subject | 80.2 % | 1.7 % | 2.4 % | 78.7 % |
| a pronoun sentence ties its names, unless it states a number | 81.4 % | 0.4 % | 0.6 % | 78.7 % |
| the tie above (after the review) | 80.4 % | 0.3 % | 0.6 % | 79.0 % |

The first version was wrong and is not kept: it took "It is known that
Folel has a founding year of 1790." for a sentence about the subject, and
another entity's fact passed for the subject's. The second still tied names
no fact gives the subject on 50 of 3,000 chains' own sources (the review's
count: "It is said that Kel is guild to Brask." after the subject's
sentence; "Kel is guild to him. Dorn is his home." read as Kel's home), and
lost a right answer when a pronoun sentence said a fact of a bridge already
tied by name. The tie kept: 0 such names on the chains' own sources (15 of
3,000 over every source of the world), 208 of the 248 bridges no sentence
naming the subject brings in. It gives a point of chains back for that.

No measure of its own on five seeds: the full tour reads it, core_bridge
beside core_net. On other data and cores, so the tie's own effect is what
this sample shows, not what the tour will show.

## A second judgment when everything read is refused

Where the lead comes from: an outside assistant reading the public code
noticed that when the Evaluate core refuses everything read, the net never
runs (`bridge_model.evaluate`). That is the block left above: the bridge
searched and read, the Evaluate core never saying enough.

The change. Refused on everything read, the Evaluate core judges once more
the bridge's sentences and its link alone, once the bridge was read. Enough
there, the verdict is narrow: only an answer said of that bridge may be
stated (the first reading if it is said of it, else the reading again), no
answer said of the subject alone, no weighing of what the rest of the
reading says of other names; the trace says "not enough on everything read,
enough on {bridge} and its link". core_net only.

Calibration off the loop, `val` seed 1, the what-names cores, questions dug
and refused on everything read: 82 of 385 answerable chains judged enough
the second time, all read right; 0 of 400 chains no source answers.

In the loop, the same 2,500 `val` questions as above, against the pronoun
tie alone:

| | chains right (1,200) | chains wrong | unanswerable two-hop answered (800) | one hop, unanswerable one hop |
|---|---|---|---|---|
| the pronoun tie | 80.4 % | 0.3 % | 0.6 % | 79.0 %, 1.0 % |
| with the second judgment, first version | 83.1 % | 0.3 % | 0.8 % | the same |
| with the second judgment, after the review | 83.1 % | 0.3 % | 0.8 % | the same |

The review found that under Confront a narrow verdict could be handed to the
weighing of sources, which then stated another name's fact: the first
version's line above was measured with that defect. Fixed with a test
that reproduces it; on this sample the numbers do not move (the same 32
chains recovered, all right; the one unanswerable chain newly answered is
not that defect's). No five-seed measure of its own yet: it is run on the
forms tour's cores once the tour is read, core_net with and without it.

### The five-seed measure, written before it runs

Written 2026-12-22, before any loop of the forms tour was read.

The measure. The forms tour (`runs/forms-1`, `dev` at ce5feaf) gives core_net
without the second judgment. The loop is run again on the same cores and the
same data with `dev` at 054bacc, five seeds, `val` and `test`: core_net with
it. Nothing is trained.

Control before reading. core_read and core_bridge do not change between the
two commits: their predictions must be the same, question for question, in
both runs. If they differ, the comparison is not read until the difference
is explained.

Rule. The second judgment stays if, medians over five seeds, on `val` and on
`test` alike:

- core_net's chain accuracy is up by at least 1 point;
- unanswerable two-hop questions answered are not up by more than 0.5 point;
- core_net's overall accuracy is not down, and its abstention F1 is not more
  than 0.5 point under.

If it fails on either split, core_net goes back to the tour's behaviour.

Predictions (odds), medians over five seeds, with against without:

- S1. `val` chain accuracy up by 2 points or more. 70 %
- S2. `test` chain accuracy up by 1.5 points or more. 60 %
- S3. Unanswerable two-hop questions answered up by no more than 0.3 point
  on both splits. 75 %
- S4. The rule holds. 70 %

`ood` after it. The single reading of `ood` written in the forms tour's
protocol uses the code this rule keeps: 054bacc if the rule holds, ce5feaf
if it does not. Its predictions O1 to O4 stay as written, with no new odds.

### Reading of the five-seed measure (2026-12-22)

Run at 054bacc on the forms tour's cores and data: `test` on the Ryzen,
`val` seeds 1 to 3 on the Mac and 4, 5 on the Ryzen. Read with
`compare.py`, written and calibrated before the runs ended.

Control. core_read and core_bridge answer every question as in the tour, on
the ten runs and on both machines: 0 of 19,026 `val` questions and 0 of
17,307 `test` questions differ, for each seed and each model.

core_net, without → with the second judgment, seeds 1 to 5, then the
medians:

| | `val` | `test` |
|---|---|---|
| chain | 77.4 → 78.1, 75.1 → 77.2, 77.6 → 80.0, 71.9 → 73.7, 80.4 → 81.2: 77.4 → 78.1 | 76.9 → 78.4, 69.6 → 71.3, 76.1 → 77.1, 69.6 → 73.6, 77.9 → 79.2: 76.1 → 77.1 |
| overall | 81.0 → 81.2 | 80.7 → 81.0 |
| abstention F1 | 84.8 → 85.2 | 83.9 → 84.1 |
| unanswerable two-hop answered, % | 16.8 → 17.2, 6.4 → 7.6, 9.6 → 10.3, 4.8 → 5.1, 11.3 → 11.6: 9.6 → 10.3 | 7.4 → 7.7, 11.6 → 15.5, 4.9 → 5.2, 3.5 → 3.9, 10.5 → 11.3: 7.4 → 7.7 |

**The rule fails on `val`.** Between the two medians, chain accuracy is up
by 0.7 point where 1 was asked, and unanswerable two-hop questions answered
are up by 0.7 point where 0.5 at most was allowed. On `test` it holds (+1.0
and +0.3). Overall accuracy and abstention F1 are up on both.

The rule's wording left two readings, and they disagree: the difference
between the medians (above), or the median of the five per-seed differences
(`val` chain +1.8, unanswerable +0.4: it would hold). The first is the one
the script was written with before the results, and the one every tour is
read by; Franck decided for it on 2026-12-22. A rule written from now on
says which of the two it means.

So core_net goes back to the tour's behaviour: the second judgment leaves
`dev`. The gain on chains is real on every seed (+0.7 to +4.0) and small;
it is paid in answers no source supports, the weakness the forms tour's
reading found in this same judgment. Once the Evaluate core is trained on
what the net hands it (`experiments/narrow-judged`), the second judgment
may be measured again, with that core and a protocol of its own.

Predictions: S1 missed (+0.7 on `val`, 2 predicted). S2 missed (+1.0 on
`test`, 1.5 predicted). S3 missed (+0.7 on `val`, 0.3 allowed). S4 missed.
Four of four, given 60 to 75 %: the calibration on 2,500 questions of one
seed (chains +2.7 points, unanswerable +0.2) did not carry to five seeds
and other cores. The `ood` reading uses ce5feaf.
