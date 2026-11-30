"""Polite, cached GETs: one request at a time, a pause between them, a
generic client name, and every answer kept on disk, so a rerun asks nothing
twice and an interrupted collection resumes where it stopped."""

import hashlib
import http.client
import json
import os
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

# Wikimedia asks automated clients to name themselves; the public repository
# is enough, no personal address.
USER_AGENT = "docta-nm-corpus/0.1 (research; https://github.com/antikkorps/docta-nm)"
# The query service throttles bursts (429) and briefly fails under load
# (502-504): it lets a request through again after a wait (seen 2026-11-30: ~15
# queries at one a second, then 429; the same query passed two minutes later).
RETRIES, TRANSIENT, DEFAULT_WAIT = 3, {429, 502, 503, 504}, 60.0
MAX_WAIT = 600.0  # a longer ask means rerun later, not a run frozen for hours


class FetchError(RuntimeError):
    """An answer not worth keeping: rerun later, the cache resumes the rest."""


class Fetcher:
    def __init__(self, cache: Path, pause: float = 1.0, opener=None, sleep=time.sleep):
        self.cache, self.pause, self.sleep = cache, pause, sleep
        self.opener = opener or urllib.request.urlopen
        self.last: float | None = None
        cache.mkdir(parents=True, exist_ok=True)

    def json(self, url: str, params: dict) -> dict:
        full = f"{url}?{urllib.parse.urlencode(sorted(params.items()))}"
        path = self.cache / f"{hashlib.sha256(full.encode()).hexdigest()}.json"
        if path.exists():
            return json.loads(path.read_text(encoding="utf-8"))
        body = self.get(full, url)
        answer = checked(body, url)  # before saving: a broken answer is never cached
        partial = path.with_suffix(".partial")
        partial.write_bytes(body)
        os.replace(partial, path)  # an interrupted write leaves no truncated file
        return answer

    def get(self, full: str, url: str) -> bytes:
        """The body, waiting as the service asks when it refuses for a while."""
        for attempt in range(RETRIES + 1):
            self.wait()
            request = urllib.request.Request(full, headers={"User-Agent": USER_AGENT})
            try:
                with self.opener(request, timeout=120) as response:
                    return response.read()
            except urllib.error.HTTPError as e:
                e.close()
                delay = e.headers.get("Retry-After") if e.headers else None
                if e.code not in TRANSIENT or attempt == RETRIES:
                    said = f", Retry-After {delay}" if delay else ""
                    raise FetchError(f"{url}: refused ({e.code}{said})") from e
                self.sleep(seconds(delay))
            except (http.client.HTTPException, urllib.error.URLError, TimeoutError) as e:
                raise FetchError(f"{url}: connection failed ({e!r})") from e
        raise AssertionError("unreachable: the last attempt returns or raises")

    def wait(self) -> None:
        now = time.monotonic()
        if self.last is not None and now - self.last < self.pause:
            self.sleep(self.pause - (now - self.last))
        self.last = time.monotonic()


def seconds(delay: str | None) -> float:
    """Retry-After in seconds; a date or anything else waits the default."""
    text = (delay or "").strip()
    wait = float(text) if text.isascii() and text.isdigit() else DEFAULT_WAIT
    return min(wait, MAX_WAIT)


def checked(body: bytes, url: str) -> dict:
    """The query service answers 200 and then cuts its JSON when a query runs
    past its time limit; the Wikipedia API answers 200 with an `error` field."""
    try:
        answer = json.loads(body)
    except json.JSONDecodeError as e:
        raise FetchError(f"{url}: answer cut short ({e}); the query likely ran too long") from e
    if "error" in answer:
        raise FetchError(f"{url}: {answer['error']}")
    return answer
