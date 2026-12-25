# Negated facts (next vocabulary step)

Status: decided on 2026-12-25. Step 1 below (the format) is done, and of
step 2 the world's negated facts (`--negation-weight`), the sentences that
state them and the questions that ask them, and the Python readers but
for the scores by case (see "The Python readers"); calibration and the
training arm follow.

## Why

Real text denies as often as it states ("shall not apply to", "is not
required to"), and the worlds deny nothing: no template holds *not*, *no* or
*never*, apart from the mention ", not to be confused with {m}". A core that
never read a denial cannot tell "X is a member of Y" from "X is not a member
of Y": everything but one word is the same.

`docs/design-hard-cases.md` ruled out any wording that denies, because a
denial read as a false claim. That holds for mentions, which state nothing.
This step is another thing: a denial the world holds and records.

## What a negated fact is

A fact of the world, true in it: for a subject whose real value is Z, the
world also holds that the subject does **not** stand in that relation to
another entity Y of the same kind. It is the same fact with a flag
(`negated`), not another relation: one list of relations, and only the
polarity changes.

It can be asked about like any fact, and answered the way the loop answers
everything, by copying a value from a source and citing it:

- source: "Orlan Teste is not a member of the Drousnol guild."
- question: "Which guild is Orlan Teste not a member of?" → "Drousnol".

## What the core has to learn: binding polarity

The *not* of the question must meet the *not* of the sentence.

| question | sentence read | expected |
|---|---|---|
| negated | negated, same subject and relation | answer the denied value |
| plain | negated only | not enough: search on, else abstain |
| negated | plain only | not enough: search on, else abstain |

The last two rows are a new hard case: the sentence holds the right subject,
the right relation and a value of the right kind, and still does not answer.
They are read apart from the rest, like the traps.

## What is in this step, and what is not

- Relations whose value is an entity only. "In which year was X not
  founded?" is not a question anyone asks; numbers come with the words of
  time and order.
- No yes/no question ("Is X a member of Y?"): the loop has no such answer
  today, and it is a new kind of answer, to be designed on its own.
- No false denial as a trap (a weak source denying the true value): the
  next step, once polarity is learned, so that two difficulties are not read
  as one.
- Words: *not* and *never* in seen forms. No contraction ("isn't"), which
  changes how words are cut. *no* later, unless it is seen elsewhere first.

## Guards: not creating a new shortcut

Done with the world's negated facts:

- They are drawn after everything else, on a stream of their own, for every
  link whether its negated fact is kept or not, behind `--negation-weight`
  (0 by default): at 0 no byte moves, above 0 no source, no question and no
  plain fact moves.
- They come after the plain facts, and a negated fact's id is its link's
  rank after them: the same under every weight, so two arms can be compared
  fact by fact, and a reader that takes the first fact of a subject and a
  relation still finds the plain one.
- The denied value is never the true one.

Done with the sentences (`worldgen/src/negated_sentences.rs`, after
everything else, on a stream of their own: no sentence and no question
written before changes; a source may gain a sentence, and sources are
renumbered around the new ones, as after the traps):

- Each clause that denies stays close to a clause that states: one word
  apart where English allows ("{s} is a member of {o}." / "{s} is not a
  member of {o}."), the verb's form too elsewhere ("lives in" / "does not
  live in"). So "does" and the bare verb stand in sources only where one
  denies: "not" and "never" are not the only words that tell.
- `val` and `ood` deny in a clause of their own each, made of seen words
  only. `ood`'s is its own stating clause with "not"; `val`'s never is
  `ood`'s, else `val` would read the pairing `ood` holds out.
- Neither a place nor an id tells a denial: it opens or closes its source
  at even odds (never in between, where it could part a pronoun from its
  subject), and a source of its own goes to a random place.
- The denied value stands nowhere else in its source, title included:
  Read's target is every occurrence of the answer in a required source.
  Where no source is free of it, or one time in four, the sentence gets a
  source of its own.
- An entity with two negated facts keeps one out of every source, like its
  plain facts; an entity with one keeps it out at even odds. The plain rule
  (exactly one per entity) cannot hold as it is: a guild has one link, and
  its seat would then never be denied in a source.
- A source stating a false claim hosts a negated sentence as often as any
  other; a copy, which only repeats its origin, hosts none.
- No source denies the value a false claim states for the same subject and
  relation: it would decide a contradiction meant to stay open. Weighing a
  denial against a claim is the next step's subject. The price: worlds
  have two or three guilds and three to five cities, so the denied value is
  often the claimed one, and a fact under a trap is denied in a source
  about half as often as another (0.27 against 0.55 at weight 1, on 600
  worlds). To count in the shares at calibration.
- A name never spells "never": when a world denies, such a name is drawn
  again, as for the other steps' words. A world it renames is then another
  world than at weight 0; none of the worlds the tests read is.

Left out of this part, and said here so that it is not taken for done: a
negated sentence takes an opener at the odds of any sentence, but no frame,
no common form, no pronoun, no mention and no joiner. The word of negation
tells the polarity by itself, so their absence gives nothing away that the
word does not; what it costs is that a core never reads "Records show that
X is not a member of Y". To weigh at calibration.

Done with the questions (`worldgen/src/negated_questions.rs`, on a stream
of their own, before the questions' forms):

- A one-hop question out of a trap is turned in place, at the weight's
  odds, to ask a negated fact: one a source states if the question had an
  answer, one kept out of every source if it had none. A world keeps its
  nine questions and as many unanswerable ones, shape by shape, and a
  negated question goes unanswered as often as a one-hop question does.
- Only a subject with two negated facts is asked, one stated and one kept
  out. With or without an answer, the sources then deny one thing of it:
  a subject nothing is denied of never says "no answer" by itself, its
  sentences are as many either way, and the relation has to be read. That
  is a person; a guild has one link, so where a guild is not based is
  written in sources and never asked.
- The answer is the value the sources deny. A subject linked to one entity
  is linked to none of the others, but one only is written as denied, and
  that one is in a source by the same rule as any answer.
- A negated fact is asked once at most, drawn among those left, and never
  where a false claim is made about its subject and relation.
- Five seen questions a relation, the seen ones with "not" or "never" and
  the seen denying clauses asked; `ood`'s is its own question with "not",
  `val`'s is `val`'s. A negated question takes a lead or a close as often
  as any question.
- One hop only: no chain ends on a denial, no comparison.

Known, and not fixed in this step:

- **"not" in a question says "no trap".** A negated question is never
  under a trap (the false denial is the next step), and it takes the place
  of a one-hop question out of a trap, so the plain one-hop questions left
  are under a trap more often than before. Both shares are to be measured
  at calibration for the weight retained; the false denial as a trap is
  what removes the tell.
- **The weight is not the share of questions turned.** It keeps the facts,
  then turns the questions, and a subject with one denial stated and one
  kept out must be left: the share turned grows with the weight, faster
  than it. Calibration reads the share, not the weight.
- **An unanswerable question names the facts it misses** (`absent_facts`,
  JSONL v6): with the world's `negated` flags and the sources' facts, a
  reader tells the three cases apart without reading a wording.

Of the three cases of the table, the third (a plain question, only the
denial stated) is rare as a question, because a plain fact and its denial
are kept out independently. A plain question meets a denial far more often
beside its answer, as a sentence that is not enough: that reading (the
plain link questions whose subject and relation are also denied in a
source) is the one to make at calibration, where the shares are set.

## The Python readers

What reads a world's facts, a source's phrasings or a question, checked
against a world that denies:

- **Labels come from ids and stay right.** Evaluate's label is "the
  required sources were read"; a stated example is a "yes" when its source
  states the asked fact by id. So a denial read for the plain question is a
  "no", the plain fact read for the question on the denial is a "no", and
  both are among the "no" always kept (the subject named and the same
  relation stated): the pair that asks to bind the polarity. A
  counterfactual copy without the plain clause leaves the denial beside
  the subject, labelled not enough. `train/tests/test_stated_negated.py`.
- **Read twins took a wording from a question on a denial** (fixed). A
  twin asks the clause mate's fact in a wording train's retrieve questions
  hold for its relation; "In which city does {s} not live?" would have been
  asked of the plain fact, the true city as its answer.
- **The rule on seen wording read "X not" as a subject** (fixed). Its
  questions take any words for `{s}`, for a chain's link, so "In which city
  does Orlan Teste not live?" was the plain question about "Orlan Teste
  not". It found no fact and abstained, right for the wrong reason, and
  code that asks whether a wording is known was told yes. What is left once
  the link is read must not end on "not" or "never" (a name of real text,
  "Concord, New Hampshire", is no `Cap Word`, so no stricter test). On a
  corpus that denies, the rule
  reads every source back to exactly its plain facts and a denial to none,
  and understands no question on a denial
  (`orchestrator/tests/test_rule_negation.py`).
- **Bridges and the human protocol** already leave a negated fact out
  (`chain_truth`, `protocol`), and the loader keeps it out of `facts`.
- **The baselines are left as they are.** `KeywordModel` and `DigModel`
  take the name beside the subject, so a denial fools them: that is what a
  rule without polarity scores, and it is a number to print, not to fix.
  A sentence that denies still brings its name in as a bridge to judge
  (`dig.links`): judging it is the core's.

**The floor that knows "not"** (`PolarityModel`, `models/polarity.py`): the
`challenge` rules, plus one. A seen question on a denial is answered by the
first sentence read that denies that subject's link in a seen form, and is
not found without one. The seen denying forms are in `templates_seen.json`
under keys of their own (`negated_sentences`, `negated_questions`): a rule
that read a denial as a statement would take what is denied for what is so.
On val and ood, whose forms are their own, the floor knows no denial and
falls to the rules below it. It writes its predictions with the other
baseline models; `just baseline` scores it once its file is added to that
recipe, which is the maintainer's to change.

Not to combine unseen: hiding words or sentences of a body
(`--hide-words`, `--hide-sentences`, off by default) can hide "not", and a
denial then reads as its plain fact while the target still tells them apart.

**The scores by case** (`docta_eval.polarity`, the `by_polarity` table of
`python -m docta_eval`, shown only where a world denies). Each one-hop
question a denial bears on has a case, told from ground truth alone: the
fact it requires or misses, the `negated` flags, what the sources state.

| case | asked | stated | expected | of 3600 |
|---|---|---|---|---|
| `denial_stated_alone` | the denial | the denial | the answer | 90 |
| `denial_beside_plain` | the denial | both | the answer | 172 |
| `denial_asked_plain_only` | the denial | only the plain fact | abstain | 101 |
| `denial_asked_neither` | the denial | neither | abstain | 63 |
| `plain_beside_denial` | the plain fact | both | the answer | 185 |
| `plain_asked_denial_only` | the plain fact | only its denial | abstain | 74 |

Beside the cases, two levels. `plain`: the one-hop questions on one fact no
denial bears on, what the cases are read against (306). `other`: every
other question, a chain, a comparison or a trap, which stand on two facts
or are Confront's to score (2609). A comparison that misses one of its two
facts names a single fact like a question on one; its template's second
option tells it apart, and it is `other`. The counts are those of
`--seed 42 --worlds 400 --negation-weight 0.75`, the cases made on purpose
(below); left to chance at 0.5 they were 58, 173, 104, 26, 26 and 17.

A source states its `facts`; what a liar claims states nothing. No cased
question has its fact or the opposite one lied about today, by how the
generator places denials and lies, not by a test of its own. One thing to
keep for the false denial as a trap: a liar's false value is often the
value the world denies without any source saying so.

**The cases are made on purpose.** Left to chance they come in the world's
proportions: on 700 train worlds at a weight of 0.5, 338 questions asked a
denial beside its plain fact and 35 a link whose denial alone is stated,
and nothing made a plain question meet a denial. So a question that is turned draws
what it asks in three steps:

1. the kind: a denial, a person's link beside its denial, or a guild's, at
   odds of 3, 3 and 1. Only a kind the world can still make both with and
   without an answer is drawn. Without that, whatever is easier to make one
   way is asked more often that way, and the question alone says something
   of its answer. Two such tells were measured before the rule was whole:
   "not" leaned to "no answer" (41 % against 35 %), and a guild's link was
   asked without an answer far more often than a person's (42 % against
   30 %), a guild leaving one fact of three unstated and a person one of
   four.
2. the case within the kind, at odds: 8 to 3 for the denial alone against
   beside its plain fact, 8 to 2 for neither stated against the plain fact
   only. The cases that need the link unstated are open in few worlds.
3. the link that makes the case.

No link is asked twice in a world, whatever its polarity, and no question
is turned on the link it asked itself: a question without an answer often
asks the one link its subject leaves unstated, and free to be turned on it,
it found "neither stated" where a question with an answer found that link
taken.

Which of a subject's two denials is kept out of the sources follows the
same care. When one of them denies a link no source states, it is kept out
35 times in 100, the share of one-hop questions without an answer, not at
even odds. A question without an answer asks the denial kept out, one with
an answer the stated one, and the second are about twice the first: at
even odds "the denial stated, its link not" and "neither stated" were open
in as many worlds for twice the questions on one side, the scarce case ran
out sooner there, and whether the plain fact is stated said something of
the answer (72 % with an answer when it is, 57 % when it is not, on 4200
train worlds).

A plain question
written this way takes its split's wording, not the added wordings of a
recipe. The cases are sized for a weight of 0.75: four of them need a
subject denied twice, rare below. On the val split of 6000 worlds at 0.75
(617 worlds): 177, 262, 172, 58, 275 and 137, in the table's order.

One number bounds them all: a world has 0.93 one-hop question without an
answer and out of a trap, for three cases that abstain. Five cases reach
100 questions on a split of about 600 worlds; "neither stated" holds 58
there, the price of keeping the denial of an unstated link out as often as
a question goes unanswered, and is read on those
(`experiments/negation-calibration`).

## Format: JSONL v5, then v6

A fact of the `world` line gains `negated`, true or false. It is in one
place only: a phrasing names its fact, and the fact says its polarity.
Like every field of a fact, it is ground truth, never a model input.

The `facts` table of the database does not hold the flag, and the loader
does not load a negated fact into it: without a column it would read as
true. Nothing reads a fact from the database, and a column there is a
change to `db/`, left to the maintainer.

v6 adds one field to a `question` line: `absent_facts`, the ids of the
world facts an unanswerable question rests on and no source states. One for
a one-hop question; one or two for a chain or a comparison, which may miss
both the facts it needs (about one such question in eight). Empty for any
other question: an answerable one, and a trap that requires nothing. A
reader refuses a line where the list and the question disagree. The
generator always knew these facts and tested its guarantee on them; they
were not written. Ground truth like `required_facts`, never a model input. A pure
format change again: the files are v5's plus the field (checked on
`--seed 42 --worlds 400`, the four splits, with and without negated facts).
The `questions` table of the database does not hold it, for the same reason
as `negated`.

## Steps

1. JSONL v5 with `negated` always false. A pure format change: the digests
   move once, on purpose, and the files are the old ones plus the field
   (checked on `--seed 42 --worlds 400`, the four splits).
2. The generator, behind its weight at 0, in four parts, each with its
   tests: the world's negated facts, a pass after everything else on its
   own stream (done); the sentences that state them; the questions that ask
   them; the Python readers. Until the last part, a weight above 0 is for
   the generator's own tests, not for training.
3. Calibration with no model: the share of negated sentences a weight
   gives, the three cases of the table in the wanted shares, a hand-written
   rule as the floor. The arm's rule and predictions are written then.
4. The training arm, the whole chain, five seeds, read by parts: the three
   cases one by one, then the existing shapes (none may lose), then `ood`
   once for the retained arm.
