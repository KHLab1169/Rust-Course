# Lesson folders

Lessons live here as folders of ordinary files: Markdown for prose, real code files for examples and
model answers (`.py` in the Python course, `.rs` in the Rust course), and real test files. Every change
shows up in a pull request as a readable diff. This file is the same in both courses.

The build doesn't read this folder directly. `tools/coursepage.py` merges it with `page/data/*.json`
whenever a tool loads the course data (`load_data`), so `tools.build`, `tools.check_all`, the harness
(`tools.harness` or `tools.rs_harness`) and `tools.content.practice` all see one combined course. The
code is in `tools/lessons.py`.

## Layout

```
lessons/
  track1/                                   one folder per track: track1, track2, track3
    c1-the-basics/                          one folder per chapter
      chapter.json
      recap.md                              optional
      quiz.json                             optional
      1.5-saving-and-running-your-programs/ one folder per lesson
        lesson.json
        lesson.md
        examples.md
        example.py   example.out  example.in      the worked example (.out and .in optional)
        example-1.py example-1.out ...            the lesson's further examples, numbered from 1
        checks.json                         optional
        labels.json                         optional
        steps.json                          optional, Rust course: ownership timelines
        figure-1.html ...                   optional
        exercises/
          1.5w-warm-up-seconds-to-minutes-and-seconds/   one folder per exercise
            exercise.json
            exercise.md
            solution.py
            starter.py                      graded exercises only
            tests.py                        graded exercises only (tests.rs in the Rust course)
            mutation.json                   Rust "write the tests" exercises only
            wrong/1.py wrong/2.py ...       planted wrong answers
            generated.json                  written by the tools, never by hand
```

**Folder names are only labels.** Order comes from the metadata: `chapter.json` lists its lessons and
`lesson.json` lists its exercises, by id. A lesson or exercise is found by the `id` in its JSON file, so
renaming a folder changes nothing, and a folder missing from the list (or listed but missing) is an
error. The converter names folders `<id>-<title>` so they sort sensibly.

A track file in `page/data/` names a converted chapter by its folder, for example
`"lessons/track1/c1-the-basics"`, in the place where the chapter used to be. That keeps the order of
chapters within the track.

## Files

### chapter.json

```json
{
  "id": "c1",
  "n": "01",
  "book": 1,
  "title": "The basics",
  "goal": "One sentence: what the learner can do after the chapter.",
  "resources": [["Link text", "https://..."]],
  "lessons": ["1.1", "1.2", "1.3"]
}
```

`book` is only there for Track 1 chapters (the book each belongs to). Track 3 chapters have `"repo"`
after the title instead: the name of the repository the project builds.

### lesson.json

```json
{ "id": "1.5", "minutes": 85, "kind": "lesson", "exercises": ["1.5a", "1.5b", "1.5w", "1.5c"] }
```

### lesson.md

```markdown
# Lesson title

One paragraph: what the lesson covers (shown in the lesson list).

## Idea

Paragraphs.

## How

- Bullet points.

## Common mistakes

Paragraphs.

## Key points

- Bullet points.

## Figures

One paragraph per figure: its alt text, describing figure-1.html, figure-2.html and so on.
```

Every section is optional, but sections appear in this order. **Idea** and **Common mistakes** are
paragraphs; **How** and **Key points** are `- ` bullet lists. One paragraph or bullet is one item on the
page: you can wrap a long one over several lines (the lines are joined with spaces), but an item can't
contain a line break of its own.

Prose is the page's own lightweight Markdown: `**bold**` and `` `code` ``. Figures are HTML fragments
that go into the page exactly as written, so Prettier leaves them alone.

### examples.md and the example files

```markdown
# Examples for 1.5

## Worked example: A small saved program

The note shown under the worked example: one paragraph.

## Example 1: A complete small program

The note for example-1.
```

