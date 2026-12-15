# Debug with dbg!

Write a program that computes the total area of three rectangles stored in an array, and use dbg! to print each intermediate area without changing the result.

## Hints

- Loop over the array and add up the areas.
- Wrap the area expression in dbg!(...); it returns the value.
- Run it and notice dbg! output goes to standard error.

## Explanation

Because dbg! returns its argument, you can drop it into the middle of an expression and remove it later without restructuring code. Remember to delete dbg! calls before committing; clippy can warn about leftovers.

## Checklist

- Write a program that computes the total area of three rectangles stored in an array, and use dbg! to print each intermediate area without changing the result
- The total is the same with and without dbg!
- cargo build shows no warnings
- cargo clippy has nothing to report
