# Splitting modules into files

Move a module to its own file with mod name; and name.rs, the folder layout for nested modules, and how the compiler finds module files.

## Idea

As a crate grows, modules move out of one big file into their own files. The rule is short: **`mod name;`** (with a semicolon instead of a body) tells the compiler "the contents of this module are in a file". For a module declared in the crate root, the compiler looks for **`src/name.rs`** (or the older style `src/name/mod.rs`). For a nested module `mod hosting;` declared inside `src/front_of_house.rs`, it looks in **`src/front_of_house/hosting.rs`**: the folder is named after the parent module.

Each file is declared **exactly once**, with `mod`, in its parent. `mod` is not an import: it defines where a module sits in the tree. After that, other code refers to it by path and `use`, as before. Forgetting the `mod` line is the classic mistake: the file exists, but the compiler never reads it, and `use crate::name` fails with "unresolved import".

Moving code between files never changes paths: `crate::front_of_house::hosting::add_to_waitlist` is the same whether `hosting` is inline or in a file. So you can start with everything in one file and split it later without touching any calling code. Organise modules by **feature** (orders, billing, users) rather than by kind of thing (models, utils), so a change usually touches one module.

## How

- `mod name;` in the parent; contents in `name.rs` next to it.
- Nested: `src/parent.rs` contains `mod child;`, contents in `src/parent/child.rs`.
- Declare each module once; use paths and `use` everywhere else.
- Paths stay the same whether a module is inline or in a file.
- Organise by feature; keep `lib.rs`/`main.rs` mostly as a list of modules.

## Common mistakes

**Creating `name.rs` but forgetting `mod name;`.** The compiler never reads the file.

**Declaring the same file with `mod` in two places.** Declare it once; use paths elsewhere.

**Thinking `mod` imports like `use`.** `mod` places a module in the tree; `use` creates shortcuts.

## Key points

- `mod name;` loads a module's body from `name.rs` (or `name/mod.rs`).
- Nested modules live in a folder named after their parent.
- Each module is declared once; paths are unaffected by file layout.
- Split files when it helps reading; organise by feature.