Each heading names a code file in the same folder: `Worked example` is `example.<ext>`, and `Example N` is
`example-N.<ext>`. The extension says how the page colours it: `.py` (Python), `.pycon` (a session at the
`>>>` prompt), `.rs`, `.sh`, `.txt`, `.toml`, `.yaml`, `.xml`, `.sql`, `.dockerfile`, `.md`, `.ini`. Next to it,
`example.out` holds the output the page shows and `example.in` the input typed while it runs. Output that
differs from run to run (timings, addresses) goes in `example.sample.out` instead, and the page labels it
"Sample output". All of them are kept byte for byte, including whether the file ends with a newline, and
`.gitattributes` keeps git from changing line endings in `.out` and `.in` files: a program that writes CSV
prints `\r\n`.

### labels.json

What an example's output is called, when it isn't the program's own output, keyed like `checks.json`:
`{ "example-1": "Compiler output" }`. Without it the page says "Output".

### steps.json

Rust course only. An ownership timeline the learner can step through under an example, keyed like
`checks.json`. Each step names the `line` that has just run (counted from 1), a `note` in Markdown,
and `vars`: every variable in scope, mapped to its `state` (`owner`, `copy`, `moved`, `ref`,
`mut-ref`, `ended` for a borrow past its last use, or `dropped`), with an optional `value` to show and,
for `ref` and `mut-ref`, an optional `to` naming the variable it borrows:

```json
{ "example": [
  { "line": 2, "note": "`s1` owns the text.", "vars": { "s1": { "state": "owner", "value": "\"hi\"" } } },
  { "line": 3, "note": "`let r = &s1;` borrows it.",
    "vars": { "s1": { "state": "owner", "value": "\"hi\"" }, "r": { "state": "ref", "to": "s1" } } }
] }
```

The page lists every variable on every step, so a step is complete on its own. `tools.lessons` checks
the shape, that each line exists, and that `to` names a variable in the same step.

### checks.json

The "predict the output" questions for the lesson's examples, keyed by the example's file name without
the extension: `"example"` for the questions on the worked example (a list), `"example-1"` and so on for
the further examples (one question each). The questions are the same shapes as in `content.json`.

### quiz.json

The chapter quiz: the list of questions, in the same shape as `content.json` uses.

### recap.md

```markdown
# Recap: The basics

## Summary

- One bullet per point.

## Functions

| Call | What it does |
| --- | --- |
| print(value, ...) | Shows values on the screen. |

## Next

One paragraph about the next chapter.

## Explore further

- Optional: ideas for taking the project further.

## Repository

Optional (Track 3): the repository's name.

## For your CV

- Optional (Track 3): one bullet per line for a CV.
```

Write a `|` inside a table cell as `\|`.

### exercise.json and exercise.md

```json
{ "id": "1.5w", "main": true }
```

In the Python course, `main` is only there for graded exercises (the ones with a `tests.py`): `true` if the learner's code runs
as a whole program, `false` if the tests call its functions. In both courses,
`"partial": true` marks an exercise whose tests are only basic checks: the button says "Run basic checks"
instead of "Submit answer" (Python) or "Run tests" (Rust), and the
exercise is done when its checklist (below) is ticked off too. It is also left out of "Find the bug".

```markdown
# Exercise title

The prompt, kept exactly as written: paragraphs, "- " lists and line breaks are all shown as they are.
It runs until the first "##" heading.

## Hints

- One bullet per hint, revealed one at a time.

## Explanation

One paragraph, shown after the exercise is solved.

## Checklist

- Optional (projects): one bullet per thing the learner ticks off when the project is done.
```

### solution.py, starter.py and wrong/

`solution.py` is the model answer, `starter.py` the code the editor starts with (it must fail at least one
test). Each file in `wrong/` is a planted wrong answer. `tools.check_all` checks that the model answer
passes every test and that each wrong answer fails at least one. The tools also use them to make "Find
the bug" and "Write the tests". Like the examples, these files are shown or used exactly as written:
`ruff check` lints them, but `ruff format` skips `lessons/`.

### tests.py (Python course)

The hidden tests. Each function marked with `@case` is one graded case:

