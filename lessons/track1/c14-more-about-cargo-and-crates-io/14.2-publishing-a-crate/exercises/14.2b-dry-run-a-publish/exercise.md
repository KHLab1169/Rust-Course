# Dry-run a publish

Fill in the metadata for your textstats crate and run cargo publish --dry-run (no account needed). Fix every warning it prints.

## Hints

- Missing description and license are the usual warnings.
- The dry run packages the crate into target/package so you can inspect it.
- cargo package --list shows exactly which files would be uploaded.

## Explanation

The verify step builds the packaged crate from scratch, which catches files you forgot to commit. Use exclude in Cargo.toml to keep test data or large assets out of the package.

## Checklist

- Fill in the metadata for your textstats crate and run cargo publish --dry-run (no account needed)
- Fix every warning it prints
- You could explain each point out loud to someone else
