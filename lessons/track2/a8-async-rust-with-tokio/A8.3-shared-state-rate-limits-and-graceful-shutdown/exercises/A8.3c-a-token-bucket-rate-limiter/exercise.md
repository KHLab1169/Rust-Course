# A token-bucket rate limiter

A Semaphore limits how many requests run at once; a token bucket limits how many start per second. Real clients use both. This one takes the current time as an argument, so it can be tested without waiting.

Specification:
- TokenBucket::new(capacity, refill_per_sec) starts full, with its clock at Duration::ZERO.
- try_acquire(now) first adds refill_per_sec tokens for every second since the last call (fractions count), never going above capacity, then takes one token and returns true if at least one whole token is there, or returns false.
- available(now) refills the same way and returns the number of whole tokens, without taking one.
- If now is earlier than the last time seen (clocks can jump back), add nothing and keep the later time.

Example: TokenBucket::new(2, 1): at 0 s two try_acquire calls succeed and a third fails; at 1 s one succeeds again.

## Hints

- Write one private refill(&mut self, now) used by both methods: elapsed seconds times refill_per_sec, added to tokens, capped with .min(self.capacity).
- now.saturating_sub(self.last) is zero when the clock went backwards; as_secs_f64() gives fractional seconds.
- Remember the later of the two times: self.last = self.last.max(now). A request needs tokens >= 1.0.

## Explanation

The token bucket is the classic limiter behind API quotas, nginx's limit_req and crates such as governor: capacity is the burst you allow, refill_per_sec the steady rate. Passing the time in, instead of calling Instant::now() inside, makes the logic a pure function of its inputs, so tests run instantly and cover clock jumps. In an async client you would sleep until the next token is due and combine it with a Semaphore for the in-flight limit, which is exactly what the A8.5 project asks for.
