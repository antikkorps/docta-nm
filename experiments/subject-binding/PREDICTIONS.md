# Subject binding: does a core check whose fact a sentence gives? (2026-12-11, written before the run)

## Why

Two faults found today may share a root:
- Evaluate: entity-valued families (city, guild, seat) spread across seeds
  in every arm (guild 84.7-91.3 on seen wording, experiments/val-seen);
  numeric families do not. An entity-valued sentence holds two names (the
  subject and the value), a numeric one holds one.
- Read 2 (read-openers10) answers with the right relation's value from
  another excerpt, about another subject, in 76 % of the retrieve answers it
  loses (experiments/read-retrieve-cost).

Franck's question (2026-12-11, 23:00): would climbing the vocabulary fix it?
Step 4 (joined sentences, several subjects and values in one sentence) is
the climb that exercises binding; joined-e8 is training.

## What runs

No training. A counterfactual probe like the carrier-word check: on
"enough" examples of the seen sets (experiments/val-seen; never trained
on), the asked subject's name in the sentence carrying the asked fact is
replaced by another person's or entity's name of the same kind from the same
world. The excerpts then state the relation for someone else: a core that
binds says "not enough" (Evaluate) or does not answer that value (Read).
Ground truth only picks the sentence and the replacement.

1. **Evaluate**, per family: mean P(enough) as written -> subject swapped;
   share of examples still judged "enough" after the swap.
   Cores: openers-e8 and hedges-e8 s1-5 (epochs from val-seen), then
   joined-e8 s1-3 on seen-joined when it is trained.
2. **Read**, retrieve questions with an answer: share of examples where
   Read still returns the asked value from the swapped sentence.
   Cores: read-common10 and read-openers10, seeds 1-5.

## Reading rule, fixed before

- A core **binds** on a family when the swap brings mean P(enough) below
  0.5 and at most 20 % of examples stay "enough" (Read: at most 20 % still
  answer the value).
- The **shared-root hypothesis** is supported when entity-valued families
  bind worse than numeric ones (still-"enough" share higher by 10 points or
  more, median over seeds) and the seeds faulty on seen wording (hedges-e8
  s2 guild, s4 and s5 seat; openers-e8 s4 guild) bind worse on those
  families than the sound seeds.
- **Franck's vocabulary lead** is supported when joined-e8 binds better
  than hedges-e8 (its reference) by 10 points or more on the still-"enough"
  share, median over seeds, on entity-valued families.

## Predictions (odds)

- Evaluate does not bind on most families (most still "enough" after the
  swap): 60 %. It was never trained on a sentence about the wrong subject
  with the right relation; the carrier-word check shows it reads the
  relation, nothing yet shows it reads the subject.
- Entity-valued families bind worse than numeric ones: 55 %.
- Faulty seeds bind worse than sound ones on their family: 45 %.
- read-openers10 binds worse than read-common10: 65 %.
- joined-e8 binds better than hedges-e8 by 10 points: 40 %.

## Reading (2026-12-12, 07:55)

