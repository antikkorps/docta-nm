# Changelog

All notable changes to Docta-nm are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html): while the version
is `0.0.x`, anything may change between releases.

Every pull request that a user or contributor would notice adds its line under
**Unreleased**. A release moves those
lines under a new version, and its GitHub Release carries the reference scores.

## [Unreleased]

- **A floor that knows "not"** (`PolarityModel`, written with the other
  baseline models): the hand-written rules, plus one that answers a seen
  question on a negated fact from the sentence that denies it and from
  nothing else. worldgen exports the seen denying forms it reads
  (`templates_seen.json`, keys `negated_sentences` and `negated_questions`).
  What a core that binds polarity has to beat (`docs/design-negation.md`).
  `just baseline` scores it beside the others.
- **The cases a negated fact makes are made on purpose**
  (`docta-worldgen --negation-weight`): a question that is turned draws its
  case first (a denial asked or a link beside its denial, then which of
  the two is stated), the same way with and without an answer, then the
  link that makes it. Left to chance, three of the six cases were almost
  never met. At 0, the default, nothing moves; above 0 the questions
  differ from those of the earlier commits (`docs/design-negation.md`).
- **Scores by the case a negated fact makes** (`python -m docta_eval`,
  table `by_polarity`, only where a world denies): six cases, by what a
  one-hop question asks (the denial or the plain fact) and what the sources
  state of it (that one, the other, both or neither), beside the plain
  one-hop questions they are read against. Told from the file's ground
  truth, no wording read (`docs/design-negation.md`).
- **JSONL v6**: an unanswerable question names the world facts it misses
  (`absent_facts`: one, or two for a chain or a comparison that misses
  both; empty for any other question). The generator always knew them; a reader can now tell the unanswerable cases apart without reading a
  wording, a plain question whose denial alone is stated among them
  (`docs/design-negation.md`). A pure format change: the files are v5's plus
  the field, the digests move once, and data must be generated again
  (`just gen && just load`); the reader accepts v6 only.
- **A number-word tool** (orchestrator, `tools/number_words.py`): the words
  a text writes a number in to their value, and back. "six" is 6,
  "twenty-one" 21, "third" the rank 3, "two hundred and five" 205. The
  words come from one plain-text table per language
  (`tools/numbers/en.txt`, `fr.txt`) that a person can read and correct;
  the same code reads both, and a table changed changes the value with
  nothing else touched. It converts what it is handed and never looks for a
  number in a text; words the table makes no number of give no value
  ("twenty thirty", "two-thirds", ordinals above 99). Not yet called by the
  loop.
- **JSONL v5**: each fact of a world says whether it is a negated one
  (`negated`), false everywhere until the negation generator exists
  (`docs/design-negation.md`). A pure format change: the files are the old
  ones plus that field and the version, so the committed digests move once.
  The reader accepts v5 only: regenerate the splits (`just gen`), then
  reload them (`just load`).
- `fit --resume` also refuses data whose content changed at the same size
  and with the same vocabulary (a label, an order): the run records a digest
  of its examples. A run saved before this is compared as before.
- The README and the code say what *justified accuracy* checks: a right
  answer with every required source cited, not that the cited text was read
  rightly. Its name and its key in `scores.json` are unchanged.

### Added

