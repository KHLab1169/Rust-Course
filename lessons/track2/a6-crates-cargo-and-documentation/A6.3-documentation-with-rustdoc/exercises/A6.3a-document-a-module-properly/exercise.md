# Document a module properly

Add crate docs, item docs with Examples and Errors sections, and intra-doc links to your textstats or durations crate. Run cargo doc --open and cargo test --doc, and fix every missing_docs warning.

## Hints

- Put #![warn(missing_docs)] at the top of lib.rs.
- Link items with [`name`] or [`Type::method`].
- cargo test --doc runs only the documentation tests.

## Explanation

Docs with tested examples are the first thing people look at on docs.rs, and broken intra-doc links show up as warnings, so docs stay correct as the code changes.

## Checklist

- Add crate docs, item docs with Examples and Errors sections, and intra-doc links to your textstats or durations crate
- Run cargo doc --open and cargo test --doc, and fix every missing_docs warning
- You could explain each point out loud to someone else
