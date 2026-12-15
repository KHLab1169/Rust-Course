# Trigger the panic on purpose

The starter's fixed() compiles but panics when it runs: it holds a borrow_mut while it calls borrow on the same RefCell. Write a should_panic test that shows the problem, then fix the code by limiting the first borrow to a block.

Specification:
- fn fixed() -> i32 makes RefCell::new(1), adds 1 to the value through borrow_mut, then reads it with borrow and returns it.
- Put the borrow_mut in its own { } block so it ends before the borrow.
- Write your own test marked #[should_panic(expected = "already mutably borrowed")] that holds a borrow_mut and calls borrow on the same RefCell: it isn't graded.

Examples:
- fixed() returns 2.

Edge cases: the starter's version compiles, because RefCell checks borrows when the program runs, not when it compiles.

## Hints

- let a = cell.borrow_mut(); let b = cell.borrow(); panics.
- The message contains "already mutably borrowed".
- Put the borrow_mut in its own { } block so it ends before the next borrow.

## Explanation

The compiler accepts the broken version because RefCell moves the check to run time. try_borrow and try_borrow_mut return a Result instead of panicking when you need to handle contention.
