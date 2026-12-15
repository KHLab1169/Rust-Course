# Wrap getenv safely

Call C's getenv through an extern block and write a safe wrapper, c_getenv(name), that handles null pointers and invalid UTF-8. Compare its result with std::env::var for PATH.

Specification:
- The extern block declaring getenv is written for you.
- fn c_getenv(name: &str) -> Option<String> returns Some(a copy of the variable's value), or None when the variable isn't set.
- It also returns None, without panicking, when name contains a NUL byte or the value isn't valid UTF-8.
- A // SAFETY: comment above the unsafe block says why the call is sound.

Examples:
- c_getenv("PATH") equals std::env::var("PATH").ok().

Edge cases: c_getenv("SURELY_NOT_SET_12345") is None, and so is c_getenv("A\0B").

## Hints

- CString::new(name).ok()? turns the name into a C string, or returns None for an interior NUL.
- Check for null with ptr.is_null() before using CStr::from_ptr.
- to_str() returns a Result because the bytes may not be UTF-8; .ok().map(String::from) copies the value.

## Explanation

The wrapper turns every C failure mode (null, bad bytes, interior NUL) into None, so callers never touch unsafe code. Copying into a String matters because the C library may change its environment memory later.
