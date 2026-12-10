# Examples for A1.3

## Worked example: A tiny expression evaluator

Enums plus match model tree-shaped data cleanly, and Box makes the recursion possible. This pattern sits at the heart of compilers, query engines and configuration languages.

## Example 1: A tiny expression evaluator

Each variant carries exactly what it needs, `Box` makes the recursive type sized, and `eval` is one exhaustive `match` using `?` to propagate errors from sub-expressions. The same structure gives a `Display` implementation for free-form printing. Division by zero and unknown variables become typed errors, not panics.

## Example 2: Adding a variant flags every match that must handle it

`GiftCard` was added to the enum but `fee` was not updated, and the compiler refuses to build until it is handled, naming the missing variant. This is why idiomatic code avoids a `_` catch-all on its own enums: the compiler becomes a checklist of every place a new case matters.
