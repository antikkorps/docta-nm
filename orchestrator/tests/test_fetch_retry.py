"""The query service throttles bursts (429) or briefly fails (502): wait as
it asks, try again a few times, and say what it asked if it keeps refusing."""

import io
import json
import urllib.error
from email.message import Message

import pytest
from docta_orchestrator.realtext.fetch import RETRIES, Fetcher, FetchError


def refusal(code, retry_after=None):
    headers = Message()
    if retry_after is not None:
        headers["Retry-After"] = retry_after
    return urllib.error.HTTPError("https://x.org/sparql", code, "no", headers, None)


class Answers:
    """Raises the given refusals in turn, then answers."""

    def __init__(self, *refusals):
        self.refusals, self.calls = list(refusals), 0

    def __call__(self, request, timeout):
        self.calls += 1
        if self.refusals:
            raise self.refusals.pop(0)
        return io.BytesIO(json.dumps({"ok": 1}).encode())


def fetcher(tmp_path, opener, waits):
    return Fetcher(tmp_path, pause=0, opener=opener, sleep=waits.append)


def test_a_throttled_request_waits_as_asked_then_succeeds(tmp_path):
    waits = []
    opener = Answers(refusal(429, "30"))
    assert fetcher(tmp_path, opener, waits).json("https://x.org/sparql", {}) == {"ok": 1}
    assert waits == [30.0] and opener.calls == 2


def test_a_bad_gateway_without_a_delay_waits_a_minute(tmp_path):
    waits = []
    fetcher(tmp_path, Answers(refusal(502)), waits).json("https://x.org/sparql", {})
    assert waits == [60.0]


def test_a_service_that_keeps_refusing_ends_in_an_error_naming_its_delay(tmp_path):
    waits = []
    opener = Answers(*[refusal(429, "120")] * (RETRIES + 1))
    with pytest.raises(FetchError, match="429.*Retry-After 120"):
        fetcher(tmp_path, opener, waits).json("https://x.org/sparql", {})
    assert opener.calls == RETRIES + 1 and list(tmp_path.iterdir()) == []


def test_a_request_the_service_rejects_is_not_retried(tmp_path):
    waits = []
    opener = Answers(refusal(404))
    with pytest.raises(FetchError, match="404"):
        fetcher(tmp_path, opener, waits).json("https://x.org/sparql", {})
    assert opener.calls == 1 and waits == []
