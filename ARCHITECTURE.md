# Architecture

A one-page map of how the course is made and how it runs. It is the same file in both repositories
([Python-Course](https://github.com/KHLab1169/Python-Course) and
[Rust-Course](https://github.com/KHLab1169/Rust-Course)); where they differ, it says so.

The short version: the course is a **web app** (one HTML page, written in plain JavaScript) that
teaches a language. Python appears in three roles: as the subject of the Python course, as the
build and checking tools for both courses, and as the small local server of the offline app.

```mermaid
flowchart LR
  subgraph source ["What people edit"]
    lessons["lessons/<br/>chapters, lessons, exercises<br/>(Markdown, .py / .rs, tests)"]
    page["page/<br/>template, CSS, JS, data"]
  end
  subgraph tools ["tools/ (Python)"]
    practice["content/practice.py<br/>bugs and mutants"]
    derive["derive.py"]
    build["build.py"]
    checks["check_all, harness / rs_harness,<br/>dep_audit"]
  end
  lessons --> practice --> lessons
  lessons --> derive --> page
  lessons --> build
  page --> build
  build --> html["index.html<br/>(+ py-worker.js, Python course)"]
  lessons --> checks
  html --> checks
  html --> online["Online: the page runs inside Claude<br/>(sync, TA and voice through Claude)"]
  html --> offline["Offline app: start.py + courseapp.py<br/>serve the page on 127.0.0.1"]
```

## The page

- **Source:** `page/template.html.j2` (the skeleton), `page/css/`, `page/js/` (the app, animations,
  error help), `page/data/` (lesson lists and settings), `page/course.json`.
- **Build:** `tools/build.py` renders the template with Jinja2 and inlines everything (styles,
  scripts and the whole course as JSON) into **one self-contained `index.html`**, which is committed
  so the course runs straight after download. `tools/vendorize.py` points it at local copies of the
  fonts and highlight.js, so it works offline. CI fails if the committed file doesn't match a fresh
  build.
- **The app** (`page/js/app/`): plain JavaScript files that share one scope, joined in the order
  `page/course.json` lists them. Each file starts with a comment saying what it holds:
  - `core.js`: course data, helpers, the saved progress and values derived from it;
  - the main views and lesson blocks, the study plan, the Python runner, code drafts, the TA,
    quizzes and exams, and each exercise's editor and feedback;
  - the Grades view, the Options view (backup, start over, the natural voice), the map, drawing views and the page-wide event handlers, saving (export,
    import, `my-progress.json`, cloud sync), the code editor and search;
  - the exercise extras, one feature each: editor help, quick checks and reviews, the weekly report,
    Stuck? help and focus mode, downloads, Try it, and their buttons;
  - `flashcards.js` and `deep-lessons.js`; `calm.js` (Today, Review, Progress, the display menu);
    `pro.js` (the "How a pro writes it" notes); `more.js` (write-the-tests, step-through, Listen,
    interview practice).
- **Progress** lives in the browser (`localStorage`). Online it also syncs to the learner's account
  through Claude; in the offline app it is also written to `my-progress.json` next to the course (see
  below). Export and import move it between them.

## The content

Every chapter, lesson and exercise is a folder of real files in `lessons/`
([lessons/README.md](lessons/README.md) describes the format). An exercise has its prompt, model
answer, starter, hidden tests (`tests.py` or `tests.rs`) and wrong answers that must fail.
`tools/coursepage.py` (`load_data`) reads the folders and merges them with `page/data/`, so every tool
sees one course.

Some data is worked out from the content and committed (never edited by hand):

- `generated.json` in each exercise: the planted bugs ("Find the bug") and the mutants ("Write the
  tests"), from `tools/content/practice.py`.
- `page/data/derived.json`: which lesson unlocks each idiom note, from `tools/derive.py`.

## Grading an answer

**Python course.** The page runs Python in the browser with [Pyodide](https://pyodide.org) (Python
compiled to WebAssembly), inside a web worker (`py-worker.js`, built from `page/worker/` with the
grader inserted). `page/py/grader.py` runs the learner's code and each hidden test; `tracer.py` powers
Step through, and `pro_notes.py` the idiom notes. The same grader runs in CPython for the tools.
Learner code runs only in the learner's own browser tab, inside the browser's sandbox.

**Rust course.** The browser can't compile Rust, so the page sends the code to the offline app's
local server (`/api/grade`), where `rsgrade.py` compiles it with `rustc` together with the hidden tests
and runs them. Without the offline app and Rust installed, the page offers the Rust Playground instead.

## The offline app

`start.py` (double-clicked through the start scripts) starts `courseapp.py`, a small server that uses
only Python's standard library, so learners install nothing. It listens on `127.0.0.1` only (port
8765 for Python, 8766 for Rust) and refuses requests from other websites.

| Route | What it does |
| --- | --- |
| `/` and files | serves the course folder |
| `/api/progress` | reads and writes `my-progress.json` (with a backup copy) |
| `/api/ta` | the TA through a local model ([Ollama](https://ollama.com)), if one is running |
| `/api/voicepack` | downloads the natural voice for Listen; every file is pinned by SHA-256 |
| `/api/pid` | lets "Stop the course" check it stops the right server |
| `/api/rust`, `/api/grade`, `/api/run`, `/api/style` | Rust course only (`start.py`): compile, test, run and lint with `rustc` and Clippy |

## Checks

| Check | What it proves |
| --- | --- |
| `tools.check_all` | every model answer passes; every starter, empty answer and planted wrong answer fails |
| `tools.harness` / `tools.rs_harness` | the same, for named exercises while writing them |
| `tools.dep_audit` | no lesson uses something before the lesson that teaches it |
| `tests/` | the local server, start options, the grader and the lesson format, with real servers |
| `tools/*.js` | the real page in a headless browser: smoke test, saved progress, Submit and Run |
| CI (`.github/workflows/`) | all of the above on every push, plus CodeQL; tagged versions build the offline packages |
