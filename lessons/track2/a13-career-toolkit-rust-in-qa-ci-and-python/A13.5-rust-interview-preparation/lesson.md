# Rust interview preparation

Prepare for Rust and QA-automation interviews: explain ownership, borrowing, lifetimes, Send and Sync, smart pointers and error handling in plain words; read a compiler error aloud and fix it; approach a live-coding question by stating test cases first; and tell STAR stories about quality work.

## Idea

Rust interviews, and QA-automation interviews where Rust is a plus, tend to test three things. First, **concepts in plain words**: ownership and moves, borrowing (any number of `&T` or exactly one `&mut T`), lifetimes as "how long a reference is valid", `Box`/`Rc`/`Arc`, `Send`/`Sync`, and `Result` versus `panic!`. A clear two-sentence answer with an example beats a long one.

Second, **reading the compiler**. You may be shown code that doesn't compile and asked why. Read the error aloud: its code (`E0502`), the two places it points to, and the rule behind it. Then offer more than one fix and say when you'd choose each.

Third, **live coding**. Before typing, restate the problem and list test cases, including edge cases (empty input, one element, duplicates, very large values). That's where a testing background shows. Then write the simplest correct version, run your cases by hand, and only then improve it. For behavioural questions, prepare **STAR** stories (situation, task, action, result) about quality work, with your actions and a measurable result.

## How

- Concepts: answer first, then one example, then the trade-off.
- Compiler errors: code, the two spans, the rule, two fixes.
- Live coding: restate, list test cases, simplest version, walk through, improve.
- STAR: short situation and task, most time on action, end with a number.
- Practise aloud; time yourself to about a minute per answer.

## Common mistakes

**Answering with definitions only.** Add an example and a trade-off.

**Coding before stating test cases.** Edge cases found late cost time and look careless.

**Fighting the borrow checker with `clone()` everywhere.** Explain the rule, then choose the right fix.

**STAR stories about the team.** Interviewers want your actions and your results.

## Key points

- Plain-word answers: answer, example, trade-off.
- Read compiler errors aloud: code, spans, rule, fixes.
- Test cases first in live coding; simplest correct version, then improve.
- STAR stories centred on your actions, ending with a measurable result.
