# 0005: Lessons are folders of real files, not data inside JSON or Python

**Status:** accepted (issue #7, Python-Course #61 and Rust-Course #28)

## Context

The course began with its content in large JSON files and in Python "spec" files that built test code
as strings. Changes were hard to review, test code couldn't be linted, and a model answer couldn't be
opened in an editor as the file it really is.

## Decision

Every chapter, lesson and exercise is a folder in `lessons/`: Markdown for prose, real `.py` / `.rs`
files for examples, answers and wrong answers, and real test files (`tests.py`, `tests.rs`).
`tools/lessons.py` reads them, and `tools/coursepage.py` merges them into the course for every tool.
[lessons/README.md](../../lessons/README.md) describes the format.

## Alternatives

- **Keep JSON:** one file to load, but unreadable diffs and no editor support.
- **A database or CMS:** good editing, but another system to run and nothing to review in a pull
  request.

## Consequences

- Every change to a lesson is a readable diff; answers and tests are ordinary source files.
- Data worked out from the content (`generated.json`, `derived.json`) is committed and checked in CI.
- `tools/lessons.py` must round-trip the format exactly; `tests/test_lessons.py` checks it.
