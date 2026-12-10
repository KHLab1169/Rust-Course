# Examples for 6.2

## Worked example: Coins and Option with match

match checks arms from top to bottom and runs the first one that fits. It must be exhaustive, so leaving out None or a coin is a compile error. other binds the value; _ matches anything and ignores it.

## Example 1: Binding data, guards and catch-alls

The quarter arm bound the province stored in the variant and used a block for two lines. In `describe`, a guard handled extreme cold, `t @ -20..=0` matched a range while binding the value, `1 | 2 | 3` listed alternatives, and the final `Some(t)` caught everything else. Order matters: the guard arm must come before the general one.

## Example 2: Forgetting None

The compiler lists the missing pattern, `None`, and refuses to compile. Every `match` on an Option, Result or your own enum is checked like this, which is why adding a new variant to an enum safely flags every place in the code that must handle it.
