# Generate a secret number with a crate

Add the rand crate to Cargo.toml, understand what Cargo.lock does, and generate a random number in a range.

## Idea

The standard library has no random-number generator, so the game uses a **crate**: a package of Rust code published on crates.io. Adding one is a single line in the `[dependencies]` section of `Cargo.toml` (`rand = "0.9"`), or `cargo add rand@0.9`. The next build downloads it and everything it depends on, compiles them, and links them in.

The version requirement `"0.9"` is a **semantic versioning** range: any version compatible with 0.9 (0.9.0 up to, but not including, 0.10.0). On the first build, Cargo picks the newest matching versions and writes them to **`Cargo.lock`**. Later builds, on any machine, use exactly those versions until you run `cargo update`, which is what makes builds reproducible: a new release of a crate never changes your program by surprise.

To use the crate, bring what you need into scope and call it: `rand::random_range(1..=100)` returns a random integer from 1 to 100 inclusive (`..=` is an inclusive range; `1..100` would stop at 99). Each crate's documentation is on docs.rs, and `cargo doc --open` builds the docs for exactly the versions in your lock file.

## How

- `cargo add rand@0.9` or add `rand = "0.9"` under `[dependencies]`. Without `@0.9` you get the newest version, whose method names differ from this course.
- Build once: Cargo downloads, compiles and records versions in `Cargo.lock`.
- `cargo update` moves to the newest compatible versions on purpose.
- `1..=100` includes 100; `1..100` excludes it.
- Read a crate's API on docs.rs or with `cargo doc --open`.

## Common mistakes

**Using `1..100` when you mean up to 100.** That range stops at 99. Use `1..=100`.

**Editing Cargo.lock by hand.** Let Cargo manage it; use `cargo update`.

**Copying API examples from an old blog post.** Crate APIs change between versions. Check docs.rs for your version.

## Key points

- Crates from crates.io add functionality; declare them in Cargo.toml.
- Version requirements are SemVer ranges; Cargo.lock pins exact versions.
- `..=` is inclusive, `..` exclusive.
- docs.rs and `cargo doc --open` document the versions you use.