Scripts (session scratchpad): subject_swap.py (Evaluate), read_swap.py
(Read), swap_lib.py (the swap: the asked fact's clause only, so joined
sentences keep their other fact), sb_reading.py (the rule). Seen sets:
seen-openers, seen-hedges, seen-joined (experiments/val-seen) and
seen-common, built today the same way for read-common10 (its four splits
byte-identical to step-common's). Skipped: examples whose carrying clause
does not name the subject ("{o} is on record as its seat"), about 8 %.
Epochs: val-seen's kept ones; joined-e8 kept epoch 8 on all three seeds
(s1 and s3 flagged under the floor on city and guild, s1 also on seat).

Evaluate, share still "enough" after the swap, median over seeds:

| family (1 hop) | hedges-e8 s1-5 | openers-e8 s1-5 | joined-e8 s1-3 |
|---|---|---|---|
| birth, height, elevation, founded, population, members | 1.1-5.1 | 3.7-6.6 | 8.3-13.8 |
| city | 47.4 (10.6-96.9) | 35.7 (5.9-47.7) | 28.6 (14.1-51.9) |
| guild | 62.4 (21.5-92.3) | 56.9 (5.7-92.6) | 41.0 (34.6-72.1) |
| seat | 19.6 (7.4-92.0) | 24.1 (6.4-46.3) | 23.4 (13.0-53.9) |
| entity - numeric, median of per-seed gaps | +44.8 | +35.2 | +22.4 |

2-hop families (whose first fact is an entity link) do not bind either:
hedges 32.6-53.2, openers 9.0-30.6, joined 23.8-41.4. Mean P(enough) after
the swap reaches 0.87 on the worst cells; as written, 1-hop families are
judged "enough" at 96-100 %.

Read, share still answering the asked value from the swapped sentence (of
those right as written, 97-100 %), mean over 1-hop families per seed:
read-common10 15.7 12.4 18.6 8.1 13.6 (median 13.6), read-openers10 10.4
21.1 14.6 21.7 13.5 (median 14.6). Weakest families in both: elevation,
members, seat; entity - numeric gap +2.5 and -5.3.

Against the rule:
- **Evaluate binds** on every numeric 1-hop family, every seed, both
  steps 2-3 arms; it **does not bind on entity-valued families** (city,
  guild, seat) nor on chains. Prediction "does not bind on most families"
  (60 %): wrong as stated; it fails exactly on the entity-valued ones.
- **Shared-root hypothesis: half supported.** Entity families bind worse
  by +44.8 and +35.2 points (rule: 10): yes. Faulty seeds worse on their
  family: seat yes (hedges s4 89.1, s5 92.0 against 7.4-19.6), guild no
  (hedges s2 62.4 and openers s4 65.0 sit below hedges s3 92.3 and openers
  s5 92.6, sound on seen wording). The seat fault and the binding fault
  share a root; the guild fault is not explained by binding alone. And Read
  does not share the split (gap +2.5, -5.3): its retrieve losses are not
  the same fault as Evaluate's.
- **read-openers10 worse than read-common10** (65 %): no, 14.6 against
  13.6, within the seed spread. Caveat fixed now, after the run: Read
  cannot abstain, so its share measures where it points when no right
  answer exists, not a refusal.
- **Franck's vocabulary lead**: by the rule's letter, joined-e8's entity
  median (33.1, s1-3) is 15.1 points under hedges-e8's (48.2, s1-5):
  supported. On the same seeds s1-3 hedges' is 42.4: 9.3 points, under the
  bound. And joined-e8 binds worse on numeric families (8.3-13.8 against
  1.1-5.1) and on comparisons (12.9-51.2, binds nowhere, against 5.4-12.5):
  its smaller gap is partly numeric families getting worse. Prediction
  (40 %): supported at the letter, not robustly.
- Seed 1 binds on entity families in both step 2-3 arms (hedges 10.6 /
  21.5 / 7.4, openers 5.9 / 5.7 / 6.4): binding on entity values is
  learnable with this data and size; nothing in training forces it.

Next, proposed to Franck: a targeted data fix (examples with the asked
relation stated for another subject, labelled not enough), its rule and
predictions written here before any run.

## Follow-up (2026-12-12, 09:30): the cause is an elimination shortcut

Written after the reading above, which stands. Natural near misses (the
asked relation stated for another subject) are already in 85-99 % of
1-hop examples, entity and numeric families alike (near_miss_stats.py): a
generator adding more would change little. Yet hedges-e8 s5 rejects
natural near-miss negatives (city 18 % "enough") and accepts the swap
(97 %), on the same question templates. Ruled out in turn: the title
naming the subject, the value (a name absent elsewhere encodes as the
same <name> token: swapping it changes nothing, to the decimal), the
excerpt's position, coarse statistics (excerpt count, titles, mentions,
length: equal between labels). With the swapped sentence and every
sentence naming the subject removed, s5 still says "enough" on 98 % (city)
and 99 % (seat).

What separates them: every entity has exactly one fact no source states
(CLAUDE.md, "No shortcut to abstention"). On an unanswerable question the
excerpts show all of the subject's other facts (3 of 3 for a person); on an
answerable one, one other fact is the withheld one (2 of 3). s5 follows that
count (withheld_cue.py). Causal check (elimination_causal.py): on natural
"not enough" examples, deleting the sentences of ONE other fact of the
subject (nothing about the asked fact changes, the answer stays "not
enough"):

| seed (hedges-e8) | city | guild | seat | numeric 1-hop |
|---|---|---|---|---|
| s5 | 18 -> 96 | 16 -> 83 | 22 -> 89 | unmoved |
| s4 | 20 -> 95 | 14 -> 91 | 19 -> 89 | unmoved |
| s3 | 16 -> 71 | 17 -> 94 | 15 -> 36 | unmoved |
| s1 | 14 -> 16 | 15 -> 31 | 14 -> 15 | unmoved |

Each seed's flips match its swap failures, including hedges s3 on guild
(92.3), which binding alone did not explain. The fault is an elimination
shortcut the generator offers on entity-valued families: seeing the
subject's other facts answers "is the asked one stated?" without reading
which sentence states it. Fixing it is a generator change and a rule of
CLAUDE.md: Franck's call.
