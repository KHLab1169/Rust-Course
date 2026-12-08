# Security

If you find a security problem, please report it privately with GitHub's
**Report a vulnerability** button on this repository's Security tab, rather than in a public issue.

What counts, for example:

- a way for another website to read or change a learner's progress, or to make the offline app
  compile and run code, through the local server (`courseapp.py`, `start.py`)
- anything in the offline app that reaches beyond the course folder without the learner running it
- a way to make the offline app use a natural-voice file other than the ones whose fingerprints are
  listed in `VoicePack` (`courseapp.py`)

How code runs, by design: the online page never runs Rust code itself; it links to the Rust
Playground. In the offline app, Run and the autograder compile code with rustc and run it on the learner's own
computer, with their permissions, exactly as `cargo run` would. Only the course page itself may ask
for that (see `CourseHandler.from_course_page` in `courseapp.py`).
