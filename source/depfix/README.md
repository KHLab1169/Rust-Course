# Dependency order fixes

`source/dep_audit.py index.html rs` walks the course in order and reports anything used before the lesson that
introduces it. These scripts are how the Rust course was brought to a clean scan:

- `run_specs.sh` replays the practice-spec edits (`ch1_3.py`, `unpub.py`, `ch4_7.py`, `ch8_15.py`), then
  `python3 rs_apply.py page.html` copies the changed graded exercises into the page.
- `page_rs.py` and `page_rs2.py` edit lesson text, worked examples, open exercises and quiz options on the page
  (idempotent).
- `verify_page.py page.html` compiles and runs every item they touched and compares the stored output.

The main decisions: practice before lesson 3.4 gets a "written for you" comment that explains the function line;
`pub` waits for lesson 7.2 (the hidden tests can see private items); closures and iterator adapters wait for
chapter 13 (loops instead); tests wait for chapter 11; `Option` waits for chapter 6. A few tools that early
lessons need are introduced in one or two sentences where first used (`let` in 1.2, `if` in 2.3, common String
methods and `Vec` in 4.1, `derive` in 5.1, `Result` in 6.1, `collect` and `sort` in 8.1).
