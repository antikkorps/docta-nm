"""Real articles as sources: each paragraph cut into passages a search
returns, short enough for the cores to read five of them with the question.
Shared by the real-text probe and the delexicalised corpus, which may
import this module but not the probe's loader."""

from docta_orchestrator.realtext.stated import sentences

# Wikipedia gives no reliability signal: one value for all, said in the
# scores, so Confront weighs independent paragraphs by count alone.
RELIABILITY = 0.7
# The Read core reads 576 tokens, question and five excerpts included.
WORDS = 120


def chunks(paragraph: str, limit: int = WORDS) -> list[str]:
    """The paragraph in pieces of at most `limit` words, cut between
    sentences only: one sentence over the limit stays whole."""
    out: list[list[str]] = [[]]
    for sentence in sentences(paragraph):
        if out[-1] and len(" ".join([*out[-1], sentence]).split()) > limit:
            out.append([])
        out[-1].append(sentence)
    return [" ".join(part) for part in out if part and " ".join(part).strip()]


def sources(articles: list[dict]) -> list[dict]:
    out = []
    for a in articles:
        n = 0
        for section in a["sections"]:
            for paragraph in section["paragraphs"]:
                for text in chunks(paragraph):
                    title = " — ".join(section["path"])
                    out.append({"source_id": f"{a['qid']}:{n}", "title": title,
                                "reliability": RELIABILITY, "text": text, "facts": [],
                                "false_claims": [], "copy_of": None})  # fmt: skip
                    n += 1
    return out
