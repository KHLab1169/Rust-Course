# Examples for 15.5

## Worked example: A tree with Weak parent links

A Weak does not keep its value alive, so parents own children with Rc, and children point back with Weak. upgrade returns Some only while the value still exists. Rust prevents dangling pointers but not memory leaks, so cycles are your responsibility.

## Example 1: A tree with Weak parent links

The branch owns the leaf through an Rc (leaf's strong count is 2: `leaf` and the branch's children list), while the leaf points back with a Weak, which only raised branch's weak count. When the branch went out of scope its strong count hit zero and it was freed; the leaf's `upgrade()` now returns None instead of keeping the branch alive.

## Example 2: Two Rc values in a cycle never get freed

Ada was freed when her scope ended. Ben and Cy each held an Rc to the other, so when the scope ended their counts only dropped from 2 to 1, and their `Drop` messages never appeared: the memory leaked. Making one of the links a `Weak` breaks the cycle.
