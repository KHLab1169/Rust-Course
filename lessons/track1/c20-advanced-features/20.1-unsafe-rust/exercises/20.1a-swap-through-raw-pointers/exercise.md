# Swap through raw pointers

Write swap_ends, which swaps the first and last elements of a slice using raw pointers and std::ptr::swap, with a SAFETY comment. It does nothing for slices shorter than 2.

Specification:
- fn swap_ends(v: &mut [i32]) swaps v's first and last elements through raw pointers, with std::ptr::swap inside an unsafe block.
- Above the unsafe block, a // SAFETY: comment says why the pointers are valid.
- A slice shorter than 2 is left as it is, and no pointer is made for it.
- Write your own test that compares the result with the safe v.swap(0, v.len() - 1): it isn't graded.

Examples:
- [1, 2, 3, 4] becomes [4, 2, 3, 1].

Edge cases: [5, 6] becomes [6, 5]; [9] and [] are unchanged.

## Hints

- Get the pointers with v.as_mut_ptr() and p.add(v.len() - 1).
- std::ptr::swap(a, b) is unsafe because it trusts the pointers.
- Return early when v.len() < 2, before making any pointer.

## Explanation

The length check is what makes the unsafe block sound; without it an empty slice would compute an invalid pointer. In real code you would just call v.swap, the point is to practise writing a sound safe wrapper. Running tests under cargo miri test checks unsafe code for undefined behaviour.
