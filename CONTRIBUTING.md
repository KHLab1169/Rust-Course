# Working on this repository

The course is a web app (`page/`) built into one page by Python tools (`tools/`); exercises are graded by
`rsgrade.py` with rustc. The README's
"How the course is built" section describes the layout.

## Set up once

    uv sync && npm ci

uv installs the right Python and the Python tools; npm installs Prettier and Playwright. The exercise
checks also need Rust with Clippy (https://rustup.rs).

## How changes are made

- Every change goes through a pull request; `main` is protected and needs the checks to pass.
- One topic per pull request, kept small enough to review properly. Split a large change into
  several pull requests, or at least several commits.
- Keep mechanical changes (moving files, regenerating data) in their own commit, separate from logic
  changes, so a reviewer can skim one and read the other closely.
- Fill in the pull request template: what to check, and how it was tested.
- Commit messages: a short summary line in plain words, a blank line, then why the change was made.

## Before opening a pull request

    uv run python -m tools.build                     # rebuild index.html; commit it
    uv run python -m tools.check_all                 # model answers pass, wrong answers fail (rustc)
    uv run python -m tools.dep_audit index.html rs   # nothing used before the lesson that teaches it
    uv run python -m unittest discover -s tests      # the local server and start.py
    uv run ruff format . && uv run ruff check . && npx prettier --write .

GitHub runs the same checks, plus a browser smoke test, on every pull request.

## Reporting problems

Use the issue templates for bugs and lesson feedback. Security problems: see SECURITY.md.
