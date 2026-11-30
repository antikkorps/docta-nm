"""The query service throttles bursts (429) or briefly fails (502): wait as
it asks, try again a few times, and say what it asked if it keeps refusing."""

import io
import json
import urllib.error
from email.message import Message

import pytest
from docta_orchestrator.realtext.fetch import MAX_WAIT, RETRIES, Fetcher, FetchError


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
    assert waits == [120.0] * RETRIES  # no pointless wait after the last try


def test_a_request_the_service_rejects_is_not_retried(tmp_path):
    waits = []
    opener = Answers(refusal(404))
    with pytest.raises(FetchError, match="404"):
        fetcher(tmp_path, opener, waits).json("https://x.org/sparql", {})
    assert opener.calls == 1 and waits == []


@pytest.mark.parametrize("asked", ["Wed, 21 Oct 2026 07:28:00 GMT", "\u00b2", "1.5"])
def test_a_delay_that_is_not_whole_seconds_waits_the_default(tmp_path, asked):
    waits = []
    fetcher(tmp_path, Answers(refusal(503, asked)), waits).json("https://x.org/sparql", {})
    assert waits == [60.0]


def test_a_very_long_delay_is_capped(tmp_path):
    waits = []
    fetcher(tmp_path, Answers(refusal(504, "86400")), waits).json("https://x.org/sparql", {})
    assert waits == [MAX_WAIT]


def test_a_dropped_connection_is_not_retried(tmp_path):
    waits, calls = [], []

    def down(request, timeout):
        calls.append(1)
        raise urllib.error.URLError("down")

    with pytest.raises(FetchError, match="connection failed"):
        fetcher(tmp_path, down, waits).json("https://x.org/sparql", {})
    assert calls == [1] and waits == []
