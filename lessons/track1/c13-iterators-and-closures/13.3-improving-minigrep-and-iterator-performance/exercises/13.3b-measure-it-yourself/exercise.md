# Measure it yourself

Time search on a large text (repeat a paragraph 100,000 times) in a release build, once with the loop version and once with the iterator version, using std::time::Instant.

## Hints

- let big = "some text with words\n".repeat(100_000);
- let t = std::time::Instant::now(); ...; println!("{:?}", t.elapsed());
- Always run timing code with cargo run --release.

## Explanation

The two times should be close, and either can win from run to run. For serious measurements use the criterion crate (Track 2, A10), which repeats runs and reports statistics, much like a proper performance test.

## Checklist

- Time search on a large text (repeat a paragraph 100,000 times) in a release build, once with the loop version and once with the iterator version, using std::time::Instant
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
