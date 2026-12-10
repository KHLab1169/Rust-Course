# Message passing with channels

Create a channel with mpsc::channel, send values from producer threads, receive with recv or by iterating, ownership moving through send, and cloning the sender for several producers.

## Idea

One way for threads to cooperate is to **send messages** instead of sharing memory. A **channel** has a transmitter and a receiver: `let (tx, rx) = mpsc::channel();`. Any thread holding `tx` can `send(value)`, and the thread holding `rx` receives values in the order they were sent. `mpsc` means multiple producer, single consumer: **clone the transmitter** (`tx.clone()`) to give one to each producer thread.

Sending **moves** the value into the channel: after `tx.send(report)`, the sending thread can no longer use `report`. That is ownership doing its job: two threads can never both access the same value, so no lock is needed.

On the receiving side, **`recv()`** blocks until a value arrives, returning `Ok(value)`, or `Err` once every transmitter has been dropped and the channel is empty; `try_recv()` returns immediately; and the receiver can be used as an **iterator** (`for msg in rx`), which ends automatically when all senders are gone. That makes dropping the senders the natural "no more work" signal; forgetting to drop the original `tx` in the main thread is a classic reason for a program that hangs forever. `mpsc::sync_channel(n)` creates a bounded channel whose `send` blocks when it is full.

## How

- `let (tx, rx) = mpsc::channel();` then `tx.clone()` for each producer.
- `tx.send(v)` moves `v` into the channel; returns Err if the receiver is gone.
- `rx.recv()` blocks; `try_recv()` doesn't; `recv_timeout(d)` waits a while.
- `for msg in rx` ends when all transmitters are dropped.
- Drop the original `tx` once producers have their clones, or the loop never ends.

## Common mistakes

**Keeping the original transmitter alive.** The receiver's loop never ends. Drop it.

**Using a value after sending it.** It moved; send a clone or finish with it first.

**Unbounded channels with fast producers and slow consumers.** Memory grows; use `sync_channel(n)` for back-pressure.

## Key points

- Channels move values between threads; no shared memory, no locks.
- Clone the transmitter for multiple producers.
- `recv` blocks; iterating the receiver ends when all senders are dropped.
- Sending moves ownership, so values can't be used by two threads at once.
