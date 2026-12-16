# Design: the API and its event contract

Status: decided by the maintainer on 2026-12-16 as written below (the five
points at the end, and the clarifying question). Code follows in small PRs.

## Why

The demo page is throwaway; what lasts is the way anything talks to the loop:
a page, `just ask` (#124), the local app (#127), another program, or an agent
tool. They should all use one contract, so that

- a client can be rewritten without touching the loop,
- the engine behind the contract can change (ROADMAP, Rust serving runtime)
  without touching the clients,
- what a person sees is the method at work, step by step, not only the
  answer.

The loop already writes all of it down: `loop.run` returns an outcome and a
trace, one entry per state. The contract is that trace, sent as it happens,
plus the three things a client may do: ask, say something mid-way, stop.

## Principles

1. **The API is the loop's face, nothing more.** An event is a trace entry.
   The API computes nothing and decides nothing the orchestrator does not.
2. **Ground truth never crosses it.** An event carries what `search()`
   returns (`source_id`, `title`, `body`, `reliability`) and what the model
   filled in. The rule of CLAUDE.md applies to the API as to a model input.
3. **Local first.** The server listens on `127.0.0.1` only, like Postgres.
   Nothing leaves the machine; a remote binding is a later, explicit choice.
4. **Independent of the transport.** Messages are defined as JSON objects.
   HTTP, a command line and an agent-tool protocol are thin bindings of the
   same messages.
5. **Versioned like the JSONL.** Every message carries `"api": "v0"`. A
   change of shape is a new version, never a silent edit; a client refuses a
   version it does not know.
6. **Deterministic.** Same question, same sources, same cores, same options:
   the same events, byte for byte. Anything that varies between two runs
   (time, energy) lives in one optional field, `cost`, outside the
   comparison.

## Operations

| Operation | Input | Result |
|---|---|---|
| `collections` | — | the sets of sources that can be asked about |
| `ask` | `collection`, `question`, options | a `run` id, then the run's events |
| `say` | `run`, `text` | accepted or refused; a `human` event follows |
| `stop` | `run` | the run ends with a `done` event, `stopped: true` |
| `events` | `run` | the recorded events of a finished run, for replay |

A collection is today a world (`world_id`); it becomes a set of connected
documents without changing the contract. `ask` takes one option for now,
`max_rounds` (default 3, as in `loop.run`), and `follows`, the run a
clarifying answer replies to.

## Events

Every event has the same envelope:

```json
{"api": "v0", "run": "r_000001", "seq": 3, "state": "consult", "…": "…"}
```

`seq` starts at 1 and has no gap, so a client can tell it missed one. The
rest is the trace entry of that state, unchanged:

| `state` | Fields | From |
|---|---|---|
| `frame` | `question`, `unknowns`, `exit` | `_frame` |
| `plan` | `round`, `queries` | `_plan` |
| `consult` | `queries`, `excerpts` (`source_id`, `title`, `body`) | `_consult` |
| `evaluate` | `enough`, `exit` | `_evaluate` |
| `human` | `round`, `hint` | `_heard` |
| `confront` | `agreements`, `exit` | `_confront` |
| `conclude` | `answer`, `cited`, `confidence`, `dropped_citations` | `_conclude` |
| `done` | `answer`, `cited`, `confidence`, `exit`, `abstained` | the outcome |

`done` is always the last event and is the only one a client needs in order
to show an answer: either an answer with the sources it stands on, or an
exit (`ill_posed_question`, `not_found`, `unresolved_contradiction`). An exit
is an answer of the method, not an error.

Errors are about the exchange, never about the question: unknown collection,
unknown run, a version the server does not speak, a run already finished.
They are returned by the operation and are not events.

## The human channel

Today the hint is given when the run starts and reaches Plan at a fixed
round (`human.py`, used by the evaluation protocol). The contract keeps the
rule and frees the moment:

- `say` may arrive at any time while a run is alive;
- it takes effect at the next Plan, and a `human` event records it there;
- only Plan hears it. It may steer a search; it never supports an answer.
  The orchestrator enforces this, as now.

A run does not wait for a person: it goes on and ends by itself.

## The clarifying question

When Frame finds the request unclear (two cities share the asked name), the
run ends with `ill_posed_question`, and its `done` event carries a `clarify`
field: the question the core asks back, and the choices when there are some.

```json
{"api": "v0", "run": "r_000007", "seq": 2, "state": "done", "abstained": true,
 "exit": "ill_posed_question",
 "clarify": {"question": "Which Charleston?", "choices": ["…", "…"]}}
```

The client shows it; the person answers; the client sends a new `ask` with
`follows: "r_000007"` and the answer. The second run is an ordinary run whose
Frame reads the first question and the answer together. No pause, no state
kept open on the server, and the exchange reads as a dialogue.

The contract is fixed now; the behaviour comes with the clarification work
(ROADMAP, later ideas): Frame must first learn to spot the ambiguity, which
is measured like any other step.

## Bindings

- **Command line**: `just ask <collection> "question"` prints the events as
  they come, then the answer and its sources. The first client, and the
  reference for the others.
- **HTTP**: `POST /v0/runs` (ask), `GET /v0/runs/{run}/events` as
  server-sent events, `POST /v0/runs/{run}/say`, `DELETE /v0/runs/{run}`
  (stop), `GET /v0/collections`. What the demo page uses.
- **Agent tool**: one tool, `ask`, returning the `done` event; the other
  events go out as progress messages. The outside program is a client: it is
  not part of the chain, and the rule against language models in the chain
  is untouched.

## What changes in the code

Little, on purpose:

- `loop.run` hands each trace entry to a callback as it is logged, and still
  returns the outcome and the whole trace. `baseline.predict` and the
  evaluation are unchanged.
- The hint becomes something Plan asks for at each round (a function
  returning what was said since the last round) instead of a fixed value;
  the evaluation protocol keeps its fixed round through that function.
- A new small package holds the messages and the bindings; the orchestrator
  does not import it.

## Conformance

A set of questions from `test` with their recorded events, `cost` removed,
is the contract's test: the server must replay them byte for byte. The same
set is what a different engine will have to reproduce before it replaces
this one.

## Decisions (2026-12-16)

1. **No pause in v0, but the core asks back.** A run never waits; an unclear
   request ends it with a clarifying question (above), and the answer starts
   a new run.
2. **The HTTP server**: the standard library only for v0, no new dependency;
   revisit if the page needs more.
3. **Excerpts in `consult` events**: the full `body`, since the server is
   local; a remote binding would send ids and fetch on demand.
4. **`reliability`**: added to the excerpts. `search()` returns it but the
   trace does not log it today.
5. **`cost`**: milliseconds per state now, energy when #128 lands.
