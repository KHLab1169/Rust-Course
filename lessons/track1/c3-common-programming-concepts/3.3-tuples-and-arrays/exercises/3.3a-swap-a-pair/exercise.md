# Swap a pair

Make the tuple (7, String::from("seven")), destructure it into two variables, and build a new tuple with the two values in the opposite order. Print it with {:?}.

## Hints

- Destructure the tuple with let (n, s) = pair;
- Build a new tuple with the values the other way round: (s, n).
- {:?} prints a tuple with its parentheses: ("seven", 7).

## Explanation

Destructuring moves the String out of pair into s, and then into swapped; the number is simply copied. Lesson 3.4 turns steps like these into a function that takes a tuple and returns one.

## Checklist

- Make the tuple (7, String::from("seven")) and destructure it into two variables
- Build a new tuple with the values in the opposite order and print it with {:?}
- cargo build shows no warnings
- You could explain each point out loud to someone else
