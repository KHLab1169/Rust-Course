# Shrink a public API

Take the billing example and decide, for each item, whether it should be pub, pub(crate) or private if billing were a published library. Write the reasoning as comments and adjust the code.

## Hints

- Ask whether an outside user needs the item to do their job.
- Fields that must stay consistent with each other should be private, with methods.
- Items only tests need can be private; unit tests in the same module can see them.

## Explanation

A smaller API is easier to document, test and keep stable. You can always make something public later, but making a public item private is a breaking change.

## Checklist

- Take the billing example and decide, for each item, whether it should be pub, pub(crate) or private if billing were a published library
- Fields that must stay consistent with each other are private, with methods to change them
- Write the reasoning as comments and adjust the code
- cargo build shows no warnings
- cargo clippy has nothing to report
