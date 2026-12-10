# Examples for A3.2

## Worked example: take, replace and Cow

The borrow checker tracks fields separately inside one function, so borrowing two fields at once is fine. mem::take swaps in the Default value, which lets you move a field out through &mut self. Cow (clone on write) returns borrowed data when nothing changes and owned data only when it must.

## Example 1: Split borrows, mem::take and Cow

Destructuring `self` let the loop mutate `messages` while reading `max_len`. `mem::take` moved the whole message list out of `&mut self`, leaving an empty Vec, and `mem::replace` swapped in a new state while returning the old. `escape_html` returned the input borrowed when nothing needed escaping and only allocated when it did.

## Example 2: Moving out of a field behind &mut self

Returning `self.log` would move the vector out of a struct we only borrowed, leaving it in an invalid state, so the compiler refuses ("cannot move out of `self.log` which is behind a mutable reference"). `std::mem::take(&mut self.log)` does exactly what was intended: hands back the log and leaves an empty one in its place.
