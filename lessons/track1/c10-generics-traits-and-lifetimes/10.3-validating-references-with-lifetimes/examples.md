# Examples for 10.3

## Worked example: longest and a struct holding a reference

'a does not change how long anything lives. It tells the compiler that the returned reference is valid only as long as both inputs are, so it can reject callers that use the result too late. Most of the time the elision rules fill lifetimes in for you: each reference parameter gets its own lifetime, a single input lifetime goes to all outputs, and a &self lifetime goes to all outputs of a method.

## Example 1: longest, and a struct that borrows its text

`longest` ties its result to both inputs, so the compiler checks every call. The Excerpt holds a slice of `novel` and cannot outlive it. Inside the block, the result was converted to an owned String before `b` was dropped, which keeps the borrow checker happy. The methods needed no annotations thanks to elision.

## Example 2: A reference that would outlive its data

The annotation says the result may come from `inner`, which is dropped at the end of the block, yet `result` is used after it. The borrow checker reports that `inner` does not live long enough. In this run the result would actually be `outer`, but the compiler checks the signature's promise, not one particular execution, which is exactly what makes it sound.
