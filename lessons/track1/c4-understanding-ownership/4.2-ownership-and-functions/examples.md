# Examples for 4.2

## Worked example: Giving and taking ownership

Handing ownership in and back out works but is clumsy, especially when a function wants to return something else as well. That is exactly the problem references solve in the next lesson.

## Example 1: Values moving into and out of functions

`take_and_shout` consumed its argument, so `original` cannot be used afterwards. `make_greeting` created a String and gave it to the caller. The integer was copied. `store` took ownership of each entry to keep it in the vector, a legitimate reason to take a value by ownership.

## Example 2: The caller lost the value

`word_count` only needed to read the text, yet its `String` parameter took ownership, so `essay` was moved and is unusable afterwards. The compiler even suggests changing the parameter to borrow. The fix is `fn word_count(text: &str)` and calling `word_count(&essay)`, exactly the next lesson.
