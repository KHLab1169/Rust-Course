# 0002: The Python grader runs learner code with `exec`, inside Pyodide in the browser

**Status:** accepted

## Context

An autograder must run code that someone typed; there is no structured format to parse it into
instead. The question is where it runs. The course is used online (the page runs inside Claude) and
offline (a local server), and should grade the same way in both.

## Decision

`page/py/grader.py` runs the learner's code and the hidden tests with `exec`, and it runs inside
[Pyodide](https://pyodide.org) (Python compiled to WebAssembly) in a web worker in the learner's own
browser tab. The page stops the worker if a run takes too long. `exec` on strings is allowed only in
`grader.py` and `tracer.py` (a rule in CLAUDE.md).

The Rust course can't compile in the browser, so it compiles on the learner's own computer through the
offline app (`rsgrade.py`), with time and output limits.

## Alternatives

- **A grading server:** stronger isolation is possible, but it costs money to run, needs accounts and
  network access, and doesn't work offline.
- **Running Python on the local server:** works offline, but runs learner code with the learner's
  full rights outside any sandbox, and not at all online.

## Consequences

- Grading works offline and online with the same code, and costs nothing to run.
- The browser's sandbox applies: learner code can't read the learner's files or other sites' data.
- The worker keeps one Python for a visit, so the grader puts back module changes after each run
  (`_restore_modules`).
- Pyodide lacks some packages (tkinter, requests...): such programs can be graded with stand-ins but
  not run.
- A learner can always cheat their own grade (it runs on their machine); grading is feedback, not an
  exam.
