# Practice: Shared lists with Rc

Write functions for the book's shared-tail list, using Rc so two lists can share the same tail.

Specification:
- enum List { Cons(i32, Rc<List>), Nil } is given.
- prepend(value, tail: &Rc<List>) returns a new Rc<List> with value in front of tail, sharing tail (no deep copy).
- sum(list: &List) returns the sum of all values.
- to_vec(list: &List) returns the values in order.

Examples:
- a = 5 -> 10 -> Nil; b = prepend(3, &a); c = prepend(4, &a): sum(&b) is 18 and sum(&c) is 19

Edge cases: after making b and c, Rc::strong_count(&a) is 3.

## Hints

- Rc::clone(tail) adds an owner without copying the list.
- sum is naturally recursive: the value plus the sum of the rest.
- while let List::Cons(v, rest) = node walks the list without recursion.

## Explanation

Rc counts owners and frees the list when the last one goes, which strong_count lets you watch. Rc::clone is cheap (a counter increment), and writing Rc::clone instead of tail.clone() makes that obvious to readers.
