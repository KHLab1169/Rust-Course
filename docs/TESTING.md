# Test plan and release checklist

What is checked automatically, what needs a person, and what to go through before each release. The
same file is in both repositories; commands show the Python course's port (8765) and the Rust
course's (8766) where they differ.

## Checked automatically (CI, on every push and pull request)

| Area | Check |
| --- | --- |
| Formatting and lint | Ruff (Python), Prettier (JS, CSS, Markdown, YAML) |
| Build | `index.html` (and `py-worker.js`) match a fresh build of `page/` and `lessons/` |
| Generated data | practice bugs and mutants, `derived.json` and the page are regenerated and must not change |
| Exercises | `tools.check_all`: every model answer passes; every starter, empty answer and planted wrong answer fails |
| Teaching order | `tools.dep_audit`: nothing is used before the lesson that teaches it |
| Run on exercises | output, input, errors and where the button isn't (`run_check.js`, Rust) |
| Local server | `tests/`: progress files, origin and host checks, limits, voice download, stopping old versions, proxies (real servers on free ports) |
| Grader | `tests/test_grader.py` (Python), `tests/test_rust_routes.py` (Rust): built-in names, module changes, honest results, forbid checks, timeouts |
| Hint offers | the next hint after three failed submits (`hint_check.js`) |
| Offline packages | `tools.package` builds from `HEAD`, unpacks, starts and answers |
| Page, Chromium | smoke test (lessons and animations), Run and Submit (`grade_check.js`), saved progress (`progress_check.js`), progress of renumbered exercises (`renumber_check.js`), practice modes keep your code (`practice_check.js`), keyboard-only use (`keyboard_check.js`), Submit time-outs (`submit_check.js`, Python) |
| Page, Firefox and WebKit | the smoke test |
| Flashcards | missed quiz questions come back (`quiz_cards_check.js`) |
| Natural voice | `tools.voice_check` downloads the real files, checks their fingerprints and reads a lesson |
| Overview screens | reviews due, schedule and grades (`screens_check.js`) |
| Security | CodeQL (Python, JavaScript, workflows), weekly and on every pull request |

## Needs a person

These can't run in CI. Check the ones a change touches, and all of them before a release that changes
the offline app or the start scripts.

| Area | How to check | Why it isn't automated |
| --- | --- | --- |
| Windows start | double-click `start-windows.bat` with and without Python installed; stop it (issue #6) | no Windows runner set up |
| macOS start | double-click `start-mac-linux.command`; Gatekeeper prompt; stop it | no Mac runner set up |
| Linux menu entry | `sh install-linux.sh`, start from the menu, "Stop the course", `--remove` | needs a desktop session |
| Real Safari and Firefox | open a lesson, Run, Submit, Listen, export and import progress | CI covers WebKit and Firefox headless, but not every feature |
| The online page | progress sync between two browsers, Ask the TA, Listen with Claude's voice | runs inside Claude, with an account |
| Offline TA | with Ollama running, Ask the TA and TA review answer and name the model | needs a local model |
| Upgrade | start an old package, then the new one from another folder: it stops the old one, and progress carries over | needs two packages |
| Reading | new or changed lessons read well, and their examples match their output | judgement |

Browsers the course is meant to work in: current Chrome, Edge, Firefox and Safari, on Windows 10 and
11, macOS and Linux. Python 3.10 or newer for the offline app (its code uses 3.10 syntax; CI tests 3.14), and Rust stable for
the Rust course.

## Release checklist

1. All pull requests for the release are merged, and CI is green on `main`.
2. Add the release to `CHANGELOG.md` (move the "Unreleased" items under the new version and date).
3. Stop any running copy of the course, then from a clean checkout of `main`:
   `uv run python -m tools.package`, which builds, unpacks, starts and checks the packages.
4. Tag the version and push the tag: `git tag v1.2.0` then `git push origin v1.2.0`. The Release
   workflow builds the packages again and attaches them to the GitHub release.
5. Download a package from the release, unpack it in a new folder, start it, open a lesson and submit
   an answer (and for the Rust course, run an example).
6. Republish the online page from `build/page.html` (written by `uv run python -m tools.build`), served
   there as `index.html`. Don't use the repository's `index.html`: it is the offline copy, and its font
   and code colouring come from `vendor/`, which the online page doesn't have.
   Then open the online page: it should ask for nothing under `vendor/`, and code should be coloured.
7. In the release notes, remind learners to stop a running course before starting the new copy.
