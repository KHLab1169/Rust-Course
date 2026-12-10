# The best by a score

Define trait Score { fn score(&self) -> u32; }, implement it for &str (its length) and for a Person struct (its age), and write fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> that returns the item with the highest score. Use it to find the longest word and the oldest person.

## Hints

- Loop over items keeping the best item so far in an Option<&T>.
- Compare item.score() with the best so far: the bound T: Score is what lets you call score on any T.
- Return None for an empty slice; the lifetime 'a promises the result points into items.

## Explanation

The bound T: Score lets one function serve words and people alike, and the lifetime 'a says the answer borrows from the slice you passed in. Lesson 13.1 shows a shorter way to pass the scoring rule: as a closure.

## Checklist

- Define trait Score with fn score(&self) -> u32 and implement it for &str (its length) and a Person struct (its age)
- Write fn best<T: Score>(items: &[T]) -> Option<&T> returning the highest-scoring item
- Use it to find the longest word and the oldest person
- cargo build shows no warnings
- You could explain each point out loud to someone else
