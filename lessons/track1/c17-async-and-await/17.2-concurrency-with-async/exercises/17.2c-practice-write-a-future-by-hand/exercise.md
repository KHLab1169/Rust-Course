# Practice: Write a future by hand

Implement the Future trait yourself for a countdown that is not ready until it has been polled n times.

Specification:
- Countdown { remaining: u32, polls: u32 } is given, with Countdown::new(n).
- Each call to poll adds 1 to polls. If remaining is 0, return Poll::Ready("liftoff"); otherwise subtract 1, call cx.waker().wake_by_ref() so the executor polls again, and return Poll::Pending.
- polls(&self) returns how many times it was polled.

Examples:
- block_on(Countdown::new(3)) returns "liftoff" after 4 polls

Edge cases: Countdown::new(0) is ready on the first poll.

The tests run your futures with a tiny block_on executor (no Tokio needed), so you can test async code with nothing but the standard library.

## Hints

- poll receives self: Pin<&mut Self>. Pin (lesson 17.4) only promises the future won't move in memory; the Future trait requires it, and you can still change fields with self.polls += 1.
- Return Poll::Pending until remaining reaches 0.
- wake_by_ref tells the executor this future wants to be polled again.

## Explanation

This is what every async fn compiles into: a state machine with a poll method. Returning Pending without arranging a wake-up would leave a real executor waiting forever, which is why the waker call matters even though the test executor polls in a loop.
