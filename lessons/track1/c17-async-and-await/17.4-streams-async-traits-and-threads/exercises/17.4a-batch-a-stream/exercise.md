# Batch a stream

Turn the numbers 1 to 20 into a stream, keep only multiples of 3, and use chunks_timeout or a manual buffer to print them in batches of 2.

## Hints

- tokio_stream::iter(1..=20) makes a stream from a range.
- .filter(|n| n % 3 == 0) works just like on iterators.
- Collect items into a Vec buffer and print when it reaches 2, then print any leftovers.

## Explanation

Batching is how real pipelines cut down on database or network round trips. The StreamExt trait must be imported for the adaptor methods to appear, the same way Iterator methods need nothing because Iterator is in the prelude.

## Checklist

- Turn the numbers 1 to 20 into a stream, keep only multiples of 3, and use chunks_timeout or a manual buffer to print them in batches of 2
- The batches are [3, 6], [9, 12] and [15, 18], and nothing is lost at the end
- cargo build shows no warnings
- cargo clippy has nothing to report
