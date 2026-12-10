# Examples for A8.4

## Worked example: Polling an async fn by hand

Each `.await` on a future that is not ready makes the whole `async fn` return Pending, and the next poll continues from the same point. `Waker::noop()` is enough here because this loop polls again anyway; a real executor would wait for the waker instead.

## Example 1: An async fn written out as the state machine the compiler makes

Each `.await` becomes a variant that stores the locals still needed after it. Returning `Pending` from the inner future returns `Pending` from the whole function, and the next poll continues in the same variant. Real generated code also handles self-references, which is what `Pin` makes safe.
