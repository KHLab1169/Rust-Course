# Practice: Two mutable halves with unsafe

Write split_at_mut_raw(values, mid), your own version of the standard split_at_mut, using raw pointers.

Specification:
- Return (&mut values[..mid], &mut values[mid..]) as two mutable slices that don't overlap.
- Panic with a message containing "mid out of range" if mid is greater than the length.
- Use slice::from_raw_parts_mut inside an unsafe block, with a SAFETY comment explaining why it's sound.

Examples:
- for [1, 2, 3, 4, 5] and mid 2, the halves are [1, 2] and [3, 4, 5]; changing them changes the original

Edge cases: mid 0 gives an empty first half; mid equal to the length gives an empty second half.

## Hints

- The borrow checker can't see that two halves don't overlap, which is why this needs unsafe.
- as_mut_ptr gives the start; ptr.add(mid) is the start of the second half.
- Check mid <= len before the unsafe block: that check is what makes it sound.

## Explanation

unsafe doesn't turn the checks off; it lets you promise something the compiler can't prove. The assert is the proof: without it, a large mid would create a slice pointing outside the array. Keeping unsafe blocks tiny, with a SAFETY comment, is the habit clippy and code reviewers look for.
