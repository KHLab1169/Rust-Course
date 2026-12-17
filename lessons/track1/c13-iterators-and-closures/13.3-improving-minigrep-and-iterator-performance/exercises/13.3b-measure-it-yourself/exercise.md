# Measure it yourself

Time search on a large text (repeat a paragraph 100,000 times) in a release build, once with the loop version and once with the iterator version, using std::time::Instant.

Call the two versions `search_loop` and `search_iter`. Both take the query and the text, and return the matching lines, like `search` in Chapter 12.

## Hints

- let big = "some text with words\n".repeat(100_000);
- let t = std::time::Instant::now(); ...; println!("{:?}", t.elapsed());
- Always run timing code with cargo run --release.

## Explanation

The two times should be close, and either can win from run to run. For serious measurements use the criterion crate (Track 2, A10), which repeats runs and reports statistics, much like a proper performance test.

## Checklist

- Time search on a large text (repeat a paragraph 100,000 times) in a release build, once with the loop version and once with the iterator version, using std::time::Instant
- Both versions return the same matches
- The times come from cargo run --release, and you ran each more than once
- cargo clippy has nothing to report
