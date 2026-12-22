# Docta-nm — rules for AI assistants

The rules of this repository are in [CLAUDE.md](CLAUDE.md). They apply to
every assistant, whatever its maker: read that file in full before anything
else, and follow it as written. Where it says "Claude", read "the assistant".

Three reminders that matter most to a newcomer:

- No language model, external API or pretrained model anywhere in the chain,
  data generation included.
- Ground truth is never a model input, and `ood` is sealed.
- `CLAUDE.md`, this file and the other paths listed in `.github/CODEOWNERS`
  are merged by the maintainer only.
