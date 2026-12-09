"""On a GPU a batch is padded to a multiple of WIDTH_STEP (issue #123): MPS
keeps one compiled graph per batch width, and with ~150 widths its memory
grew past the machine's (7.8 GB after 1,000 steps and rising, against 3.2 GB
flat with widths rounded to 64). On the CPU nothing changes."""

import torch
from docta_train.model import CoreEvaluate, pad_batch
from docta_train.reader import CoreRead
from docta_train.training import WIDTH_STEP, placed
from test_device import GPU, needs_gpu
from test_fit import TINY
from test_model import VOCAB


def test_rounding_pads_to_the_next_step_and_masks_the_extra():
    ids, mask = pad_batch([[1, 5, 6], [1, 7]], step=4, cap=16)
    assert ids.tolist() == [[1, 5, 6, 0], [1, 7, 0, 0]]
    assert mask.tolist() == [[False, False, False, True], [False, False, True, True]]


def test_rounding_never_passes_the_longest_the_core_reads():
    ids, _ = pad_batch([[1] * 13], step=8, cap=14)
    assert ids.shape == (1, 14)
    ids, _ = pad_batch([[1] * 14], step=8, cap=14)
    assert ids.shape == (1, 14)


def test_by_default_a_batch_is_as_wide_as_its_longest_sequence():
    assert pad_batch([[1, 5, 6], [1, 7]])[0].shape == (2, 3)


def test_the_extra_padding_changes_no_prediction():
    torch.manual_seed(0)
    model = CoreEvaluate(TINY, VOCAB).eval()
    batch = [[1, 5, 6], [1, 7, 8, 9, 10]]
    with torch.no_grad():
        tight, wide = model(*pad_batch(batch)), model(*pad_batch(batch, step=64, cap=96))
    assert torch.allclose(tight, wide, atol=1e-5)


@needs_gpu
def test_on_the_gpu_a_batch_is_rounded_up_to_the_step():
    model = CoreEvaluate(TINY, VOCAB).to(GPU)
    ids, _ = placed(model, [[1, 5, 6], [1, 7]])
    assert ids.shape[1] == min(WIDTH_STEP, TINY.max_len)


@needs_gpu
def test_a_read_batch_on_the_gpu_is_rounded_too():
    from docta_train.fit_read import scored

    model = CoreRead(TINY, VOCAB).to(GPU)
    scores, target, allowed = scored(model, [([1, 5, 6], [1], False), ([1, 7], [1], True)])
    assert scores.shape[1] == target.shape[1] == allowed.shape[1] == min(WIDTH_STEP, TINY.max_len)


def test_the_step_is_a_power_of_two_under_the_longest_input():
    from docta_train.model import MAX_LEN

    assert WIDTH_STEP & (WIDTH_STEP - 1) == 0 and WIDTH_STEP < MAX_LEN
