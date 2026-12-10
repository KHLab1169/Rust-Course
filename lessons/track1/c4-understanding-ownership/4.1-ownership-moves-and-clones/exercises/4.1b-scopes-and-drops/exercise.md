# Scopes and drops

Create three Strings: one at the top of main, one inside a nested block, one after the block. Print them, mark with a comment where each one is dropped, then try to use the inner String after its block and read the compiler's error.

## Hints

- Create a outside any block, then open a block { } and create b inside it.
- Print b inside the block; after the closing brace, try to print it and read the error.
- Values are dropped at the end of the scope that owns them; within one scope, in reverse order of creation.

## Explanation

Every value has one owner, and the owner's scope decides when the value is freed. Reverse order matters because a later value may still refer to an earlier one. Lesson 15.2 shows how to run your own code at the moment a value is dropped.

## Checklist

- Create three Strings: at the top of main, inside a nested block, and after the block
- Mark with a comment where each one is dropped
- Try to use the inner String after its block and read the compiler's error
- You could explain each point out loud to someone else