```python
from tools.lessons import case


@case("61 seconds", stdin="61\n")
def test_61_seconds():
    assert rerun(stdin="61\n").split("\n")[-2] == "1 min 1 s"
```

`@case(name, ...)` gives the name the learner sees, then the case's options: `stdin` (what is typed while
the program runs), `argv` (its command-line arguments), `setup` (code run first, in the test's folder)
and `static=True` (read the code without running it). Option values must be literals.

The function body is the test. The functions are never called: the tools read this file without running
it (with Python's `ast` module), and the course's grader (`page/py/grader.py`) runs each body after the
learner's program, with the learner's names in scope plus:

| Name | What it is |
| --- | --- |
| `out` | everything the program printed |
| `ns` | the program's names, as a dictionary |
| `code` | the learner's code, as a string |
| `capture(f, *args, stdin="")` | call `f` and return what it printed |
| `rerun(stdin="", argv=None, source=None)` | run the program again and return what it printed |

A body can also `from pro_notes import pro_notes` (`page/py/pro_notes.py`, the "How a pro writes it"
notes): the refactoring exercises check that the learner's code no longer gets certain notes. Write the
body with four-space indentation, and use a failing `assert` with a message the learner can act on.

### tests.rs (Rust course)

The hidden tests of a Rust exercise. Each case is one `#[test]` function, named by the `///` line above
it:

```rust
//! Hidden tests for exercise 9.1c, "Percent".

fn helper_shared_by_the_cases() -> u32 {
    5
}

/// Half of ten
#[test]
fn case_01() {
    assert_eq!(percent(5, 10), 50, "percent(5, 10)");
}

/// Zero whole panics
#[test]
#[should_panic(expected = "whole must not be zero")]
fn case_02() {
    percent(5, 0);
}

/// Cleaned up
// forbid: [["\\.push\\(", "a push loop (use filter, map and collect)"]]
```

- Code between the `//!` header and the first case is shared by every case (the spec's `prelude`).
- One attribute line may follow `#[test]`.
- The body is indented by four spaces, and the function ends at a `}` in the first column.
- The function names don't matter: the course's grader (`rsgrade.py`) builds the test module from the
  cases, so `tests.rs` isn't compiled on its own.
- A `// forbid:` case has no function. It is a list of `[pattern, message]` pairs, and it fails when the
  learner's code matches a pattern.

In a "write the tests" exercise the learner writes the tests: the cases have empty bodies, and
`mutation.json` holds the code under test (`impl`) and the broken versions their tests must catch
(`mutants`).

In `exercise.json`, `"loose": true` lets the planted wrong answers fail to compile instead of failing a
test (refactoring exercises); `tools.rs_harness` checks the rest.

### generated.json

"Find the bug" (`bug`, `bugLine`) and "Write the tests" (`mutants`) data, written by
`uv run python -m tools.content.practice bugs` and `mutants`. Don't edit it by hand.

## Editing and checking

Edit the files, then run the usual checks from `CLAUDE.md`, starting with `uv run python -m tools.build`.
A tool that tries to change hand-written content of a lesson folder through `page/data/` is stopped with
a message pointing at the folder.

## Converting a chapter

```
uv run python -m tools.lessons convert c2            # writes lessons/<track>/c2-<title>/, updates page/data/
npx prettier --write "lessons/**/*.json"             # the converter writes JSON with plain indentation
uv run python -m tools.build
uv run python -m tools.lessons compare old-index.html index.html
```

The converter checks that the chapter reads back exactly as before, then removes it from `page/data/`.
It copies the planted wrong answers from the spec files in `tools/specs/` (the Rust course's are still
there); take those exercises out of the spec files afterwards, so each exercise lives in one place. It
refuses fields the format doesn't cover yet, rather than dropping them.

`compare` checks that two built pages hold the same course: the HTML outside the data blocks must match
byte for byte, and the data must be equal. Two differences are allowed because they change nothing: the
order of keys inside JSON objects, and blank lines at the start or end of a test's code (a function body
can't record them).
