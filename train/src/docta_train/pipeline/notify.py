"""Where retrain-all speaks: a Mac notification, a log, and its database.

Alerts stay on the machine (Franck's choice): a banner on the Mac and a line
in alerts.log, which a remote session can read.
"""

import subprocess
import sys
import time
from pathlib import Path
from typing import LiteralString, cast


class Alerts:
    def __init__(self, log: Path):
        self.log = log

    def __call__(self, message: str) -> None:
        line = f"{time.strftime('%Y-%m-%d %H:%M')} {message}"
        print(line, flush=True)
        self.log.parent.mkdir(parents=True, exist_ok=True)
        with self.log.open("a") as f:
            f.write(line + "\n")
        if sys.platform == "darwin":
            text = message.replace("\\", "\\\\").replace('"', '\\"')
            script = f'display notification "{text}" with title "Docta retrain-all"'
            subprocess.run(["osascript", "-e", script], check=False)


def database(url: str, name: str) -> str:
    """The same server, another database: a run never touches the dev data."""
    return url.rsplit("/", 1)[0] + "/" + name


def reach(url: str) -> str | None:
    """None when the run's database answers; created with the schema if missing."""
    import psycopg
    from psycopg import sql

    server, name = url.rsplit("/", 1)
    try:
        with psycopg.connect(server + "/postgres", autocommit=True) as conn:
            found = conn.execute("select 1 from pg_database where datname = %s", (name,)).fetchone()
            if not found:
                conn.execute(sql.SQL("create database {}").format(sql.Identifier(name)))
        with psycopg.connect(url, autocommit=True) as conn:
            # Checked by its tables, not by the database: a schema that failed
            # half-way is applied again.
            ready = conn.execute("select to_regclass('public.questions')").fetchone()
            if ready is None or ready[0] is None:
                # Our own schema file (a CODEOWNERS path), not outside input.
                conn.execute(cast(LiteralString, Path("db/schema.sql").read_text()))
    except psycopg.Error as e:
        return str(e).splitlines()[0]
    return None
