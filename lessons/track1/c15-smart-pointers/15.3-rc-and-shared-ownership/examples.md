# Examples for 15.3

## Worked example: Two lists sharing a tail

Rc::clone only increments a counter, so it is cheap; writing Rc::clone(&a) instead of a.clone() makes that visible to readers. The value is dropped when the last Rc goes away. Rc is for one thread only; Chapter 16 uses Arc for threads. Data inside an Rc is read-only unless combined with RefCell.

## Example 1: Two lists sharing a tail

`b` and `c` both own the shared tail, so its count went from 1 to 3; when `c` went out of scope it dropped back to 2. Cloning the Rc never copied the list: `Rc::ptr_eq` confirms `b` points at the very same allocation. The tail will be freed only when the last owner is gone.

## Example 2: Rc gives no mutable access

`push` needs `&mut Vec`, but an `Rc` only hands out shared references, because another owner (`other`) might be reading at the same time. The compiler refuses to borrow the data mutably. Shared data that must change needs `Rc<RefCell<Vec<i32>>>`, the next lesson's pattern.