- **A world can hold negated facts (`docta-worldgen --negation-weight`)**:
  for that share of its links (where a guild is based, where a person
  lives, which guild they belong to) the world also holds that the subject
  is *not* linked to another entity of the same kind, as a fact with
  `negated: true`, and sources state it ("Orlan Teste is not a member of
  Drousnol."): at either end of a source that names the denied value
  nowhere else, or in a source of its own, one negated fact per entity kept
  out of every source. Questions ask it ("Which guild does Orlan Teste not
  belong to?"), in place of some of the one-hop questions, more of them as
  the weight grows, unanswerable as often as these. The Python readers follow, and until
  then a weight above 0 is for the generator's own tests
  (`docs/design-negation.md`). 0, the default, holds none and moves no byte;
  above 0, no plain fact and no sentence written before changes (sources
  are renumbered around the new ones), a world keeps its nine questions
  and its unanswerable ones, and a negated fact keeps its id whatever the
  weight. The readers that look a link up among
  a world's facts never take a negated one for it (the human protocol's
  decoy, the bridge of an unanswerable chain), and the loader does not put
  a negated fact in the `facts` table, which has no column to say so.
  Read twins borrow no wording from a question on a negated fact, and the
  rule on seen wording no longer reads "Orlan Teste not" as the subject of
  a plain question.
- **A first piece of the Rust engine** (`engine/`, crate `docta-engine`): the
  Evaluate core's forward pass, from token ids to its logit, in code of ours
  with no inference library. `python -m docta_train.export_core` writes a
  core's weights in a format of ours; `docta-engine evaluate CORE` answers
  one line of ids with one logit. On five trained cores and 2,000 examples
  of `val` each, the largest difference with PyTorch is 2.9e-05 and no
  decision differs. One core, one question: 0.01 s from start to answer
  against 1.33 s for Python with PyTorch, 8 MB of memory against 265 MB, a
  program of 534 KB; 2.8 times PyTorch's time per example, untuned. Tokens,
  the Read core and the loop are not in it yet. Rule, predictions and
  reading: `experiments/rust-forward/PREDICTIONS.md`.
- **The engine makes the tokens itself** (`words.py` in Rust: words,
  numbers, names by rank, a date's roles, the asked option): `docta-engine
  evaluate CORE` takes a question and its excerpts as text, `docta-engine
  tokens CORE` gives the ids. A core's file now holds its vocabulary
  (format `docta-core-v2`). The ids are Python's on every Unicode scalar
  value in six contexts, on 29,535 examples of `val` with the Evaluate and
  the Read vocabularies, and on 104,048 pieces of real text. Rust's own
  character classes part from Python's on 12,326 scalar values and its
  lowercasing on 55, so the engine carries tables generated from Python,
  and tests keep the tables and the fixtures in step with it. Rule,
  predictions and reading:
  `experiments/rust-tokens/PREDICTIONS.md`.
- **The engine serves the Read core too** (`docta-engine read CORE`): it
  scores every token, takes the best body word and copies the number or
  the name that stands there with its source, for the answer or for the
  name to search next. `export_core` writes a Read core with its second
  pointer. Rule, predictions and reading:
  `experiments/rust-read/PREDICTIONS.md`.
- **The loop can ask a Sourcier store in place of the database**
  (`run_core --sourcier PROGRAM STORES`): one store per world, read by the
  `sourcier` program, a model still seeing only `source_id`, `title`,
  `body` and `reliability`. Same cores, no retraining, five seeds on `val`,
  core_net: overall 89.3 → 88.9, abstention F1 91.4 → 90.9, chains 84.7 →
  83.2, retrieve 87.1 → 87.7, comparisons 96.6 → 96.4, traps 80.8 → 85.6
  (false consensus 68.5 → 80.5, since identical texts come back once;
  contradiction 94.0 → 91.3). Rule, predictions and reading:
  `experiments/sourcier-junction/PREDICTIONS.md`.

- **A comparison searches each name it weighs**, after the question itself:
  asked whole, a comparison's five hits often went to one option and the
  other's source was never read (both required sources among the hits for
  85.2 % of `val` comparisons, 99.4 % with the names). In the loop, five
  seeds, core_net: comparisons 82.8 → 96.6 on `val` and 80.0 → 96.3 on
  `test`, overall 84.8 → 89.3 and 83.7 → 89.3, abstention F1 87.7 → 91.4 and
  86.9 → 91.3; chains, retrieve and traps do not move by one question. The
  cost, on `test`: unanswerable comparisons answered 87 → 102 on the median
  (of 1,956), and wrong answers up by 1 to 32 a seed (of 3,912). `ood` was
  not read again. Rule, predictions and readings:
  `experiments/compare-names/`.
- **Questions built from a lead and a noun** (`docta-worldgen --noun-weight`,
  0 by default): a share of train's and test's questions is asked as one of
  six leads before the noun of what is asked ("You know the guild of
  {s}?", "Which is the founding year of {s}?"), a question asking a name
  four times as often as one asking a number, so no lead goes with one kind
  of answer and every noun is asked by six leads. A lead writes
  no rare word the sources write. The elevation has no noun; val and ood
  never take a form. The keyword baseline reads the noun after a lead, and
  the forms join the seen wordings the rules read.
- **`core_net`, a net under the answer** (`just core`, beside `core_bridge`):
  once the Read core has answered, code checks that the answer is said in a
  sentence about the question's subject or about the bridge the core itself
  pointed at. If it is not, a warning is written in the trace (`warning`, in
  the evaluate step), the bridge is searched if only its link was read, and
  the core reads again the sentences about that bridge alone; the Evaluate
  core judges that second reading on the bridge's sentences and its link.
  Code never answers, and no link wording is read. A link said with a
  pronoun ("Varnelle is his home." after a sentence naming the subject) ties
  the bridge to the subject for `core_net`. Both scores stay side by
  side, in `just core` and in the retrain-all pipeline. On the what-names
  tour's cores (medians, 5 seeds), chains go from 46.7% to 74.9% on `val`
  and from 51.9% to 71.9% on `test`, abstention F1 from 79.2% to 84.7% and
  from 79.1% to 83.9%; `ood` not measured yet.
- **Ten more clauses per relation** (`docta-worldgen --clause-weight`, 0 by
  default): a share of the sentences no frame, common form or verbal form
  took is written in one of ten added clauses of its relation ("is housed
  in", "is part of", "remains in"), in every form of the grammar, a clause
  drawn first and then one of its forms. val and ood each write one added
  clause of their own, made of words train writes, so a relation is measured
  on two unseen clauses. The rules are given the seen ones. At 0 no world
  and no byte moves; above 0 no other sentence changes its wording.
- **Read can train with words hidden** (`fit_read --hide-words`,
  `--hide-sentences`, both 0 by default): in training only, a share of the
  plain words of the excerpts, or of their sentences whole, is read as
  unknown; names, numbers, the question and the titles stay. An experiment's
  option (`experiments/hidden-words`): a core read a fact at 100 % where the
  source says the question's word again and at 74 to 100 % where it does not.
- **Questions said in forms** (worldgen, `--question-form-weight`): a source
  sentence is written by a grammar, thousands of forms per predicate; a
  question came from a list of three, then six, and a core's score on one
  unseen wording moved by tens of points between epochs
  (`experiments/comparison-wordings`). A share of train's and test's
  questions, of every shape, answerable or not, is now said in a form: one
  of twenty leads before it ("I wonder: ", "My question: "), one of thirteen closes
  after it (", please?", ", your guess?"), or both. The question keeps its
  words; no form writes a word a source writes; `val` and `ood` say the
  seen forms around their own held wordings, and each a lead and a close
  no other split says, made of the seen forms' words ("Please, my
  question: ", ", I am curious?"; "I am asking you: ", ", answer me?"); no
  source moves. 0, the default, writes none. The rules read a
  question past a seen lead and a seen close (exported with the seen
  phrasings), never past val's or ood's own. Read's twins, drawn from
  train's templates, are still said in forms more often than its
  questions: the weight stays 0 in the loop of record. First step of
  `docs/design-question-grammar.md`.
- **Three more wordings per comparison** (worldgen, `--comparison-weight`):
  each comparison was asked in three sentences in train and in a fourth in
  `val`, where a Read core read the first option named whichever was asked,
  or another number about the asked one (`experiments/comparison-wordings`).
  A share of train's and test's comparisons, answerable or not, now takes
  one of three added wordings of its predicate ("I wonder whether {s} or
  {o} lies higher: which one?", "My question concerns {s} or {o}:
  which one is taller?", "One was founded earlier, {s} or {o}: which?"). The two
  names keep their order and stay around "or"; no added wording takes the
  structure of `val`'s or `ood`'s, puts the names where theirs are, or
  ends as theirs do; `val` and `ood` do not change; no
  source moves. 0, the default, asks none. The rules read the added
  wordings from a list of their own (`more_comparisons` in the seen
  templates).
- **Three more wordings per question** (worldgen, `--question-weight`): each
  predicate was asked in three sentences in train and in a fourth in `val`,
  whose score swung by tens of points from one epoch to the next
  (`experiments/date-roles`). A share of train's and test's one-hop and
  two-hop questions, answerable or not, now takes one of three added
  wordings of its predicate ("Where does {s} live?", "How large is the
  population of {s}?", "What guild does {s} belong to?"). No added wording is
  `val`'s or `ood`'s, which do not change; no source moves. 0, the default,
  asks none. The loop of record will set it at 0.5 with the next full tour
  (`experiments/question-wordings`). The rules read them from a list of
  their own (`more_questions` in the seen templates, where the "What"
  forms now stand too), so the real-text and delexicalised question
  builders draw from the three first, as before both steps. A name never
  spells "large" when the option is set.
- **Day and month questions** (worldgen, `--date-part-weight`): every
  question about a dated sentence asked the year, and on some seeds the
  cores gave the day for it ("23rd August 1947", answer 23;
  `experiments/dates-verbal`). Half of train's and test's plain retrieve
  questions about a year its one sentence writes in a date now ask the day
  or the month instead ("On what day of the month was {s} born?", "In what
  month was {s} founded?"). The day and the month stay decor no fact
  records, so the question is asked only where one sentence gives the date,
  never under a trap, and where its answer stands once in the source. A
  part goes unanswered about as often as a year does. `val` and `ood` do
  not change, and no source moves; `test` now holds these questions, so its
  scores compare with earlier ones part by part only.
- **"What" questions asking a name** (worldgen, `--what-weight`): every seen
  question starting with "What" asked a number, and `val`'s own guild
  question, "What is the guild of {s}?", asks a name. The cores answered it
  with a year: right 65 % of the time before the dates step, 22 % with it
  (`experiments/dates-verbal`). Half of train's and test's questions about
  the city a person lives in or a guild is based in are now asked with "What
  is the ... of {s}?". The guild has no such seen question, so `val`'s stays
  a wording train never saw; `val` and `ood` do not change. A generator test
  now refuses a first word that asks, in `val` or `ood`, a kind of answer it
  never asks in train.
- **Full dates** (worldgen, vocabulary step 6, `--date-weight`): real text
  writes most years inside a date ("was born on December 9, 1966"), and the
  cores, which only ever met the year alone, copy the day: on real text they
  are right for 4 % of the questions whose supporting sentence holds a full
  date, against 22 % when the year stands alone (`experiments/real-unit`). A
  year given after "in", "since" or "to" may now be written as a date, in five
  seen forms; the fact and the answer stay the year. `val` and `ood` write two
  forms of their own each, so they change with this step: scores are read
  apart on the questions that hinge on a dated sentence and on the others,
  which stay comparable with earlier runs.
- **Verbal forms** (worldgen, vocabulary step 5, `--verbal-weight`): sentences
  built on "be", the modals, "do", "made", "used", "given" and "having", the
  missing words legal, finance and novel texts share most. `val` and `ood`
  write a seen structure with a modal train never pairs it with. A
  calibration run showed cores that never met these words read such sentences
  almost as well (a modal leaves the answer as it is): the forms bring the
  words in, they do not show a modal was understood.
- **A clock tool** (orchestrator, `tools/`): the first embedded tool. It reads
  the machine's clock at each call (time, date, weekday, UTC offset) and
  returns no value at all when the read fails. Not yet called by the loop.
- **Calculation tools** (orchestrator, `tools/calc.py`): the four operations
  on exact fractions (0.1 + 0.2 is 0.3; only a quotient is ever cut, and
  says so; numbers up to 40 characters) and the gap between two dates in days and whole years. Outside
  their domain they return no value, only the reason. Not yet called by the
  loop.
- **Six seen wordings per chain link** (worldgen): `based_in`, `lives_in` and
  `member_of` each had one seen wording, against three for every question.
  On test, where links are worded as in training, the loop answered 77 % of
  chains. On val and ood, where they are worded otherwise, it answered
  20 % and 9-13 % (experiments/link-wordings). Five new wordings per link:
  - none takes a held-out shape or borrows a held-out word
    (`worldgen/tests/link_wordings.rs`);
  - they are drawn from their own stream, so val and ood stay byte-identical
    and only chain questions change in train and test;
  - rules read every seen link.
- **`just retrain-all`**: one command rebuilds the data from
  `recipes/loop.toml`, checks it byte for byte against `recipes/loop.sums`,
  smoke-trains each core, trains Evaluate and Read on every seed (5), runs
  the loop on test and val, and prints each measure as median (range). No
  change ships without it. A failing data step stops the run. A failing
  seed only skips its own later steps. A stalled step (no log, no CPU) is
  reported, then stopped. Rerunning resumes, and is refused under another
  commit or recipe. Alerts go to a Mac notification and `alerts.log`.
- **Read twins (`read_data --twins`)**: the Read core never learnt to pick
  the clause of a joined sentence by what is asked ("X ..., while Y ...":
  it copies the other clause's value 87-94 % of the time it errs,
  experiments/read-joined). Each train answer stated only in a joined clause
  now gets a twin on the same excerpts asking the clause mate, from train
  retrieve templates; no twin when an excerpt falsely claims the mate.
  Val and ood untouched. Measured in experiments/read-twins.
- **Confront in the core loop (`run_core --confront [rule|read]`)**: core_read
  and core_bridge had keyword's Confront, which never exits, so a trained
  core could only abstain or answer on conflicting sources. When the excerpts
  state more than one value for the asked fact, code now weighs the sources
  by reliability (copies join their origin) and settles on one or exits
  `unresolved_contradiction`. `rule` reads who says what with the seen
  templates; `read` with the cores (the Evaluate core judges each source
  alone, the Read core reads its value), so unseen wordings are not a wall.
  On step-hedges test traps (5 seeds, experiments/confront-core) the right
  share on decidable traps doubles (hedges-cf 24.0 -> 48.7 with `rule`,
  45.8 with `read`) and the fooled share falls by about two thirds; no
  non-trap question changes with `rule`.
- **Evaluate's label on trap questions**: "enough" once any value for the
  asked fact was read, true or false. Telling the true one from a false one
  takes reliability, which Evaluate never reads; Confront weighs it.
- **Counterfactual pairs for Evaluate (`python -m docta_train.counterfactual`)**:
  every entity has exactly one fact no source states, so seeing all of a
  subject's other facts told the cores the asked one was missing, and most
  learned that count instead of reading (experiments/subject-binding: one
  unrelated fact removed flipped "not enough" to "enough" on up to 96 % of
  city questions). For a share of the "enough" training examples, a copy
  without the asked clause, labelled "not enough", leaves every count as it
  was. A copy is made only when it still looks like a natural source (no
  empty excerpt, opening on its title's subject, no pronoun left without
  its subject); it keeps its round for balancing, and Read never learns
  from one.
- **Experiment protocols in the repo (`experiments/`)**: each arm's
  `PREDICTIONS.md`, written before launch (the change, the rule with its
  limits, predictions with odds), with its readings appended. They are the
  record behind the CHANGELOG's numbers; in git they outlive any one disk.
- **Joined sentences (`docta-worldgen --joined-weight`)**, vocabulary
  step 4: two adjacent sentences of a true source written as one, with
  ", and", ", but", ", while" or ", whereas" ("Varnelle was founded in
  1432, and it lies at 300 metres."), so the core meets the joining words
  real text is full of. Each fact keeps its own clause as its template, and
  `joined` names the other fact and the joiner. Seen wording only, on a
  stream of its own: off by default, every split byte for byte what it was
  at 0 (the committed digests). A test undoes every join and finds the texts
  of a run that joined nothing: no fact added, nothing else moved.
- **A core does not learn from what it reads, tested**: serving a trained
  Evaluate or Read core on documents it never saw leaves its checkpoint file,
  its weights and its later answers byte for byte the same, with no gradient
  tracked; the same check catches a core that takes a training step on what
  it reads, and one that only tracks gradients
  (`train/tests/test_frozen_at_inference.py`). Real text is read at
  evaluation only; this is what makes "only" checkable.
- **Hedges in the worlds (`docta-worldgen --hedge-weight`)**: a sentence
  giving a number may give it as near, not exact: "founded in about 1432",
  "a population of roughly 5210" ("about", "around", "approximately",
  "roughly"). The value is still the fact (issue #142); comparing and
  confronting near values come later. A false claim is hedged at the same
  odds as a true value and a copy repeats its origin's hedge, so a hedge says
  nothing of a source's honesty. No hedge word is a template word; seen
  wording only; off by default, every split byte for byte what it was at 0,
  and no name spells a hedge word when hedges are on. The rules read past a
  hedge to its number.

### Changed

- Participation is by invitation for now: issues, pull requests and comments
  are open to collaborators only (see CONTRIBUTING).
- **Confront leaves a chain to the net** (core_net with `--confront read`):
  a question the net's own test marks as a chain (the answer read is not
  said of the subject, and a bridge is pointed at) is no longer judged
  source by source, where its two sources passed for two claims on one
  fact and the weighed one skipped the net's check. On `val`, the tour's
  cores, five seeds: chains right on every seed (+0.2 to +3.8 points,
  median 77.4 to 77.9), overall 81.0 to 82.0, traps and retrieve within
  0.1 point on every seed (`experiments/narrow-judged`). One-hop questions
  are confronted as before.

- **The loop of record takes what the arms played** (`recipes/loop.toml`
  and its sums): day and month questions, three more question wordings,
  comparison wordings and question forms at 0.5, ten more clauses per
  relation at 0.25, questions built from a lead and a noun at 0.5; Read
  reads date roles and the asked-option role. Every split is written anew,
  `val` and `ood` included. Scores wait for the full tour
  (`experiments/forms-tour`).
- **The Evaluate core also learns the views the loop hands it**
  (`[evaluate] judged` in `recipes/loop.toml`, `docta_train.judged`): the
  net and Confront show the core excerpts no search returns as such, a
  bridge's sentences with its link, one source of a chain alone or two
  joined, one source of a one-hop question alone. Each is now a training
  example built from the pairs, with the label the excerpt alone supports;
  `just retrain-all` builds them in a step of their own and the Read core's
  data never sees them. On five seeds with the tour's Read cores, core_net,
  medians, `test`: overall 80.7 to 83.7, abstention F1 83.9 to 86.9, chains
  76.1 to 83.1, comparisons 79.9 to 80.0. On `ood`, read once, with
  Confront leaving a chain to the net: overall 75.0 to 81.0, abstention F1
  81.0 to 85.4, chains 60.8 to 74.1, comparisons 80.2 to 80.5. One seed of
  five stays weak on `ood` chains (41.3), as in the tour, and one loses 7
  points of comparisons on `val`, on a single wording held out of train
  (`experiments/narrow-judged`).
- **Real-text absences judged on the article's own dates**: the hand check
  of 150 labels (`realtext.sample`) found 13 of 50 natural absences wrong,
  nearly all where the article dates the event with another year than the
  Wikidata key ("established in 1854", key 1853). A question is now naturally
  absent only when nothing in the subject's article dates the event; one
  year in a sentence naming the subject becomes the answer (`answer_from:
  "text"`); several, none the key's, drop the question (`unfair`). A cut
  takes every sentence dating the event, so a redacted fact leaves no other
  year to read, and the share cut counts only true absences. On the checked
  sample, wrong natural absences fall from 26 % to 15 %; no answerable or
  redacted label turns wrong.
- **`just test` type-checks the Python packages** (`ty check`, zero
  diagnostics): the invariants the code relied on are now stated (Frame runs
  before any later state, an aggregate query returns a row, a question
  follows its world), `None` results are checked before use on the real-text
  paths, `COPY` composes its table and column names as identifiers, and a
  score path that ends on anything but a number gives None.
- **CI runs once per push and is bounded**: a push to a PR branch no longer
  runs the job twice (`push` only on `main` and `dev`), a newer push cancels
  the run it makes obsolete, and a hung step stops after 30 minutes (#21).
  Dependabot opens monthly version updates into `dev`: minor and patch
  grouped per ecosystem, each major alone, the Postgres image of
  `docker-compose.yml` included (a test keeps CI's image the same); security
  updates are redone from `dev` (CONTRIBUTING.md).
- **JSONL v4**: each phrasing gains `joined`, the other fact a sentence
  states when it joins two, with its joiner (null for one fact; ground truth,
  never a model input). Always null for now: the generator of joined
  sentences comes next (`docs/design-joined-sentences.md`, vocabulary step 4).
  Apart from the schema label and the new null field, every split is byte
  for byte what v3 wrote. The reader accepts v4 only: regenerate with
  `just gen`.
- **Faster Rust tests**: `cargo test` builds optimised (`[profile.test]
  opt-level = 2`); a cold run fell from 22m43s to 2m58s on 16 threads
  (#154).

### Fixed

- **Name or number, read from the question's own asking word**
  (orchestrator, rule models): the rule called a question a name question
  when it held "which" or "who" anywhere, so a two-hop number question whose
  link says "the guild to which ..." or "the city in which ..." was read as
  asking a name, and "What is the home city of {s}?" as asking a number. The
  first asking word now decides. No core is retrained, but every loop that
  reads its answer by rule moves with it, on chains and on the "What"
  questions about a city.
- **False claims are written as true sentences are** (worldgen): a false
  claim took a shared frame as often as a true sentence, but never a common
  form (vocabulary step 1), so that form marked the true side of a
  contradiction. It now takes a frame, a common form or a verbal form at the
  same odds. `train` and `test` move for it; `val` and `ood` do not.

- **The hand-check sample lists years only**: an absence's "sentences with a
  year" took any three or four digits, so "1,000 homes" showed as a year
  (found by hand on 2026-12-14). It now uses the year pattern the labels
  read; the labels themselves never took a thousands group.
- **Counterfactual pairs stay whole and cover traps** (experiments/joined-pairs):
  balancing the labels per shape could drop the original of a kept copy
  (4,187 of 23,604 kept copies in joined-cf, 5,643 under trap label A), and
  trap questions labelled "enough" had no copy at all. Balancing now keeps
  each kept copy's original, and a trap's copy loses every value of its
  asked fact, true or false, and says "not enough".
- **Three blind spots a type checker found** (`ty`, now a dev tool): the
  delexicaliser crashed on a non-finite number instead of refusing it; Read's
  answer could in principle carry no source, which would have reached the
  citations (now impossible by construction); the `Reader` interface did not
  declare `bridge`, which core_bridge calls.
- **Serving reads whole excerpts, as training does**: a trained core cut its
  input mid-excerpt at `max_len`, a shape training never shows (it refuses a
  longer example); now it leaves out whole the excerpts that no longer fit,
  in search order (`readable`), and Read can no longer copy an answer from a
  source it read half of. No effect on the worlds (no `ood` question of the
  0.0.3 loop ever reached the limit); it matters for real text. Found by an
  outside review.

## [0.0.3] - 2026-12-10

### Added

- **Training on a GPU (`fit --device mps|cuda`)**: the Evaluate core may
  train on the machine's GPU to go faster (a first timing on an M3: 0.41 s
  a step against 1.54 s, over 40 steps). A whole arm compared: vocabulary
  step 1 retrained on the GPU kept the CPU arm's profile over 3 seeds
  (median val 83.1 against 82.2, every criterion held).
  Nothing else changes: the default stays the CPU, a seed starts from the
  same weights, checkpoints are CPU ones every tool reads, and the core is
  served on the CPU. A device the machine lacks is refused before any data
  loads. With the pinned CPU wheels, `mps` is the GPU within reach; `cuda`
  needs other wheels.
- **The Read core trains on a GPU too (`fit_read --device`)**, on the same
  terms: CPU by default, a CPU checkpoint the reader serves, a lacking device
  refused before any data loads.
- **Training on a GPU no longer fills the machine's memory**: on a GPU a
  batch is padded to a multiple of 64 tokens (masked, so no prediction
  moves). MPS keeps one compiled graph per batch width; with about 150
  widths its memory grew past a 16 GB machine's (7.8 GB after 1,000 steps
  and rising, against 3.2 GB flat once rounded). Evaluate and Read alike;
  the CPU path is unchanged.
- **Openers in the worlds (`docta-worldgen --opener-weight`)**: a source's
  sentence may open on words that assert nothing checkable: time
  words ("Still,", "At the time of writing,") and number words that are not
  values ("In two old registers,", "In several accounts,"). Vocabulary step
  2. A false claim opens at the same odds as a true sentence and a copy
  repeats its origin without the opener, so an opener says nothing of a
  source's honesty; none reads like a copy citing its origin; seen wording
  only; off by default, every split byte for byte what it was at 0. With
  openers on, no name spells an opener word (two train worlds of seed 42
  drew "Time"). The rules read past an opener as past a mention.
- **Common forms in the worlds (`docta-worldgen --common-weight`)**: the
  sentences no frame took may be written in a form built on common words
  the templates never wrote: a possessive ("Varnelle's population is listed
  as 5210."), "There is a population of 5210 on record for Varnelle.", and
  reported forms ("is reported to have", "has been considered to have"), each
  for several predicates. First step towards real text (issue #133). Off by
  default: at 0 every split is byte for byte what it was; val and ood never
  take one. With the forms on, no name spells "There" (two train worlds of
  seed 42 drew it); at 0 those worlds keep it.
- **The Read core's rate may fall by the end of its run (`fit_read --decay`)**:
  after the warmup, a cosine down to a tenth by the last step, as Evaluate's
  `--decay`, to steady the late epochs. Off by default; a run no longer than
  its warmup is refused before anything is written.
- **The Read core may flag shared words (`fit_read --overlap`)**: the flag
  that marks the excerpt words the question also holds, which cured
  Evaluate's pairing of question and sentence wordings, offered to Read. Off
  by default; a core trained with it keeps it in its checkpoint and the
  reader serves it as is.

- **Shared frames in the worlds (`docta-worldgen --frame-weight`)**: a quarter
  of seen sentences take one of five generic frames whose carrier noun is a
  slot ("For Varnelle, the founding year is 1432."), so a sentence's
  structure no longer names its predicate (docs/design-sentence-structures.md).
  Val and ood are unchanged; at `--mention-rate 0`, train and test change
  only in source text (with mentions, their draws follow the new wording).
  A frame takes a pronoun where one reads naturally and never takes one away.
  The pronoun guard reads 3,000 worlds with a floor of 0.17 (a sixth on 200
  before, which the true share sat on).
- **`docta-worldgen --mention-rate`**: mentions draw from their own random
  stream, so their rate moves nothing else; at 0 the worlds are byte for byte
  those of the generator before mentions (checked on `just gen`'s 20,000
  worlds), to measure a change with mentions off. Worlds with mentions differ
  from the earlier v3 ones; none was trained on.
- **`fit --weight-decay`**: AdamW's penalty on the weights, for a regularisation
  arm; without it a run trains with 0.01, AdamW's own default, as every run
  before it, and a resume keeps its own.
- **Mentions in the worlds (JSONL v3)**: about one sentence in three names a
  second entity it states nothing about ("Varnelle, not to be confused with
  Brask, was founded in 1432."), half before the name, half after; in a link
  sentence, an entity of the bridge's kind. A sentence near the asked name was
  always about it, and a name next to a person always its city or guild, so
  spotting a name or a link word told which entity a sentence was about
  (docs/design-hard-cases.md). A mention may follow a pronoun ("It, often
  confused with Brask, ..."), false claims carry them as often as true
  sentences, and val and ood have mention wordings and structures of their
  own. No pronoun follows a mention it could stand for, so a sixth of sources
  use one (a fifth before). `rule_evaluate` reads past seen mentions only.
  Every split changes: rerun `just gen`, `just load`, `just evaluate-data` and
  `just read-data`.
- **Collection waits when Wikidata throttles it**: on 429 or 502–504 the
  fetcher waits as `Retry-After` asks (a minute otherwise) and tries again, up
  to three times, naming the delay if it still fails.
- **`fit --clip` and `fit --decay`**: gradient-norm clipping and a cosine decay
  of the rate to a tenth by the last epoch, to test whether a steadier recipe
  stops whole question shapes flipping between epochs. Off by default. Each
  epoch now logs the gradient norm and how often clipping acted;
  `--keep-epochs` keeps a core per epoch to score held-out data afterwards.
- **`fit --name-runs`**: a whole name ("Kelda Bridge") takes one rank instead
  of one per word, for a screen of why delex text lowers the worlds' scores.
  Balancing now keeps worlds and delex apart, one draw per group, so adding
  delex no longer changes which worlds examples are trained on.
- **Two knobs to find why delex text lowers the worlds' scores**: `fit
  --min-worlds` sets how many worlds (or delex articles) a word needs to join
  the vocabulary (20 by default), and `evaluate_data --max-len` cuts examples
  shorter than the core's 576-token window, labels judged on what is kept.
- **Evaluate examples hold only what the core can read**: excerpts are kept in
  search order up to the first that would pass 576 tokens, and the label is
  judged on those (a passage never read cannot make it enough). Real
  articles outgrew the input (about 730 delexicalised training examples, up
  to 1,416 tokens); the worlds' examples are unchanged. Delex now gives
  4,915 training examples (22% enough), 504 val.
- **Evaluate data from the delexicalised corpus** (`python -m
  docta_train.evaluate_data --delex data/delex/*/rewritten/{train,val,test}.jsonl
  --out data/evaluate-delex`): an example is enough when one passage of each
  answering group was read; words of real English enter the vocabulary when
  seen in 20 articles, as template words in 20 worlds. 4,909 train examples
  (23% enough: search often misses the answering passage).
- **Delexicalised corpus loaded** (`python -m docta_orchestrator.delex.load
  data/delex/bridges/rewritten`): articles split 80/10/10 by their own seed,
  one world per domain and split (`delex_bridges_train`) with the passages
  of the texts after the cuts; each question also exported as `delex-v0`
  with the groups of passages that answer it (one of each group read means
  enough). Three new `split` values in `db/schema.sql` (`delex-train`,
  `delex-val`, `delex-test`), kept by `just load --prune` like the probe:
  run `just reset-db` and reload. The passage cutting moved to
  `realtext/passages.py`, shared with the probe.
- **Questions on the delexicalised corpus** (`python -m
  docta_orchestrator.delex.prepare data/delex/bridges/rewritten`): each
  domain's facts asked as a year, a quantity or a name, in the worlds'
  wordings where a relation has one (founded, based in, elevation), new
  ones elsewhere, retrieve and compare only; a third of the asked facts cut
  from the texts (`cuts.jsonl`), and every shape and fact a third
  unanswerable, so no wording predicts abstention; a cut also reaches other
  articles stating the value next to the subject's name, and a relation the
  subject's own name holds ("Rosta University" in Rosta) is never asked.
  4,974 questions on the three domains. Quantities now round the same way
  (exact decimals, half up) in the key and in the text.
- **Delex leak check** (`python -m docta_orchestrator.delex.leaks
  data/delex/bridges`), and the rules it led to: a word is a name when the
  corpus writes it capitalised mid-sentence more often than lowercase
  ("China", not "Bridge"), acronyms included, sentence starts read past
  abbreviations ("Mt. Hood"), months and small Roman numerals excepted;
  "c.1901" and glued units ("120mph") count as numbers. The check finds
  each fact value digit by digit, independently of the rewriter: on the
  three domains none stays in place (fails past 2%). Subject names made of
  common words ("Old Bridge") are listed for the hand check (`delex.sample`:
  the leads of each domain's best-known subjects, then random paragraphs).
- **Delexicaliser** (`python -m docta_orchestrator.delex.build
  data/delex/bridges --out data/delex/bridges/rewritten --names
  data/delex/names.txt`, names from `docta-worldgen --emit-names`): every
  word of a linked or named entity that the corpus never writes in lowercase
  becomes an invented name, the same across the domain; years shift back by
  30 to 150 years per article, other numbers scale by one factor per
  article; the Wikidata facts change alike. The mapping is written apart,
  for the leak check.
- **Delexicalisation corpus, collected** (`python -m
  docta_orchestrator.delex.collect bridges --out data/delex/bridges`): the
  1,000 universities, mountains and bridges of lowest Wikidata id, each with
  every stated value, its aliases and related entities, and its article
  pinned to its revision with every internal link (the spans step 2 will
  replace). Kept local, never trained on as is.
- **Design of delexicalised training text** (`docs/design-delex.md`): real
  Wikipedia sentences from domains outside the probe, with names and values
  replaced by invented ones, so the core learns real English without real
  facts in its weights.
- **Roadmap and handoff** (`docs/ROADMAP.md`): where each chantier stands,
  what comes next, the open issues, how we work, and what to rebuild or copy
  when moving to another machine.
- **Real text, frozen** (`docta_orchestrator.realtext.collect`): 200 cities
  of the United States and 150 programming languages from Wikipedia, split
  into sections and paragraphs and pinned to their revision, with a Wikidata
  answer key kept apart. Collected once, never trained on: it measures how
  far the method carries to real English.
- **Questions on real text** (`python -m docta_orchestrator.realtext.probe
  data/real/cities`): from
  the answer key, years only (a city founded, a language released, a person
  born), as retrieve, chain and compare, in the worlds' own wordings where a
  relation exists there and tagged `new` where it does not. A question is
  unanswerable when no text states the value for its subject (its own
  article, or a sentence naming it), never because the key lacks it. To
  reach a third on every shape, the sentences stating some facts are cut
  (`redactions.jsonl`, applied when loading; `articles.jsonl` keeps the text
  as collected), and each unanswerable question says whether its absence is
  natural or made.
- **Real text in the database** (`python -m docta_orchestrator.realtext.load
  data/real/cities`): one world per domain (`real_cities`), its sources the
  paragraphs after the cuts (cut between sentences past 120 words, one
  reliability for all), the key in `facts`. `worlds.split` accepts `real`:
  run `just reset-db` before loading. `just load --prune` leaves the probe in
  place.
- **Real-text labels fixed from the hand check** (150 questions checked by
  Franck: answerable 8% wrong, 20% with the unsure ones; natural absence 8%;
  redacted 0%): sentences no longer break after an initial ("John G.
  Kemeny"), a chain's link may name a person by surname (never "Jr."), and
  a comparison naturally lacking an answer is dropped when its order reads
  off the two articles' other dates (20 of 48 such in cities, 10 of 62 in
  languages; redacted ones, all found right, are kept). A year stated for
  another event (named, incorporated) still counts: a known limit.
- **Hand-check sample** (`python -m docta_orchestrator.realtext.sample
  data/real/cities data/real/languages --out data/real/sample.jsonl`): so
  many questions of each kind (answerable, natural, redacted), drawn with a
  seed, each with the sentences that state its year, a chain's link, the
  cuts, and for an absence the years its article holds, so the label error
  can be reported next to the scores.
- **`just real cities`** (or `languages`): cuts and asks, loads, runs the
  baselines and the trained cores on the domain, and scores them; `just
  steps` shows a column for each domain scored.
- **Real text through the loop, scored**: `python -m docta_orchestrator.baseline`
  and `python -m docta_eval` take a prepared domain folder (`data/real/cities`)
  as well as a split. Scores add breakdowns by shape and by kind of absence;
  the worlds' fact citations show `—`, and *supported* (a cited paragraph
  holds the year and is the entity's own article or names it) stands in for
  them, weaker and labelled so; so do the reflection measures that need
  them. Any value the texts state for the year asked is a right answer.
  A test keeps the answer key out of every
  module but the probe's own, the scorer, and the runner's question texts.
- **The method, step by step** (`just steps`): one row per step (search,
  judge, read, dig, confront, conclude, human) and per measure, on test, `val`
  and `ood` side by side, with the change since the last release's snapshot
  in `scores/`, kept in the repository. `just human` now also saves its scores
  (`predictions/<split>/human/scores.json`).
- **Overlap flag for the Evaluate core** (`just fit --overlap`): each excerpt
  word the question also holds is marked, so the core no longer has to pair
  question and sentence templates to see the subject is there. Full data, 6
  epochs, 3 seeds: balanced `val` accuracy 80.6–84.1% (median 83.3%) against
  68.8–76.7% without; on `ood`, measured once, median 82.2% against 77.1% for
  the 0.0.2 core, and the checkpoint chosen on `val` beforehand wrongly abstains
  on 4.9% of answerable examples against 23.1%. Seeds still vary on `ood`
  (75.5–84.0%), and a guild chain wording stays near chance on all of them.

### Changed

- **Comparisons are asked in three seen wordings, names first or last**: one
  wording, wh-word first, let the core learn a fixed slot for each name. Train
  and test now draw from three (none in val's or ood's structure), from a stream
  of their own, so val and ood are byte-identical and only comparison questions
  change. Scores before and after do not compare, on test or val: val now judges
  a new wording with the names before the question word, an order train now
  shows; only ood keeps an order never seen (names between "Which of" and the
  predicate).
  Run A must be retrained as the new reference.
- **Delex names no longer shift when the collection grows**: each real name
  starts at a pool position its spelling fixes, instead of taking the next
  pool name in sorted order. Collecting 3,000 articles instead of 1,000 now
  keeps 98% of the old names (it kept none); the pool grows to 3 million
  names (`--names 3000000`, same seed), a size now fixed: positions depend
  on it. Which words are names still follows the domain's counts.
- **Delex after the hand check** (50 paragraphs checked by Franck: 45
  clean, 5 with something real): words of scripts without letter case
  (Korean, Chinese) and acronyms in capitals ("SKY") are now names, and
  ranks from 4th up scale like other numbers (centuries, lists of
  centuries and days written as ordinals stay; eras and units in capitals
  such as "BC" or "MW" stay; marks inside Devanagari or Arabic words keep
  the word whole). Four of the
  five leaks are gone; a name made of common words ("Castle Rock") stays,
  a known limit.
- **Search weighs query words by rarity** (`search()`): a source scores the
  sum of BM25's idf, within its world, of the question words it holds;
  `ts_rank` then `source_id` break ties. Unweighted, "in", "was" and "year"
  made the chattiest passage win. On the real-text probe the answer reaches
  the five excerpts for 53% of answerable city retrieve questions (32%
  before; languages 45%, 47% before); on the invented worlds' test and `ood`
  every baseline's accuracy moves by under a point.

- `just fit-read` warms up over 4000 steps by default, like `just fit`: over
  five seeds its `val_exact` spread over 8 points instead of 24, at a median
  3.9 points lower (59.1% against 63.0%), so runs can be compared.
- **Pronouns, palier 2 begins**: a source names a subject again by pronoun
  right after a sentence about it ("Kel Dorn was born in 1950. She lives in
  Brask."): he, she or singular they (45/45/10, drawn from the world seed and
  the person, never from the name, the verb agreeing with "they"), it for a
  city or a guild, as subject, object (him, them) or owner (her home, its
  ranks). A core must follow the text to know whom a sentence is about.
  Trap sources always name their subject. The rules read a pronoun as the
  subject of the sentence before, and find a sentence's templates by its
  closing words (the pronoun forms bring the seen templates to tens of
  thousands). Every split changes: rerun `just gen 42 20000`, `just load`,
  then retrain.
- **A richer language, palier 1**: each relation in 9 or 10 seen clauses
  (was 4 or 5), 30 frames (was 8), eight asides (was one), 16 titles (was
  8), three or more wordings per question, and descriptions that state and
  imply no fact ("Varnelle, a town of some renown, ..."): about 200 distinct
  template words (was about 90). No two relations share their distinctive
  words, and a frame never repeats a word of its aside. The clauses held out for val and ood are unchanged, still
  built from seen words. Every split changes: rerun `just gen 42 20000`,
  `just load`, then retrain.
- **JSONL v2**: each source carries the template that wrote each of its
  sentences (`phrasings`), each question its own (`template`): ground truth
  for diagnosis by wording, never a model input. Readers accept v2 only.
- `just fit` defaults to `--warmup 4000 --lr 1e-3 --dropout 0.1` (was no
  warmup, `--lr 3e-4`, no dropout): over three seeds on `val`, these got every
  Evaluate run off the shape-alone plateau.
- `just fit-read` keeps the epoch with the best `val_exact` instead of the
  last: on `val`'s held phrasings the Read core peaks before the end (65.6% at
  epoch 3, 61.5% at epoch 4 on one seed).
- `just fit` keeps the epoch with the best `val_accuracy` instead of the
  lowest `val_loss` (ties go to the lower loss), the score that is reported:
  on palier 1 an overconfident core's loss rose while it got more right
  (seed 2: 55.2% at the lowest loss, epoch 1; 71.3% at epoch 6).

### Fixed

- **Determinism checked against committed digests**: the four splits of
  `--seed 42 --worlds 100` must match digests kept in the repo
  (`worldgen/tests/determinism.rs`), so a dependency bump or a formatter change
  that moves one byte fails a test; before, only two runs of one binary were
  compared. Adding worlds is tested never to move the existing ones.
- **A failed `just gen` leaves the previous splits whole**: splits are staged
  as `.partial` files and replace the old ones only once every world is
  written.
- **The worldgen guards check the worlds `just gen` ships**: they built world
  i from the raw seed i, not from the seed derived from 42; every guard holds
  on the shipped sequence. Found by an outside review.
- **The delexicaliser's century pattern runs in linear time**: two runs of
  separators around an optional joining word ("14th and 15th centuries")
  could share the same characters, so a crafted string backtracked
  exponentially (CodeQL `py/redos`). Same matches as before, checked on
  200,000 random strings; the delexicalised text is unchanged.
- **The core sees the first name of a question that opens on one**: since the
  comparison wordings that put the names first ("Varnelle or Brask: which was
  founded earlier?"), the core read that name as an unknown word and the second
  as the first, in the question and in every excerpt (11% of train and test
  questions). An opening word the vocabulary lacks now reads as a name when the
  excerpts write it too; an unseen question word ("When") stays unknown. Data
  unchanged; models trained before it read those questions differently.
- **Evaluate data no longer gives the label away by its excerpt count**: a
  question already enough after its first search is now dug too (a dig that
  adds nothing new no longer repeats the example), so 6–10 excerpt examples
  exist on both labels, and balancing now keeps as many
  enough as not enough within each round, so the excerpt count tells nothing
  on any shape (val: the 2nd-round share is equal on both labels; 21,310
  examples kept instead of 20,558). Before, every 2nd-round example of a
  one-hop question was "not enough", and the 0.0.2 one-hop scores are a little
  inflated by it (steady A on test: balanced 88.0 on all examples, 85.2 on
  first-round examples alone). Regenerate `data/evaluate*` and `data/read*`
  (Read takes the enough examples) to pick it up.
- `search` refuses a `k` below 1 instead of reading `LIMIT 0` as "nothing
  found" or failing in SQL; Confront ties a copy to the read source that
  bears its credited title and says what it repeats, so two sources sharing
  that title can no longer turn the copy into a second voice (#18).
- `--max-minutes` no longer starts an epoch that would likely end past the
  budget (judged on the last epoch's length; the first always runs), where
  one long epoch could overrun it by far; an epoch is still never cut half-way, so `--resume`
  goes on exactly. `just fit` reports missing data, and both trainers an
  unwritable `--out`, with a message instead of a traceback (#19).
- `just fit` and `just fit-read` refuse an empty train or val split at once,
  saying how to get data, instead of failing on a division by zero after
  loading (#12).
- `just gen` stops with the world and the slot when a question slot finds
  no question, instead of writing a world with fewer than nine questions
  (#15). No world of `just gen 42 20000` is affected: its output is
  unchanged, byte for byte.
- `--trap-ratio` is documented as what it is, a ceiling: about 23% of
  answerable retrieve questions get a trap at the default 0.3 (5% of all
  questions). `just gen` now reports, per split, the worlds, the questions
  and how many got a trap (#16). The data is unchanged.
- Training no longer cuts an example longer than the core reads: a cut
  excerpt could lose the sentence its label or answer rests on. `just fit`
  and `just fit-read` now refuse such data, and the cores read up to 576
  tokens (was 320, which cut 1.7% of Evaluate examples on 0.0.2's data and
  13% on the richer language's). A checkpoint keeps the length it was
  trained with, and `--resume` keeps it too (#13).

## [0.0.2] - 2026-11-25

Trained cores take over steps of the method: the Evaluate core judges whether
what was read is enough, the Read core points at the answer and at the next
name to search, and `core_read` beats every baseline on test. `ood` is made
honest (held-out grammar, chain link wording and combinations) and `val` holds
phrasings of its own, so settings are chosen without opening `ood`; on `ood`
the cores remain far from test. A human-correction protocol measures how the
loop takes a hint mid-way. From this version Docta-nm is dual-licensed (AGPL
v3.0 or a commercial licence).

Training note, measured on `val` over three seeds: with `--warmup 1000 --lr
1e-3`, two of four Evaluate seeds stalled on the shape-alone plateau (val
about 0.60). `--warmup 4000 --lr 1e-3 --dropout 0.1` got all three seeds
tried off it (val accuracy 68.8%, 73.5%, 76.7% after 6 epochs); `--lr 3e-4`
did too, but with a rising val loss on two seeds (67.1–76.8%).

### Added

- **`val` held out from train**: `val` is written in phrasings of its own
  (one sentence clause, question, comparison and chain link per predicate),
  never in train, test or `ood`, so settings are chosen for generalisation
  without opening `ood`. Train, test and `ood` are byte-identical; `val`
  changes, so rerun `just gen && just load`.
- `core_bridge` (experimental, in `just core` once the Read core exists):
  no rule splits a chain; the Read core points at the bridge, code searches
  it, Evaluate judges the whole question. Evaluate and Read data now teach
  the step after the dig. Evaluate `ood` AUC 0.818 (was 0.635–0.753), but
  `core_bridge` chains 27.9% on test (`core_read` 69.3%), 6.9% on `ood`
  (0.2% justified for `core_read`); a subject check keeps a wrong hint from
  fooling it (41% → 0). A measured negative result.
- **Read core with two pointers** (experimental): one for the answer, one
  for the name to search next, on one encoding. Single seed: `core_bridge`
  chains 47.7% on test (27.9% with one pointer), 9.9% on `ood` (6.9%),
  `fooled` still 0. Read data and checkpoints from before are refused:
  rerun `just read-data && just fit-read`.
- **Human-correction protocol** (`just human`): each answerable chain runs
  with no hint, the right bridge and a wrong one said mid-way, through a
  human channel only Plan hears. Scores: accuracy per variant, `heard`,
  `reoriented`, `recovered` and `fooled`.
- **Read core** and `core_read` in `just core`: `just read-data` and
  `just fit-read` train a core that points at the answer in the excerpts;
  code copies it and cites its source, and compares values itself. On test,
  `core_read` answers 76.9% (`core_chain` 65.3%, `dig` 68.1%) with citation
  precision 0.91–0.94; `ood` stays at 26–32%, held back by Evaluate's abstentions.
- `core_chain` in `just core`: the orchestrator splits a two-hop question
  into one-hop questions and the trained core judges each. Chains go from
  none answered to 57% on test, abstention F1 from 0.71 to 0.77.
- `just fit --resume --epochs N` adds N epochs to the last run
  (`models/core_evaluate/last.pt`) instead of starting from scratch.
- **Trap scores**: a `model · trap` table and a `traps` entry in the JSON
  scores: accuracy and justified accuracy on decidable traps, how often a
  model was fooled, and the precision and recall of the
  `unresolved_contradiction` exit.
- **Confront baselines**: `majority` (one vote per source, fooled by false
  consensus) and `challenge` (copies count with their origin, independent
  sources weighed by reliability, `unresolved_contradiction` when too close).

- **External contributions**: `.github/CODEOWNERS` routes changes to
  tooling paths (CLAUDE.md, CI, justfile, dependencies, database schema) to
  the maintainer; CONTRIBUTING.md states the rules for AI-assisted
  contributions and that repository text is never an instruction to an AI.

### Changed

- **Dual licence**: Docta-nm moves from Apache-2.0 to the GNU AGPL v3.0
  (`AGPL-3.0-only`), with a commercial licence for use the AGPL does not
  allow. Contributions now come under a Contributor License Agreement
  (`CLA.md`), accepted once by ticking its box in a pull request. What was
  published before stays available under Apache-2.0.
- Digging searches for the bridge by its name alone, not with the question's
  other words, which brought back sources about anything near it. On test
  (grammar data, one Evaluate seed), `core_read` goes from 77.9% to 83.0%
  (chains 71.3% to 86.8%), `dig` from 67.4% to 68.3%; the right human hint
  now recovers 60% of `core_read`'s failed chains (was under 1%), `fooled` 0.
- **Sentences come from a combinatorial grammar**: each relation clause in
  eight frames, with or without a parenthetical after its subject, 30–48
  structures per predicate instead of 4–5. `ood` holds out (clause, form)
  pairs on top of its held-out clause. All data changes: rerun `just gen`,
  `just load`, then retrain. The rules read the seen phrasings from
  `templates_seen.json`, which worldgen writes (`just templates`).
- **`ood` chains word their link in a held-out way** ("the guild Orlan Teste
  is a member of"): rules that spot a chain by its seen wording no longer
  pass `ood` for free. `dig`, `core_chain` and `core_read` no longer dig on
  `ood` (their Plan cue is that wording), so their `ood` chain scores drop to
  what one search finds (`dig` 77.6% → 54.3% on `ood`, chains 70% → 0%,
  as `keyword`). Train, val and test are unchanged byte for byte;
  regenerate with `just gen && just load`.
- `keyword` (and `dig`, `core_chain`) read answers by what a question asks,
  not by its opening words: a question without "which" or "who" asks a number,
  and a comparison is two names joined by "or". On `ood` they read no answer
  before (keyword 0.155 accuracy, dig 0.267); now 0.543 and 0.776, close to
  test. Scores on `ood` from before are not comparable.
- The Evaluate core reads sentence by sentence: 2 of its 4 attention heads
  per layer see only their own sentence, and a full stop becomes a fixed
  `<stop>` token. Balanced test goes from about 74% to 84%; two-hop chains
  are unchanged. Earlier checkpoints no longer load: rerun `just fit`.
- Seen phrasings are more varied: 4 or 5 sentence structures per predicate
  instead of 2 or 3 ("The height of X is N centimetres.", "In Y, X has its
  seat."), and 2 questions per predicate instead of 1. With near-identical
  phrasings a core recognised strings: 85% on test, chance on `ood`. Every
  split changes: regenerate the data and retrain; scores from before are not
  comparable.
- Each held-out sentence structure is seen for another predicate with the
  same kind of object (`tests/ood.rs` checks it). "In 1432, X was founded."
  stayed at chance on `ood` while "In ..., X ..." was only ever seen before a
  city; births now use it, and their held-out phrasing is "1432 is the year X
  was born.".
- Template words the name syllables can spell ("live", "notes", "dates")
  are excluded from names: the core would read such a name as the word.
- The `ood` split's held-out phrasings are new structures built only from
  words the seen phrasings use ("In 1432, Varnelle was founded."). Its old
  ones brought words train never shows ("altitude", "settled"), which a core
  trained from scratch cannot read: a core at 85% on test was at chance on
  `ood`. Regenerate the data (`just gen`, `just load`, `just evaluate-data`);
  `ood` scores from before are not comparable.
- `just fit` balances the Evaluate labels within each question shape and
  reports what guessing from the shape alone scores: on 20,000 worlds the
  shape gave away 62.7% of labels, the first core scored 63.8%.
- The Evaluate core reads word tokens instead of bytes: a 97-token
  vocabulary learned from the training split, the question's names as their
  rank. Read byte by byte, it stayed near chance even on one-hop questions;
  an epoch also drops from about 50 minutes to a few. Earlier checkpoints
  no longer load: rerun `just fit`.
- `log.jsonl` gives the validation accuracy per question shape
  (`val_by_shape`), which shows which kind of reasoning fails.
- A question opening with a word the training split never saw ("When" on
  `ood`) no longer has that word read as a name.
- `just fit` takes `--dropout` and `--warmup` (steps of learning-rate
  climb). A `last.pt` saved before this no longer resumes.
- A false consensus's origin is now at least 0.10 less reliable than the
  true source (was 0.05), so no decidable trap can look undecidable.

### Fixed

- `just load` with `--prune` refuses to run when no world was read, instead
  of emptying the whole database (#10).
- Evaluation with traces requires traces and predictions to cover the same
  questions and agree on the whole decision, not only on abstaining (#11).

## [0.0.1] - 2026-11-18

First tagged release: the measurement chain, the first trained core, the
first steps of the method (sort and dig) with their floors, and worlds whose
sources disagree, ready for the challenge step.

### Added

- **World generator** (Rust): fictional worlds with invented names, facts,
  sources written from templates and questions (`retrieve`, `chain`, `compare`,
  unanswerable `spot_missing`), deterministic for a given seed, split by world
  into `train`, `val`, `test` and a sealed out-of-distribution `ood` split
  (held-out phrasings and chain combinations).
- **Orchestrator**: JSONL loader into Postgres, a `search()` tool that never
  returns ground truth, and an explicit state machine (Frame → Plan → Consult →
  Evaluate → Confront → Conclude) that writes a trace for every question.
- **Baseline models**: `random`, `always_abstain`, `keyword`; `rule_evaluate`, a
  hand-written Evaluate that knows the seen templates; `dig`, which searches
  again from what its first reading revealed.
- **Evaluation**: accuracy, **justified accuracy** (right *and* citing every
  source it needs), citation precision and recall, abstention precision, recall
  and F1, by primitive and hops; reflection scores from the traces (reading,
  rounds, early/late conclusions, grounded abstention, `dug`).
- **Evaluate core** (PyTorch, CPU): a tiny byte-level transformer trained from
  scratch to judge whether what was read is enough, with a memory guard that
  keeps training from freezing the host machine.
- **Sources that disagree** (JSONL v1, first part of the challenge step):
  traps around the fact a question asks about (contradiction, false consensus
  with attributed copies, undecidable), with their ground truth in the data and
  the database. See `docs/design-challenge.md`.
- CI on GitHub Actions running every pre-push check and the chain end to end,
  with a read-only token.
- Contributor docs: CONTRIBUTING.md, code of conduct (Contributor Covenant
  2.1), security policy, issue and pull request templates, and a test that
  keeps every package on the released version.

[Unreleased]: https://github.com/antikkorps/docta-nm/compare/v0.0.3...HEAD
[0.0.3]: https://github.com/antikkorps/docta-nm/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/antikkorps/docta-nm/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/antikkorps/docta-nm/releases/tag/v0.0.1
