"""The clock of the machine, read at each call.

An observation, not a computation: the same call gives another value a
minute later, so nothing may keep a reading and state it again as the
present. The values are language-neutral; how an hour is said belongs to the
phrasing, which only copies them.
"""

from collections.abc import Callable
from datetime import datetime, timedelta

from docta_orchestrator.tools.contract import Reading

# Written out: strftime("%A") follows the machine's locale.
WEEKDAYS = ("monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday")


def machine_now() -> datetime:
    return datetime.now().astimezone()


def read_clock(now: Callable[[], datetime] = machine_now) -> Reading:
    try:
        instant = now()
    except OSError:
        return Reading(tool="clock", error="clock unreadable")
    offset = instant.utcoffset()
    if offset is None:
        # A local hour with no zone would be a guess about where the machine is.
        return Reading(tool="clock", error="clock without a time zone")
    return Reading(
        tool="clock",
        values={
            "time": instant.strftime("%H:%M"),
            "date": instant.date().isoformat(),
            "weekday": WEEKDAYS[instant.weekday()],
            "utc_offset": _offset(offset),
        },
    )


def _offset(offset: timedelta) -> str:
    minutes = int(offset.total_seconds()) // 60
    sign = "-" if minutes < 0 else "+"
    hours, rest = divmod(abs(minutes), 60)
    return f"{sign}{hours:02d}:{rest:02d}"
