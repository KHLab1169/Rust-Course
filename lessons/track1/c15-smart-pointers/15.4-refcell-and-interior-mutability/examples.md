# Examples for 15.4

## Worked example: A mock messenger and shared mutable data

RefCell enforces the same one-writer-or-many-readers rule, but at run time; holding two borrow_mut at once panics with "already borrowed". Use it when you know the access pattern is safe but the compiler cannot prove it, as with a mock behind an &self interface.

## Example 1: A mock messenger and shared mutable data

`send` takes `&self` because the trait says so, yet the mock records every message by mutating its `RefCell` field. With `Rc<RefCell<Vec<i32>>>`, two owners each pushed to the same vector, one short mutable borrow at a time, and all owners see both changes.

## Example 2: Breaking the rules is caught at run time

`try_borrow_mut` reported the conflict as an error value. The plain `borrow_mut` then panicked with "already borrowed": a mutable borrow while a shared one was still alive. The compiler would have rejected the same mistake with ordinary references; RefCell trades that compile-time error for a run-time panic.
