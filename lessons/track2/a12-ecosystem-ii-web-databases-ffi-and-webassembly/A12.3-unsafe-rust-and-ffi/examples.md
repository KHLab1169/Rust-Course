# Examples for A12.3

## Worked example: Calling C's strlen and qsort safely

C strings are NUL-terminated bytes, so CString adds the terminator and CStr reads one. Every crossing of the boundary is unsafe because the compiler cannot check C's promises, which is why each call sits in a tiny safe wrapper with a SAFETY comment. strlen counts bytes, so é counts as two. Tools such as bindgen generate extern blocks from C headers, and cbindgen generates headers for Rust libraries.

## Example 1: Calling C's strlen and qsort through safe wrappers

Each C function is wrapped in a safe Rust function that establishes the conditions C needs: a NUL-terminated string, an accurate pointer and length, a comparator of the right type, and a NULL check on the returned pointer. `CString::new` refused text containing a NUL byte, which C would otherwise have silently truncated. Callers of `c_len`, `c_sort` and `env_var` can't trigger undefined behaviour.

## Example 2: Unsafe operations need an unsafe block

Foreign functions are unsafe to call because the compiler can't check what C code does with the pointer, so calling `strlen` outside an `unsafe` block is error E0133. The fix is a small `unsafe { }` block with a SAFETY comment, ideally inside a safe wrapper like `c_len` above.
