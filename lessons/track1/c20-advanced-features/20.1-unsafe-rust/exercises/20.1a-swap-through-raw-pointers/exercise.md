# Swap through raw pointers

Write fn swap_ends(v: &mut [i32]) that swaps the first and last elements using raw pointers and std::ptr::swap, with a SAFETY comment. Make it do nothing for slices shorter than 2, and test it.

## Hints

- Get the pointers with v.as_mut_ptr() and ptr.add(v.len() - 1).
- std::ptr::swap(a, b) is unsafe because it trusts the pointers.
- The safe slice method v.swap(0, v.len() - 1) does the same; compare your result with it in the test.

## Explanation

The length check is what makes the unsafe block sound; without it an empty slice would compute an invalid pointer. In real code you would just call v.swap, the point is to practise writing a sound safe wrapper. Running tests under cargo miri test checks unsafe code for undefined behaviour.

## Checklist

- Write fn swap_ends(v: &mut [i32]) that swaps the first and last elements using raw pointers and std::ptr::swap, with a SAFETY comment
- Make it do nothing for slices shorter than 2, and test it
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
