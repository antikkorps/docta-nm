"""A core does not learn from what it reads: serving leaves its checkpoint,
its weights and its later answers exactly as they were. Real text is read at
evaluation only; this is what makes "only" true, and the last test shows the
check would catch a core that did learn."""

import hashlib

import torch
from docta_orchestrator.search import Hit
from docta_train.fit import fit
from docta_train.fit_read import fit_read
from docta_train.model import pad_batch
from docta_train.predictor import Predictor
from docta_train.reader import ReadPredictor
from test_fit import TINY
from test_fit import examples as evaluate_examples
from test_fit_read import BRASK, NOISE
from test_fit_read import examples as read_examples

Q = "When was Brask founded?"
# Documents the cores never trained on, one stating a value they did see.
OTHER = [
    Hit("r1", "Article 33", "The controller shall notify it within 96 hours.", 1.0),
    Hit("r2", "Notes", "Brask was founded in 1999, and later moved.", 0.5),
]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def weights(model):
    return {k: v.detach().clone() for k, v in model.state_dict().items()}


def assert_frozen(path, model, answer, read):
    """Serve the core on other documents many times: nothing it holds moves."""
    before = sha(path), weights(model), answer()
    # .grad stays None after a forward pass with gradients on: only a hook
    # sees whether serving built a graph at all.
    tracked = []
    hook = model.register_forward_hook(lambda m, i, o: tracked.append(torch.is_grad_enabled()))
    for _ in range(20):
        read()
    hook.remove()
    after = sha(path), weights(model), answer()
    assert after[0] == before[0], "the checkpoint file changed"
    assert after[1].keys() == before[1].keys()
    assert all(torch.equal(after[1][k], before[1][k]) for k in before[1]), "weights changed"
    assert after[2] == before[2], "an answer changed after reading other documents"
    assert all(p.grad is None for p in model.parameters()), "gradients were computed"
    assert tracked and not any(tracked), "gradients were tracked"


def evaluate_core(tmp_path):
    fit(evaluate_examples("train", 32), evaluate_examples("val", 8), tmp_path, TINY,
        epochs=1, batch=16, lr=3e-3, seed=0)  # fmt: skip
    return Predictor(tmp_path / "model.pt")


def read_core(tmp_path):
    fit_read(read_examples("train", 32), read_examples("val", 8), tmp_path, TINY,
             epochs=1, batch=16, lr=3e-3, seed=0)  # fmt: skip
    return ReadPredictor(tmp_path / "model.pt")


def test_the_evaluate_core_is_frozen_while_it_serves(tmp_path):
    core = evaluate_core(tmp_path)
    assert_frozen(tmp_path / "model.pt", core.model,
                  lambda: core.prob_enough(Q, [BRASK]),
                  lambda: core.prob_enough(Q, OTHER))  # fmt: skip


def test_the_read_core_is_frozen_while_it_serves(tmp_path):
    reader = read_core(tmp_path)
    assert_frozen(tmp_path / "model.pt", reader.model,
                  lambda: reader.read(Q, [NOISE, BRASK]),
                  lambda: reader.read(Q, OTHER))  # fmt: skip


def test_the_check_catches_a_core_that_learns_from_what_it_reads(tmp_path):
    core = evaluate_core(tmp_path)
    optimiser = torch.optim.SGD(core.model.parameters(), lr=0.5)

    def learn_while_reading():
        # What serving must never do: a training step on the text read.
        core.model.train()
        with torch.enable_grad():
            batch = core.vocab.encode(Q, OTHER)[: core.config.max_len]
            logit = core.model(*pad_batch([batch]))
            logit.sum().backward()
        optimiser.step()
        core.model.eval()

    try:
        assert_frozen(tmp_path / "model.pt", core.model,
                      lambda: core.prob_enough(Q, [BRASK]), learn_while_reading)  # fmt: skip
    except AssertionError as e:
        assert "weights changed" in str(e)
    else:
        raise AssertionError("a core that learns while reading passed the check")


def test_the_check_catches_a_core_that_tracks_gradients_while_it_reads(tmp_path):
    core = evaluate_core(tmp_path)

    def read_with_gradients_on():
        # Weights untouched, yet serving builds a graph: a step away from learning.
        with torch.enable_grad():
            core.model(*pad_batch([core.vocab.encode(Q, OTHER)[: core.config.max_len]]))

    try:
        assert_frozen(tmp_path / "model.pt", core.model,
                      lambda: core.prob_enough(Q, [BRASK]), read_with_gradients_on)  # fmt: skip
    except AssertionError as e:
        assert "gradients were tracked" in str(e)
    else:
        raise AssertionError("a core that tracks gradients while reading passed the check")
