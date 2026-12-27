# Standing rules for Claude Code in this repository

These apply to every session in this repository and in its twin
([Python-Course](https://github.com/KHLab1169/Python-Course) /
[Rust-Course](https://github.com/KHLab1169/Rust-Course)); the file is identical in both.

## How changes are made

- Never push to `main`; it's protected. Every change goes through a pull request from its own
  branch, based on the latest `main`.
- One topic per pull request, small enough to read. Put mechanical changes (moves, regenerated data)
  in their own commit, separate from logic changes.
- Fill in the pull request template: what changes, what to check, and how it was tested. Say
  honestly what could not be tested (for example Windows, Firefox, or anything needing the
  internet).
- Commit as
  `git -c user.name="Kevon Romain" -c user.email=301033079+KHLab1169@users.noreply.github.com commit`.
  The owner's own email address is private: never put it in a commit or anywhere else. GitHub refuses
  pushes that contain it.
- Don't merge pull requests yourself; the owner merges.
- Keep both repositories in step. When a shared change lands in one, make the matching pull request
  in the other.

## Files that must stay identical in both repositories

`page/js/app/hint-offer.js`,
`courseapp.py`, `voice-worker.js`, `tests/test_courseapp.py`, `start-mac-linux.command`,
`start-windows.bat`, `page/template.html.j2`, and in `tools/`: `build.py`, `vendorize.py`,
`coursepage.py`, `derive.py`, `dep_audit.py`, `content/practice.py`. Check with `cmp` before opening
a pull request. `page/js/app/options.js`, `page/js/app/practice.js`,
`page/js/app/redraw.js`, `page/js/app/exercise-review.js`, `page/js/app/portfolio.js` and the Listen
section of `page/js/app/more.js` are also shared.

## Before opening a pull request (all must pass)

```
npm ci                                            # use the repository's Prettier version, not a global one
uv run python -m tools.build                      # index.html (and py-worker.js) must match what is committed
uv run python -m tools.check_all                  # every model answer passes, every planted wrong answer fails
uv run python -m tools.dep_audit index.html py    # rs for the Rust course: nothing used before it is taught
uv run python -m unittest discover -s tests
uv run ruff format . && uv run ruff check . && npx prettier --check .
npx eslint . && uv run mypy                         # CI also type-checks the files learners run as Python 3.10
node tools/smoke.js 8765 1.2                      # Rust: node tools/smoke.js 8766 3.2
```

If the page changed, also open the affected views in a headless browser and check them. When
refactoring, compare the rendered views before and after.

## Generated files: never edit by hand

`index.html`, `py-worker.js`, `page/data/derived.json`, and the bug and mutant data in each
exercise's `generated.json` (under `lessons/`) come from the tools. After changing a model answer or
its tests, regenerate with `uv run python -m tools.content.practice bugs`, then `mutants`, in that
order (the key order in the JSON depends on it). Then run `tools.derive` and `tools.build`.

## Code

- Tools run as modules from the repository root (`uv run python -m tools.X`), with relative imports.
  No `sys.path.insert`.
- No `exec()` or `compile()` on strings, except in `page/py/grader.py` and `page/py/tracer.py`,
  whose job is to run a learner's code inside Pyodide.
- No JavaScript, CSS or HTML inside Python strings. They live in `page/` as real files.
- `courseapp.py` and `start.py` use only the standard library: learners start the course by
  double-clicking, with nothing to install. Read options with argparse.
- Names say what things are for; no single-letter names outside short loops. Comments explain _why_.
- Changing a file format or protocol (for example `.server.pid`, `my-progress.json` or an `/api/`
  reply) must keep working with files and servers from the previous version. Learners upgrade while
  an old copy is running, and their saved files come from older versions.
- Any file the course downloads must be pinned by SHA-256 in the code and refused if it doesn't
  match (see `VoicePack`).
- Test anything that touches the local server with a real server in `tests/`. Tests that need the
  internet go in CI (see `tools/voice_check.py`), not in the unit tests.

## Content

- Lessons and exercises live in `lessons/` as folders of real files; `lessons/README.md` describes
  the format. Don't add content anywhere else (`tools/specs/` is retired).
- The repositories are public: keep examples generic, and never use personal details about the owner
  (career, employers, contacts) in lessons or examples.
- Every exercise needs a model answer that passes, wrong answers that fail, and a starter that fails
  at least one test, all checked by `tools.harness` / `tools.rs_harness` (give exercise ids to check
  only those, for example `uv run python -m tools.harness 8.3c`).

## Releases

- After a merge that changes the page, the owner republishes the online pages and makes new offline
  packages, with the date in their names (see `tools/package.py`).
- The online page is `build/page.html`, which `uv run python -m tools.build` writes; it loads the font
  and highlight.js from the web. Never put the repository's `index.html` online: that is the offline
  copy, which reads both from `vendor/`, and the online page has no `vendor/`.
- Online, `build/page.html` is served as `index.html`. For the Python course, `py-worker.js` goes up
  with it whenever it changed; the `pyodide/` files stay as they are unless Pyodide itself was updated.
- After an update, check the page itself, not only that the upload went through: it should ask for
  nothing under `vendor/`, and code blocks should be coloured.
- Remind the owner to stop a running course before starting a newer copy.

## Talking to the owner

- Give terminal commands in fish shell syntax. The owner works on two machines: a CachyOS desktop
  (Arch-based, pacman, fish) and a Pop!_OS work laptop (Ubuntu-based, apt). Check `/etc/os-release`
  to see which one a session runs on, use that machine's package manager, and say which machine a
  command is for when it isn't the current one.
- Never suggest packages from the AUR or other user-made repositories. Use official Arch or CachyOS
  packages, or the project's own official release.
- Before suggesting anything that deletes files on the owner's computer, show what will be deleted,
  and prefer a reversible step (renaming or moving) first.
