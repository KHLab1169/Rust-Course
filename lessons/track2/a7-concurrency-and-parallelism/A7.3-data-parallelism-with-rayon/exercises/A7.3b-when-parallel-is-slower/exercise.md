# When parallel is slower

Time summing 1,000 small numbers with iter().sum() and par_iter().sum() in a release build, then 100 million. Explain the result using the idea of overhead and Amdahl's law.

## Hints

- Use std::hint::black_box around inputs so nothing is computed at compile time.
- Run each measurement a few times; the first run includes thread-pool start-up.
- Amdahl's law says the serial part of a job limits the possible speed-up.

## Explanation

For 1,000 numbers, splitting work across threads costs more than the addition itself, so parallel is slower. For 100 million it wins, though memory bandwidth limits the gain. Always measure; never assume parallel is faster.

## Checklist

- Time summing 1,000 small numbers with iter().sum() and par_iter().sum() in a release build, then 100 million
- Both ways of summing give the same total
- The times come from a release build, with each measurement run a few times
- Explain the result using the idea of overhead and Amdahl's law
- cargo clippy has nothing to report
