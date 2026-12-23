# Rust Course

My self-study Rust course, as a standalone app that runs on my own computer.

- **Track 1** follows [The Rust Programming Language](https://doc.rust-lang.org/book/), all 21 chapters (the online book;
  printed as the 3rd edition by No Starch Press, covering the Rust 2024 edition)
- **Track 2** follows [roadmap.sh/rust](https://roadmap.sh/rust), 12 modules (concurrency and async go down to how futures and executors work, with a link-checker mini-project), plus **RS295 Career toolkit**: CI for Rust,
  Rust inside Python with PyO3 and maturin, the testing toolbox (proptest, insta, cargo-fuzz, coverage, cargo-mutants),
  flaky tests, and interview drills; and **RS205 The wider ecosystem**: the roadmap.sh topics the other
  modules only mention (cryptography, actix-web and Rocket, CLI and terminal crates, QUIC, other runtimes and
  Wasmer, games with Bevy, embedded with embedded-hal and rppal, desktop apps with Tauri and gtk-rs)
- **Track 3** is six portfolio projects (load tester, flaky-test detector, intrusion detector, axum API, key-value store, WebAssembly)

151 lessons and 392 exercises with worked examples, hints, solutions and explanations, plus chapter quizzes, midterms, finals and grades.
247 exercises are autograded and 32 have basic checks; [docs/CHECKLIST-ONLY.md](docs/CHECKLIST-ONLY.md) says why the rest use a checklist.

## Features

- **Easy on the eyes** (the Aa Display button): Soft dark (the default), Warm light or Bright, three
  text sizes, and one-lesson-at-a-time focus. Lines are kept to a comfortable reading width, with no glows or gradients.
- **Today** (the first view after the Map): just your next lesson, one reminder and what's due for review.
  **Review** gathers flashcards, lessons to rebuild and the mistakes notebook; **Progress** opens with
  *Where you struggle*, the modules where your quick checks or exercises go wrong most.
- **Find the bug**: most autograded exercises can load a version of the answer with one planted bug.
  Submit it to see which tests fail, then fix it; *Show me the line* helps if you are stuck.
- **Write the tests**: on many exercises, switch the editor to writing tests instead. Your tests must pass on the model answer
  and fail on each hidden buggy version (up to 3); a missed bug shows what it changed. Runs on your computer (start.py), where Rust compiles.
- **Listen**: the 🔊 Listen button in each lesson reads it aloud and highlights each paragraph (pause, skip, speed).
  Online it uses Claude's voice; offline it uses your browser's speech (on Linux that needs speech-dispatcher and a voice).
- **Refactoring exercises** (Refactor: ...): working but long-winded code to clean up while the tests stay green; a last check
  confirms the clean-up.
- **Interview practice** (Review tab): three problems from chapters you've finished, a 45-minute timer, no hints;
  your earlier code comes back afterwards.
- **How a pro would write it**: after you pass an exercise, optional notes on what an experienced developer would
  change (a comprehension, get() with a default, an iterator chain, ? instead of unwrap...). A note only appears once
  its lesson has taught what it suggests, and never contradicts the exercise's model answer.
- **Weekly challenges** (chapters 3 to 16): one bigger graded exercise per chapter that mixes its lessons.
  Today offers the next one once you have finished a chapter.
- **Search** (Ctrl+K) also finds worked examples and error messages (paste `KeyError` or `E0502`).
- **On a phone**, the tabs move to their own scrolling row and buttons get bigger, so reviews work one-handed.
- **Map** (the first tab): a modern dashboard-poster of your progress (stats, a module donut,
  ringed module badges) and a roadmap timeline of every module and lesson, per track. Each box opens that lesson in the
  curriculum and fills in as you complete lessons (next lesson highlighted, reviews due marked).
- **Weekly goal and activity heatmap** on the Map: set how many lessons a week you aim for, see this
  week's days, and 26 weeks of activity with your streak.
- **Flashcards** on the Review tab: the quick checks of finished lessons come back on a spaced schedule
  (1, 3, 7, 14, 30 and 60 days); a wrong answer starts the card again tomorrow. Module quiz questions you miss join them.
- **Mistakes notebook** on the Review tab: exercises you haven't passed yet (with the failing test) and
  quick checks you got wrong, each linking back to the lesson.
- **Autograded practice**: every Track 1 lesson ends with a practice problem written as a specification
  (examples and edge cases), with hidden tests. In this app, **Run tests** compiles your answer with the Rust
  installed on your computer and runs them; failures show what was called, what was expected and what you got.
  A few exercises turn it round: you write the tests, and they must catch planted bugs (mutation testing).
- **Style notes** (not graded) from Clippy and the compiler beside the test results.
- **Points** per module: one per test passed, two per finished exercise without tests, one per quick check.
- **Test in Playground** opens your code with the tests attached, and **Copy tests** gives you the test module
  to paste under your code in your IDE (then `cargo test`). **Download tests** saves the exercise as a ready
  Cargo project (`Cargo.toml`, `src/lib.rs` with your code and the hidden tests, a README): unzip and run `cargo test`.
- **Code editor**: Rust colours, line numbers, auto-indent after `{` and unindent on `}`, Tab / Shift+Tab,
  Ctrl+/ to comment with `//`, adjustable text size, drag the corner to resize, Copy button.
  Ctrl+Enter runs your code (without Rust installed, it opens it in the Rust Playground).
- **Compare with model answer**: side-by-side view once you open the solution or tick the exercise.
- **Quick checks**: "what does this line print?" questions after many worked examples, generated by
  compiling and running each example; the example's output stays hidden until you answer.
- **Checklists** for every exercise, with the usual Rust bar (no warnings, clippy clean, cargo test).
- **Weekly report** on the Progress tab, **search** (Ctrl+K or /), **focus mode** in each lesson,
  and **Options** (the gear at the end of the tabs) **→ Download my answers (.zip)** to keep all your code as `.rs` files.
- **Accessible**: checked with axe-core on every view in light and dark mode, with reduced motion when your
  system asks for it.

## Run it

You need Python 3 installed to start the small local web server (no internet needed after download).

| System | Do this |
|---|---|
| Windows | Double-click `start-windows.bat` |
| macOS / Linux | Double-click `start-mac-linux.command` (or run `python3 start.py`) |

**Linux app menu:** run `sh install-linux.sh` once in this folder. The course then appears in your app menu
with its own icon and starts without a terminal window; its menu also has **Stop the course**
(or run `python3 start.py --stop`). Starting it while it is already running just opens the browser.
`sh install-linux.sh --remove` takes it out of the menu again.

Your browser opens at **http://127.0.0.1:8766**. Keep the small window open while you study.
(The Python Course uses port 8765, so both can run at the same time.)

## Writing and running the code

Autograded exercises can be done right in the page: with Rust installed (see [rustup.rs](https://rustup.rs)),
**Run tests** compiles and tests them locally (the start script prints "Autograding: on"). Only the course page
can ask the start script to compile code; other websites are refused.

For the rest, do the exercises in your own Rust IDE. A handy setup is one Cargo project with one file per
exercise in `src/bin/` (run with `cargo run --bin NAME`) and tests run with `cargo test`.
Each exercise also has an **Open in Rust Playground** button when you are away from your IDE.

Worked examples with a `fn main` also get a **Try it** box here: edit the code and press **Run** to compile and
run it with your Rust, no Playground needed. Examples that need an outside crate (rand, tokio and so on) say so
and explain how to run them with Cargo.

## Progress

- Progress saves in your browser automatically, **and** in `my-progress.json` in this folder
  (the previous copy is kept as `my-progress.bak.json`). When the two differ, the newer one wins, so
  clearing browser data loses nothing, and copying the whole folder carries your progress to another machine.
- **Options → Back up your progress** exports or imports a progress file, to move between
  computers, browsers, or this app and the online page.
- If a `progress.json` export sits in this folder on first launch (no `my-progress.json` yet), the app loads it.
  The repo ignores that file, so your progress stays yours.

### The TA, offline

The online course's TA is Claude, which the offline app can't reach. Instead, the offline app can use a
model running on your own computer through [Ollama](https://ollama.com). When `start.py` finds Ollama,
**Ask the TA** and **TA review** appear and say which model answers; without it they stay hidden.

1. Install Ollama (on Arch-based systems with an AMD GPU: `sudo pacman -S ollama-rocm`; elsewhere see ollama.com),
   and start it (`sudo systemctl enable --now ollama`).
2. Pull a coding model: `ollama pull qwen2.5-coder:14b` (about 9 GB; `qwen2.5-coder:32b` gives better
   feedback if your GPU has 24 GB of memory).
3. Start the course as usual. To choose a model or use Ollama on another machine, set
   `COURSE_TA_MODEL` and `OLLAMA_HOST` before starting, for example
   `COURSE_TA_MODEL=qwen2.5-coder:32b python3 start.py`.

A local model's feedback is useful but less sharp than Claude's; the online course still has the Claude TA.

### A natural voice for Listen, offline

Online, **Listen** reads with Claude's voice. Offline, it uses your browser's voices, which on Linux
come from espeak-ng and sound robotic, or may be missing altogether. For a better one, open the
**Options** view (the gear at the end of the tabs) and press **Get the natural voice**: the course downloads a natural voice once (about
100 MB) and from then on reads with it, entirely on your computer, with nothing to install.

- The voice is Kathleen, from the [Piper](https://github.com/OHF-Voice/piper1-gpl) project's voice
  collection; Piper is made by the Open Home Foundation, the nonprofit behind Home Assistant. It runs
  inside the page through WebAssembly ([ONNX Runtime Web](https://onnxruntime.ai/) and
  [piper-wasm](https://www.npmjs.com/package/@diffusionstudio/piper-wasm)).
- Every downloaded file is checked against a SHA-256 fingerprint written into the course
  (`VoicePack` in `courseapp.py`); a file that doesn't match is refused.
- The files are kept outside the course folder, so they survive installing a newer course, and the
  Python and Rust courses share them: `~/.local/share/course-voice` on Linux,
  `~/Library/Application Support/course-voice` on macOS, `%LOCALAPPDATA%\course-voice` on Windows.
- **Remove the natural voice** in the same panel deletes them again.



## How the course is built

[ARCHITECTURE.md](ARCHITECTURE.md) has a one-page map of how the parts fit together.

The page is built from the files in `page/` by one script, `tools/build.py`, using a
[Jinja2](https://jinja.palletsprojects.com/) template (the same template as the Python course):

| Path | What it holds |
|---|---|
| `page/template.html.j2` | The page skeleton: head, top bar, and where each part goes |
| `page/course.json` | Settings: title, language, which style, app and animation files to load |
| `page/css/*.css` | Styles, one file per area (theme, Rust colours, map, animations, display settings...) |
| `page/js/app/*.js` | The app, one file per part, joined in the order `page/course.json` lists them (each file's first comment says what it holds): `core.js` (course data, helpers, saved progress), the views, study plan, runner, drafts, TA, quizzes, exercise editor, Grades, Options (backup, reset), map, events, saving, code editor, search and exercise extras, `flashcards.js` (flashcards and mistakes), `deep-lessons.js` (expanded lesson text), `calm.js` (Today, Review, Progress, display menu), `pro-rules.js` and `pro.js` (idiom notes), `more.js` (write the tests, listen, interview) |
| `page/js/anim/*.js` | The animation player and the course's animations |
| `page/data/*.json` | The course itself: `content.json` (lessons, examples, quizzes, exercises and their tests), `track1-3.json` (lesson lists), `derived.json` (worked out by `derive.py`) |

`index.html` is build output, committed so the course runs straight after download. Edit `page/`, then
rebuild; CI fails if the committed file doesn't match a fresh build. `rsgrade.py` is the grader `start.py`
uses to compile and test your code with your Rust toolchain.

### Working on it

The tools use [uv](https://docs.astral.sh/uv/) (Python version and packages from `pyproject.toml`)
and npm (Prettier and Playwright from `package.json`); grading needs Rust with Clippy:

    uv sync && npm ci                                 # once: the right Python, Jinja2, Ruff, Prettier, Playwright
    uv run python -m tools.build                      # page/ -> index.html
    uv run python -m tools.check_all                  # every model answer passes, every planted wrong answer fails
    uv run python -m tools.dep_audit index.html rs    # nothing is used before the lesson that teaches it
    node tools/smoke.js 8766 3.2,13.2                 # open the app in a browser and play animations
    uv run python -m unittest discover -s tests       # the local server (courseapp.py) and start.py
    uv run ruff format . && npx prettier --write .    # formatting (CI checks it)
    npx eslint .                                      # JavaScript lint (CI checks it)
    uv run mypy                                       # type check (CI checks it)

Every chapter, lesson and exercise is a folder of real files in `lessons/` (see `lessons/README.md`):
each exercise has its model answer, starter code, tests and wrong answers that must fail
(`uv run python -m tools.rs_harness [exercise ids]` checks the solution passes, each wrong answer fails,
the starter compiles and Clippy has nothing to say). After changing an exercise, refresh the data built
from them, then rebuild:

    uv run python -m tools.content.practice bugs     # Find the bug
    uv run python -m tools.content.practice mutants  # Write the tests
    uv run python -m tools.derive                    # which lesson unlocks each idiom note

GitHub runs the formatting checks, the build check, `check_all`, `dep_audit` and the smoke test on every push.

To make the offline packages learners download (from `HEAD`, so commit first, and with the course stopped):

    uv run python -m tools.package                    # build/packages/<Course>-<YYYY-MM-DD-HHMM>.tar.gz and .zip

It unpacks the result, starts it and checks it answers before it reports success. Pushing a version tag
(`git tag v1.2.0 && git push origin v1.2.0`) builds the same packages in GitHub Actions and attaches them
to that tag's release.

## What's different from the online version

- No cloud sync: progress lives in the browser on this computer (use Export/Import).
- Tests run only here: the online page can't compile Rust, so there you use Test in Playground and tick the
  exercise yourself.
- The "Ask the TA" feedback panel needs Claude, so it only appears in the online version.
  Here each lesson shows a *Stuck?* panel with next steps and related lessons instead.

**RS206 Software engineering practice** (module A15): choosing collections by cost, linked structures and ownership,
databases with parameters and transactions, configuration and tracing, shipping with Docker and code review, and a
system design primer.

## Copyright

© 2026 Kevon Romain. All rights reserved. The repository is public so the course and its code can be
read and reviewed; no license is granted to copy, modify or redistribute them.
