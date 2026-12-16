# Shrink a public API

Take the billing module, where everything is pub, and decide for each item whether it should be pub, pub(crate) or private if billing were a published library. Write the reasoning as comments and adjust the code.

Specification:
- Invoice::new(id: u32, total_cents: u64) makes an invoice, now that outside code can't fill in the fields.
- The fields of Invoice are private, and the method id() returns the id.
- label() stays public and gives the same text as before.
- tax and internal_code are details that a user of the library doesn't need, so they are no longer pub. pub(crate) is fine too.
- Whether money is pub is your decision.

Examples:
- Invoice::new(7, 999).label() is "INV-00007 $11.48", as before.

## Hints

- Ask whether an outside user needs the item to do their job.
- Fields that must stay consistent with each other should be private, with methods.
- Items only tests need can be private; unit tests in the same module can see them.

## Explanation

A smaller API is easier to document, test and keep stable. You can always make something public later, but making a public item private is a breaking change.

## Checklist

- Each item has a comment saying why it is pub, pub(crate) or private
- Fields that must stay consistent with each other are private, with methods to read or change them
- cargo build shows no warnings
- cargo clippy has nothing to report
