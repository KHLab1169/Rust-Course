# Examples for 14.2

## Worked example: Metadata for crates.io

Publishing is permanent; a version can be yanked but never deleted or overwritten. Always run cargo publish --dry-run first. Use semantic versioning so users know whether an upgrade can break them.

## Example 1: A deep module tree with a flat public API

Internally, the types live in `kinds` and the function in `utils`, but the `pub use` lines make them available directly at the crate root. Users get a short, flat import path, the documentation front page lists them, and the internal structure can change later without breaking anyone.

## Example 2: Metadata for crates.io

These fields are what crates.io shows on the crate's page and uses for search; `description` and `license` are mandatory. `rust-version` declares the oldest compiler you support, and `exclude` keeps large test fixtures out of the uploaded package. The dry run catches missing metadata before anything becomes permanent.
