# Changelog

What changed for learners and for the people working on the course. Each release lists its changes
under the version and date; the [release checklist](docs/TESTING.md#release-checklist) says when to
move "Unreleased" items under a new version. Numbers are pull requests in this repository.

## Unreleased

### Changed

- *Practice: A version banner* moved from lesson 1.1 to 1.2, after `println!` and its placeholders are taught.
  It is now exercise 1.2d; what you had done in 1.1c is kept.
- Three more exercises moved to the lesson that teaches what they need, and keep what you had done: *Dice without
  a crate* (2.2c, now 3.2d), *Remove the duplicates* (8.1b, now 8.3d) and *Write a future by hand* (17.2c, now
  17.4d). Lesson 8.3 now explains `HashSet`.
- Lesson 1.2 explains `format!` and lesson 19.1 explains `VecDeque`, which their exercises use.
- Track 2 ends with the career chapter (A13), after data structures and algorithms (A15), so interview practice
  comes last. Lesson numbers and your progress are unchanged.
- **Run** on exercises: with Rust installed, your program is compiled and run on your computer and its output
  shows under the editor, also with Ctrl+Enter. Programs that read input get a box for it. Nothing is graded.
- Today, the map and the weekly report count exercises that are due for review, not only lessons.
- *Edit schedule* and the weekly report's *reviews due* button open the right page.
- A course without exams can now be completed: its grade is exercises 60% and quizzes 40%.

### Fixed

- In focus mode, a lesson you mark complete stays open, so its *Next lesson* button is there to go on with.
  It used to close and leave an almost empty page.
- *Go to line* under a compiler error goes to that line, not to the start of the editor.
- An example that needs an outside crate says so again with newer versions of Rust.
- Your own code is safe while you practise. Find the bug, Write the tests and Interview no longer save
  their code over your answer, so it is still there after a reload, and starting an exercise review
  twice, or typing in one before stopping it, no longer loses your earlier answer.
- Fixing a planted bug no longer ticks off the exercise, and practising with one no longer counts as
  failed attempts. In Find the bug and Interview, only this run's tests count, not your best earlier score.
- Importing progress is faster: all your code is saved in one go, not again for every exercise.
- Progress tab: today's box under *This week* lines up with the other days.
- After an update, the browser shows the new course right away instead of an old copy it had kept.
- Submitting, opening a hint and the like no longer reset the editor: your cursor and undo history stay,
  and so do your changes in a *Try it* box. In Interview, the problem no longer disappears when you submit.
- The course works better with only the keyboard. Esc then Tab leaves the code editor, the focus stays
  where you were after a redraw or a search, and *Import progress* can be reached.
- Screen readers hear the result of a submit that didn't pass.
- The page is about 910 KB smaller and opens a little sooner: it carried two copies of the library that
  colours code. The colours are the same.
- The release steps say which page goes online (`build/page.html`, not the offline `index.html`), and
  `tools.build` prints it.
- The code editor keeps its colours after you submit or tick something off, and those redraws are much
  faster when several lessons are open.

### Added

- After three submits in a row that don't pass, the next hint is offered right under the result, and once
  the hints run out, the shape of the answer. Hints still don't change your grade.
- *Continue* goes back to the unfinished lesson you were last in, also after a reload, and Today shows it
  with the next lesson on your study path below it. Finishing that lesson moves on to the one after it.
- Module quiz questions you miss come back as flashcards on the Review tab, from the next day, and are
  listed in the mistakes notebook until you get them right twice. Exam questions don't, so exams stay a test.

### Development

- `tools.build` is about four times as fast: it reads `lessons/` once instead of seven times.

## 1.0.0 (2026-12-20)

The first release: everything up to this point. Stop a running course before starting this copy.

### Added

- Exercise reviews: an autograded exercise that was hard the first time (a hint, the model answer, or
  three failed runs) comes back on the Review tab after 2, 6, 14 and 35 days, to redo from the starter
  code. Any finished autograded exercise can be added by hand. Older progress files load unchanged.
- Portfolio export: the Progress tab downloads your Track 3 projects as a zip, with a README for each
  project (goal, each step's status, your notes), your code files, and one printable web page.
- Step through ownership: the Chapter 4 worked examples have a panel that walks the code one line at a
  time, showing each variable as an owner, a copy, moved, borrowed or dropped (`steps.json` in a
  lesson folder; see `lessons/README.md`).
- Listen reads lessons aloud, with a natural voice that the offline app downloads on request and
  checks against pinned fingerprints (#5, #6, #8, #10, #30).
- Reset progress, with a backup offer and a confirmation step (#7).
- More depth across the curriculum (#12).
- Offline packages built from `HEAD`, checked by unpacking and starting them, and attached to tagged
  GitHub releases (#15).
- Basic checks for 2 more Track 1 exercises, and the reasons the others stay checklist-only (#109).
- Basic checks for 8 project steps in Track 3, and the reasons the other steps stay checklist-only
  (#108).
- The header shows the number of exercises, filled in by the build (#19).
- CI checks that generated data is current and tests Run and Submit in the page (#34).
- Tests for more of Track 2: 2 more exercises are fully tested and 22 have basic checks, which cover
  the logic while a checklist covers the rest (#101, #102, #103, #104).
- Partly tested exercises say "Run basic checks", and stay open until their checklist is ticked off
  too (#100).
- `docs/CHECKLIST-ONLY.md` lists the Track 2 exercises that stay checklist-only, and why (#105).

### Changed

- Every chapter, lesson and exercise is a folder of real files in `lessons/` (#20, #25, #28).
- Importing a progress file checks every field and asks before it replaces your progress (#21).
- "Stop the course" also stops servers started by an older version (#13).
- The tools follow the rules in CLAUDE.md (#1, #31).
- Backup, Start over and the natural voice moved from Grades to a new Options tab, shown as a gear icon.

### Fixed

- Two open tabs no longer overwrite each other's progress (#23).
- A failed save to disk shows in the header, and the server answers bad requests instead of hanging up
  (#29).
- Saves that arrive together are safe, requests naming another host are refused, and a program
  printing without end is stopped (#11).
- The local server reaches itself even when a proxy is set, and keeps `.server.pid` until it is stale
  (#24).
- Compiler errors point at the real place: your code or the course's tests (#18).
- The grader can't be fooled by printed test results; refactoring checks ignore comments and strings;
  a time-out also stops programs the code started (#33).
- The practice data (Find the bug, Write the tests) is the same on every run (#27).
