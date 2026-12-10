# Unsafe Rust and FFI

Call C functions through extern blocks, convert strings with CString and CStr, expose Rust functions to C with extern "C" and no_mangle, raw pointers across the boundary, and wrapping it all in a safe API.

## Idea

**`unsafe`** unlocks five abilities the compiler can't verify: dereferencing raw pointers, calling `unsafe` functions (including foreign ones), accessing mutable statics, implementing unsafe traits (`Send`, `Sync`), and accessing union fields. It does **not** turn off the borrow checker or type checking; it marks a place where **you** promise invariants the compiler can't check. Keep unsafe blocks tiny, document each with a `// SAFETY:` comment explaining why it's sound, and wrap them in **safe APIs** so callers can't misuse them.

The **foreign function interface** (FFI) is the main reason to write unsafe code. Declare C functions in an `unsafe extern "C" { fn strlen(s: *const c_char) -> usize; }` block (Rust 2024 requires the `unsafe` keyword there) and call them inside `unsafe { }`. Strings need conversion because C strings are NUL-terminated: **`CString::new("hi")`** creates an owned C string (failing if the text contains a NUL byte) and `.as_ptr()` lends it; **`CStr::from_ptr(p)`** borrows a C string returned to you.

The other direction exposes Rust to C: `#[unsafe(no_mangle)] pub extern "C" fn add(a: i32, b: i32) -> i32` keeps the symbol name, and `crate-type = ["cdylib"]` builds a shared library. Tools help: **bindgen** generates Rust declarations from C headers, **cbindgen** generates headers from Rust, and the `cc` crate compiles C code in build scripts. For checking unsafe code, **Miri** (`cargo +nightly miri test`) detects undefined behaviour.

## How

- `unsafe extern "C" { fn name(args) -> ret; }`; call inside `unsafe { }`.
- `CString::new(s)?.as_ptr()` to pass; `CStr::from_ptr(p).to_str()` to receive.
- `extern "C" fn` callbacks for C APIs that take function pointers.
- Expose: `#[unsafe(no_mangle)] pub extern "C" fn ...`, `crate-type = ["cdylib"]`.
- Wrap unsafe in safe functions with `// SAFETY:` comments; check with Miri.

## Common mistakes

**Large unsafe blocks.** Keep them minimal so the unchecked surface is small and reviewable.

**Passing a pointer from a temporary CString.** `CString::new(s).unwrap().as_ptr()` dangles immediately; keep the CString in a variable.

**Exposing raw-pointer APIs to Rust callers.** Wrap FFI in safe functions with documented invariants.

## Key points

- `unsafe` marks promises the compiler can't verify; it disables no checks.
- FFI: declare in `unsafe extern "C"`, convert with CString/CStr.
- Safe wrappers and SAFETY comments contain the risk.
- bindgen, cbindgen, cc and Miri support FFI work.
