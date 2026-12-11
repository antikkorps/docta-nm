# Experiment protocols

One folder per arm (a training run or a measure of the loop), each holding
its `PREDICTIONS.md`. That file is written **before launch**, with:
- what runs and the one change against a reference;
- the rule a result must meet, with its limits in numbers;
- my predictions, each with odds.

Each protocol is committed and pushed to the `protocols` branch before its
run starts: the commit's timestamp on GitHub shows the rules came before
the results. One PR a day brings that branch's protocols and readings into
`dev`.

Readings are appended after the run. They report the rule's verdict, which
predictions were right, and any diagnosis. Nothing above a reading is edited
once the run has started. A correction is added as a dated note.

The rules of the method are in `docs/ROADMAP.md` ("How we work"):
- diagnose before tuning;
- one change per arm;
- `ood` read once;
- three seeds at least before a claim (more when a verdict sits near a
  limit);
- since 2026-12-11, the whole loop measured on a grid of Evaluate seeds by
  Read seeds rather than on paired seeds.

These files are the scientific record behind the CHANGELOG's numbers. They
are kept in git so that the record outlives any one disk. The checkpoints
themselves are not in git: they are re-trainable, the released ones go with
their GitHub Release, and the rest is copied to a second machine.
