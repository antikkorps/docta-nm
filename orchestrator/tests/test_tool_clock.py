"""The clock tool: exact values, read at each call, none when it fails."""

import json
from datetime import datetime, timedelta, timezone

from docta_orchestrator.tools.clock import read_clock

PARIS_WINTER = timezone(timedelta(hours=1))
FRIDAY_MORNING = datetime(2026, 12, 18, 9, 4, 59, tzinfo=PARIS_WINTER)


def test_reads_time_date_weekday_and_offset():
    reading = read_clock(lambda: FRIDAY_MORNING)
    assert reading.tool == "clock"
    assert reading.error is None
    assert reading.values == {
        "time": "09:04",
        "date": "2026-12-18",
        "weekday": "friday",
        "utc_offset": "+01:00",
    }


def test_each_call_reads_the_clock_again():
    instants = iter([FRIDAY_MORNING, FRIDAY_MORNING + timedelta(minutes=7)])
    first = read_clock(lambda: next(instants))
    second = read_clock(lambda: next(instants))
    assert (first.values["time"], second.values["time"]) == ("09:04", "09:11")


def test_a_clock_that_cannot_be_read_gives_no_value():
    def broken() -> datetime:
        raise OSError("no clock")

    reading = read_clock(broken)
    assert reading.values == {}
    assert reading.error == "clock unreadable"


def test_a_naive_instant_is_refused_rather_than_guessed():
    reading = read_clock(lambda: datetime(2026, 12, 18, 9, 4))
    assert reading.values == {}
    assert reading.error == "clock without a time zone"


def test_negative_and_half_hour_offsets():
    newfoundland = timezone(-timedelta(hours=3, minutes=30))
    reading = read_clock(lambda: datetime(2026, 7, 1, 23, 59, tzinfo=newfoundland))
    assert reading.values["utc_offset"] == "-03:30"
    assert reading.values["weekday"] == "wednesday"


def test_the_default_clock_is_the_machine_s():
    before = datetime.now().astimezone().replace(second=0, microsecond=0)
    reading = read_clock()
    after = datetime.now().astimezone()
    read = datetime.fromisoformat(
        f"{reading.values['date']}T{reading.values['time']}{reading.values['utc_offset']}"
    )
    assert before <= read <= after


def test_the_trace_entry_is_plain_data():
    entry = read_clock(lambda: FRIDAY_MORNING).to_trace()
    assert json.loads(json.dumps(entry)) == entry
    assert entry["tool"] == "clock" and entry["values"]["time"] == "09:04"
