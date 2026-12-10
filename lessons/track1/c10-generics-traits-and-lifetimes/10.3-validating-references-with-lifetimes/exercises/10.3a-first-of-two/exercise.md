# First of two

Write fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str that returns a unless it is empty. Then write a main that uses the result after one of the strings is dropped, read the error, and fix it.

## Hints

- The body is if a.is_empty() { b } else { a }.
- Create one String inside an inner block, call the function there, and print the result after the block.
- The error is E0597, borrowed value does not live long enough. Print inside the block to fix it.

## Explanation

The compiler does not run your code, so it cannot know which branch will be taken; it only knows the result might come from either input. That is exactly what the shared 'a says.

## Checklist

- Write fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str that returns a unless it is empty
- Then write a main that uses the result after one of the strings is dropped, read the error, and fix it
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
