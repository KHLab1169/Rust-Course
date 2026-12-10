# Examples for A13.5

## Worked example: Explaining a borrow error, then fixing it

Interviewers listen for the why, not just a fix that compiles: the borrow checker is preventing a dangling reference after the vector reallocates. Offering several fixes and saying when you'd choose each (copy small values, shorten the borrow, store indexes) shows you understand the rule rather than fighting it.

## Example 1: Ownership in one screen

This covers the three ways to pass a value: lend it (`&`), give it away (move), or copy it explicitly (`clone`). Saying "the compiler inserts the drop when the owner goes out of scope" answers the follow-up about memory without mentioning a garbage collector.

## Example 2: A kata done the interview way

Two passes over the string (count, then find) is O(n) and easy to explain; finding the first unique character by searching the rest of the string for each one is O(n²). The test cases written as a table at the top, including an accented character, are exactly what an interviewer hopes to hear before any code.
