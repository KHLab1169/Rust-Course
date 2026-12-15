# Benchmark on a big log

Generate a synthetic 1,000,000-line auth log (mostly benign lines, some attacks) and measure how many lines per second your parser and detector process in a release build. Record the number for your README and CV.

## Hints

- Build the lines in memory with format! and a simple counter-based pattern instead of randomness, so runs are repeatable.
- Time only the parse plus observe loop.
- Report lines per second as count / elapsed.as_secs_f64().

## Explanation

Swap the stand-in for your real parse and observe calls. A pre-filter with contains before running the regex is a common trick that skips most benign lines cheaply. Concrete throughput figures make strong CV material.

## Checklist

- Generate a synthetic 1,000,000-line auth log (mostly benign lines, some attacks) and measure how many lines per second your parser and detector process in a release build
- Only the parse and observe loop is timed, not building the log
- The log is the same on every run, so two measurements can be compared
- Record the number for your README and CV
- cargo clippy has nothing to report
