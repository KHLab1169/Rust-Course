# 0001: The offline app's server uses only Python's standard library

**Status:** accepted

## Context

Learners start the offline course by double-clicking a start script. Many are beginners who have just
installed Python (or, for the Rust course, have it from their system) and don't know pip or virtual
environments yet. The server's job is small: serve a folder, save a progress file, pass requests to
a local model and download a voice.

## Decision

`courseapp.py` and `start.py` import only the standard library (`http.server`, `json`, `urllib`,
`argparse`...). Options are read with `argparse`. This is a rule in CLAUDE.md.

## Alternatives

- **A web framework** (Flask, FastAPI): nicer routing, but the learner would have to install it, and a
  failed install is the first thing they would see.
- **A bundled executable** (PyInstaller): no Python needed, but a large binary per system, harder to
  inspect, and often flagged by antivirus software.

## Consequences

- Nothing to install; the course runs wherever Python 3 does.
- Routing, request limits, origin checks and threading are written by hand, so they are tested with
  real servers in `tests/test_courseapp.py`.
- The server must keep working with files and servers from the previous version, because learners
  upgrade while an old copy runs.
