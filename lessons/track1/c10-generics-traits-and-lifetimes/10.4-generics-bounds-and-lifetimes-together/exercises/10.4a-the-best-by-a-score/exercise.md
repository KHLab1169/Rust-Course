# The best by a score

Implement a Score trait for &str (its length) and for a Person (their age), and write best(items), which returns the item with the highest score.

Specification:
- trait Score { fn score(&self) -> u32; } and struct Person { name, age } are given.
- A &str scores its length in bytes, and a Person scores their age.
- fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> returns the item with the highest score, or None for an empty slice. If several share the highest score, return the first.
- main is written for you: it finds the longest word and the oldest person.

Examples:
- best(&["ox", "giraffe", "cat"]) returns Some(&"giraffe")
- For Ada, 36, and Grace, 85, best returns Grace.

Edge cases: best(&["ab", "cd"]) returns Some(&"ab"), the first of the tie; an empty slice gives None.

## Hints

- self.len() as u32 is the score of a &str; inside impl Score for &str, self is a &&str, and len still works.
- Walk the items, keeping the best so far in an Option<&T>, and replace it only when an item scores strictly higher.
- The lifetime 'a says the result borrows from items.

## Explanation

best is written once and works for words, people, or anything else that implements Score: the trait bound T: Score is all it needs to know. Replacing only on a strictly higher score is what makes ties keep the first item.
