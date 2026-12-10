# Lifetimes in depth

Explicit lifetime annotations on structs and impls, the elision rules applied by hand, T: 'static bounds and what they really mean, several lifetimes in one signature, and an intuition for variance.

## Idea

Lifetimes become interesting in structs and generic code. A struct holding references needs lifetime parameters, and sometimes **more than one**: a `Parser<'src, 'cfg>` that borrows its input text and a separate configuration lets callers drop the configuration while still using slices of the input, which a single shared lifetime would forbid. Methods in `impl<'a> S<'a>` can return references tied to `'a` (the data the struct borrows), which then outlive the struct itself.

The **elision rules**, applied by hand: (1) each reference parameter gets its own lifetime; (2) if there is exactly one input lifetime, it is assigned to all outputs; (3) if one of the inputs is `&self` or `&mut self`, its lifetime is assigned to the outputs. When none of these determines the output, you must annotate.

**`T: 'static`** is commonly misread. It does not mean "lives forever"; it means "contains no non-static references", so the value *could* be kept as long as you like. Every owned type (`String`, `Vec<u8>`, your own structs without references) satisfies `'static`. That is why `thread::spawn` requires `'static`: the thread may outlive the caller, so the closure must own its data. `&'static str` is a different thing: a reference valid for the whole program, like a string literal.

## How

- Several lifetimes (`'a`, `'b`) when borrows are independent.
- Methods returning `&'a T` borrow from the struct's data, not from `&self`.
- Elision: one input lifetime → output; `&self` → output; otherwise annotate.
- `T: 'static` = owns its data (no short-lived references); owned types qualify.
- `&'static T` = reference valid for the whole program.

## Common mistakes

**One lifetime for independent borrows.** Callers get needlessly restricted; use separate lifetimes.

**Reading `T: 'static` as "never freed".** It means "owns its data"; owned values are dropped normally.

**Adding `'static` to references to silence errors.** Usually the fix is to own the data.

## Key points

- Structs can have several lifetimes for independent borrows.
- Methods can return references tied to the borrowed data, outliving the struct.
- Elision rules: single input, or `&self`, decide the output lifetime.
- `T: 'static` means no short-lived references; owned types qualify.
