# Write a future by hand

Every async fn becomes a value that implements Future. An executor calls its poll method; poll returns Poll::Ready(value) when done, or Poll::Pending after arranging for the waker to be called when it is worth polling again.

Specification:
- Countdown::new(n) is a future that returns Poll::Pending n times and then Poll::Ready(total), where total is how many times it was polled (n + 1).
- Each time it returns Pending it must call cx.waker().wake_by_ref() first, saying 'poll me again'. A future that returns Pending without arranging a wake-up is never polled again.
- It works with .await inside an async block like any other future.

Example: Countdown::new(2) is Pending, Pending, then Ready(3), with two wake-ups.

## Hints

- Countdown::new(n) stores left: n and polls: 0. Because the struct holds only numbers it is Unpin, so self.left and self.polls can be changed through the Pin directly.
- In poll: count the poll first. If left is 0, return Poll::Ready(self.polls).
- Otherwise decrease left, call cx.waker().wake_by_ref(), and return Poll::Pending.

## Explanation

This is all an executor such as Tokio sees: a value with a poll method. An async block compiles to a state machine whose poll polls whatever it is awaiting and returns Pending when that does. The waker is the contract that makes this efficient: Tokio does not poll futures in a loop, it waits until a waker is called (by a socket becoming readable, a timer firing, or here by the future itself). That is why returning Pending without arranging a wake-up makes a task hang forever, and why tokio::task::yield_now is implemented exactly like one step of this Countdown.
