# Examples for A2.2

## Worked example: Custom keys and set algebra

A key type needs Hash and Eq, and they must agree, so derive both together. HashMap's default hasher resists denial-of-service attacks; crates like ahash or rustc-hash trade that for speed when keys are trusted. Iteration order is unspecified, so sort before showing results.

## Example 1: Custom keys and set algebra

Deriving `Hash` and `Eq` made `Seat` usable as a key, and a freshly built equal Seat finds the booking. Set operations return iterators, collected and sorted here because hash order is arbitrary. `insert` returning false is a one-line duplicate detector. Sorting the keys (thanks to the derived `Ord`) gives stable output.

## Example 2: Inconsistent Eq and Hash break lookups

The two emails compare equal, yet the set cannot find one when given the other, because they hash to different buckets: equal values must have equal hashes. The robust fix is to normalise the data once in a constructor and derive everything, so equality and hashing can never disagree.
