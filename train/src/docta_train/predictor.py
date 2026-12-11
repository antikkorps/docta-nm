"""Loads a trained Evaluate core and answers: is what I read enough?"""

from collections.abc import Iterable
from pathlib import Path

import torch
from docta_orchestrator.search import Hit

from docta_train.model import Config, CoreEvaluate, pad_batch, whole
from docta_train.reading import readable
from docta_train.words import Vocab


class Predictor:
    def __init__(self, checkpoint: Path):
        saved = torch.load(checkpoint, weights_only=True)
        if saved.get("kind", "evaluate") != "evaluate":
            raise ValueError(f"{checkpoint} is not an Evaluate core but a {saved['kind']} one")
        try:
            self.config = Config(**saved["config"])
            self.vocab = Vocab(saved["vocab"], self.config.name_runs)
            self.model = CoreEvaluate(self.config, len(self.vocab.words))
            self.model.load_state_dict(saved["state"])
        except (KeyError, TypeError, ValueError, RuntimeError) as e:
            # Raised as ValueError so run_core reports it instead of a traceback.
            raise ValueError(
                f"{checkpoint} does not match the current core (trained before the "
                "current word tokens?): rerun `just fit`"
            ) from e
        self.model.eval()

    @torch.no_grad()
    def prob_enough(self, question: str, excerpts: Iterable[Hit]) -> float:
        # Whole excerpts, as training read them: a cut one is a shape never seen.
        excerpts = readable(question, excerpts, self.config.max_len)
        batch = pad_batch(whole([self.vocab.encode(question, excerpts)], self.config.max_len))
        return torch.sigmoid(self.model(*batch)).item()
