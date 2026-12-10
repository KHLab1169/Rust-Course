# Parallel sum

Split a Vec of the numbers 1 to 1,000,000 into four chunks and sum each chunk on its own scoped thread. Add the four results and check them against the formula n(n+1)/2.

## Hints

- data.chunks(data.len() / 4) gives four slices.
- Inside thread::scope, collect the handles from s.spawn into a Vec.
- Each handle's join() returns that chunk's sum.

## Explanation

The threads only borrow the chunks, which is safe because scope waits for them all. div_ceil makes sure no numbers are left over when the length does not divide evenly. For real data-parallel work, the rayon crate does this splitting for you.

## Checklist

- Split a Vec of the numbers 1 to 1,000,000 into four chunks and sum each chunk on its own scoped thread
- Add the four results and check them against the formula n(n+1)/2
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
