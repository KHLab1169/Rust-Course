## What and why

<!-- One topic per pull request. Say what changes and why, in a few lines. -->

## What to check

<!-- Point the reviewer at the parts that need judgment. Mechanical moves (renames, generated
files) go in their own commit and can be skimmed. -->

## How it was tested

- [ ] `uv run python -m tools.build` leaves `index.html` unchanged, or the change is intended
- [ ] `uv run python -m tools.check_all` (needs rustc and clippy)
- [ ] `uv run python -m tools.dep_audit index.html rs`
- [ ] `uv run python -m unittest discover -s tests`
- [ ] `uv run ruff format . && uv run ruff check . && npx prettier --check .`
- [ ] Checked in a browser (say which views), if the page changed

Closes #
