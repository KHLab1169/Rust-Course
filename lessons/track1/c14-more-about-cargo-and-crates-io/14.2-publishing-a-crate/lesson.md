# Publishing a crate

Re-export a convenient public API with pub use, add the metadata crates.io requires, publish with cargo publish, and deprecate a version with cargo yank.

## Idea

Publishing a library to **crates.io** shares it with every Rust user through `cargo add`. Before publishing, shape the **public API**. Your internal module structure may be deep (`art::kinds::PrimaryColor`, `art::utils::mix`), which is awkward for users. **`pub use`** re-exports the important items at the crate root, so users write `use art::{PrimaryColor, mix};`, and the docs list them on the front page, while you keep organising internals however you like.

crates.io requires **metadata** in `Cargo.toml`: a unique `name`, a `version`, a `description`, a `license` (an SPDX identifier such as `"MIT OR Apache-2.0"`, the Rust ecosystem's common dual licence), and usually `repository`, `readme`, `keywords` and `categories`. `cargo publish --dry-run` checks everything without uploading, and `cargo package --list` shows exactly which files will be included.

Publishing is **permanent**: a version can never be overwritten or deleted, so that crates depending on it never break. (A whole new crate can be removed within 72 hours of publishing, or later only if nothing depends on it.) Publish fixes as a new version, following semantic versioning (a breaking change in a 1.x crate means 2.0.0). If a release is broken, **`cargo yank --vers 1.0.1`** stops new projects from selecting it, while existing projects with that version in their `Cargo.lock` keep working. Log in once with an API token from crates.io (`cargo login`).

## How

- Re-export with `pub use` at the crate root for a flat, convenient API.
- Required metadata: `description`, `license` (SPDX), plus `repository`, `readme`, `keywords`, `categories`.
- `cargo publish --dry-run` and `cargo package --list` before publishing.
- Versions are permanent; publish fixes as new SemVer versions.
- `cargo yank --vers X` hides a broken version from new resolutions; `--undo` reverses.

## Common mistakes

**Publishing your internal module structure as the API.** Re-export what users need at the root.

**Publishing without a dry run.** Mistakes are permanent; versions cannot be replaced.

**Breaking changes in a minor version.** SemVer tells Cargo it is safe to upgrade; users' builds break.

## Key points

- `pub use` re-exports give a convenient, stable public API.
- crates.io needs a description and licence; add repository, readme, keywords.
- `--dry-run` and `package --list` before publishing.
- Versions are permanent; yank broken ones and publish fixes.
