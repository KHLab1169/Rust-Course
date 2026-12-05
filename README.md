# Rust Course

My self-study Rust course, as a standalone app that runs on my own computer.

- **Track 1** follows [The Rust Programming Language](https://doc.rust-lang.org/book/), all 21 chapters (the online book;
  printed as the 3rd edition by No Starch Press, covering the Rust 2024 edition)
- **Track 2** follows [roadmap.sh/rust](https://roadmap.sh/rust), 12 modules, plus **RS295 Career toolkit**: CI for Rust,
  Rust inside Python with PyO3 and maturin, the testing toolbox (proptest, insta, cargo-fuzz, coverage, cargo-mutants),
  flaky tests, and interview drills; and **RS205 The wider ecosystem**: the roadmap.sh topics the other
  modules only mention (cryptography, actix-web and Rocket, CLI and terminal crates, QUIC, other runtimes and
  Wasmer, games with Bevy, embedded with embedded-hal and rppal, desktop apps with Tauri and gtk-rs)
- **Track 3** is six portfolio projects (load tester, flaky-test detector, intrusion detector, axum API, key-value store, WebAssembly)

142 lessons and 354 exercises with worked examples, hints, solutions and explanations, plus chapter quizzes, midterms, finals and grades.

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
  (1, 3, 7, 14, 30 and 60 days); a wrong answer starts the card again tomorrow.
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
  Ctrl+Enter opens your code in the Rust Playground.
- **Compare with model answer**: side-by-side view once you open the solution or tick the exercise.
- **Quick checks**: "what does this line print?" questions after many worked examples, generated by
  compiling and running each example; the example's output stays hidden until you answer.
- **Checklists** for every exercise, with the usual Rust bar (no warnings, clippy clean, cargo test).
- **Weekly report** on the Progress tab, **search** (Ctrl+K or /), **focus mode** in each lesson,
  and **Grades → Download my answers (.zip)** to keep all your code as `.rs` files.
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
- On first launch, with no `my-progress.json` yet, the app loads `progress.json` (a snapshot from the online version).
- **Grades → Back up your progress** exports or imports a progress file, to move between
  computers, browsers, or this app and the online page.
- To back up progress to GitHub: export, save the file over `progress.json`, commit and push.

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



`python3 source/check_all.py` checks every autograded exercise (the model answer passes, planted wrong answers
fail) and that the page hangs together. `node source/smoke.js` opens the app in a browser and plays the
animations. `python3 source/dep_audit.py index.html rs` checks the order of the course: every example, exercise,
hint and quiz question uses only what its own lesson or an earlier one introduced (add `--map` to see which
lesson introduces each concept). GitHub runs all three on every push (see the Actions tab).

## Source

`source/content/*.yaml` holds every lesson, exercise, solution, quiz and recap.
`source/verify.py` compiles and tests every Rust snippet in them:

    cd source && python3 verify.py content/*.yaml

(needs Rust and PyYAML; snippets that use crates are built with Cargo).

The autograded exercises are in `source/specs/` (practice sets for chapters 1 to 21 and the career module), each
with a model solution, starter code, tests and wrong answers that must fail. `rs_harness.py` checks every one:
the solution passes, each wrong answer fails a test, the starter compiles, and the solution has no Clippy notes.
`rsgrade.py` is the grader the app uses, and `career_rs.py` writes the career module's lessons:

    cd source && python3 rs_harness.py specs/rs_*.py
    python3 career_rs.py                        # writes content/a4.yaml

The expanded lessons (the idea, worked examples 2 and 3, common mistakes, key points) are in
`source/lessons/*.txt`, and the quick check for each new example is in `source/checks/*.txt`.
`deep_build_rs.py` compiles and runs every example for its real output, and `checks_build.py`
attaches the quick checks, failing if a "predict" answer isn't really in the output:

    python3 deep_build_rs.py                        # writes deep.json
    python3 checks_build.py checks deep.json        # adds the quick checks to it

The page itself is the Python Course's engine with Rust content: `build.py` reads that engine
(`course.html`, built with `map_add.py`, `theme_add.py`, `learn_add.py`, `pytest_add.py` and `a11y_add.py`,
copies of which are here), swaps in the Rust grader, editor and colours, and `build_all.sh` then runs
`speed_pub.py` (content as a JSON block, which parses faster) and `vendorize.py` (local fonts) to make
this app's `index.html`. `dltests_rs.js` is the Download tests code for Cargo projects.

## What's different from the online version

- No cloud sync: progress lives in the browser on this computer (use Export/Import).
- Tests run only here: the online page can't compile Rust, so there you use Test in Playground and tick the
  exercise yourself.
- The "Ask the TA" feedback panel needs Claude, so it only appears in the online version.
  Here each lesson shows a *Stuck?* panel with next steps and related lessons instead.

**RS206 Software engineering practice** (module A15): choosing collections by cost, linked structures and ownership,
databases with parameters and transactions, configuration and tracing, shipping with Docker and code review, and a
system design primer.
