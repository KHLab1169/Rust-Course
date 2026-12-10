# Trigger the panic on purpose

Write a test marked should_panic that holds a borrow_mut and then calls borrow on the same RefCell. Then fix the code by limiting the first borrow to a block.

## Hints

- let a = cell.borrow_mut(); let b = cell.borrow(); panics.
- The message contains "already mutably borrowed".
- Put the borrow_mut in its own { } block so it ends before the next borrow.

## Explanation

The compiler accepts the broken version because RefCell moves the check to run time. try_borrow and try_borrow_mut return a Result instead of panicking when you need to handle contention.

## Checklist

- Write a test marked should_panic that holds a borrow_mut and
- Calls borrow on the same RefCell
- Then fix the code by limiting the first borrow to a block
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
