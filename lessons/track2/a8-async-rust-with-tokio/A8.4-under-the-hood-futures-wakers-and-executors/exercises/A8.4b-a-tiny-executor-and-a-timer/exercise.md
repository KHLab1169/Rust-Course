# A tiny executor and a timer

Write the two halves of an async runtime: an executor that runs a future to completion without wasting CPU, and a timer future that wakes it from another thread.

Specification:
- block_on(future) polls the future until it is Ready and returns its output. Between polls the thread sleeps with std::thread::park(); the waker it passes in unparks that thread (implement std::task::Wake for a small struct holding a std::thread::Thread). It must not poll in a busy loop.
- Delay::new(duration) is a future that completes after the duration. On its first Pending it starts one helper thread that sleeps until the deadline and then calls the waker. A zero duration is ready on the first poll.

Example: block_on(async { Delay::new(Duration::from_millis(20)).await; 7 }) returns 7 after about 20 ms, polling the future only about twice.

## Hints

- struct ThreadWaker(Thread); impl Wake for ThreadWaker { fn wake(self: Arc<Self>) { self.0.unpark(); } }. Waker::from(Arc::new(ThreadWaker(thread::current()))) turns it into a Waker.
- block_on: pin the future with pin!, build a Context from the waker, then loop: Ready returns the value, Pending calls thread::park().
- Delay::poll: if now >= deadline return Ready. Otherwise, only the first time, clone cx.waker() into a spawned thread that sleeps until the deadline and calls waker.wake(); then return Pending.

## Explanation

These forty lines are a real, if minimal, async runtime. Tokio's current-thread runtime has the same shape: poll the task, and when it is Pending go to sleep until a waker fires, except that Tokio sleeps in the operating system's event queue (epoll, kqueue, IOCP) so that one thread can wait on thousands of sockets and timers at once, instead of starting a thread per timer as Delay does. A production timer also re-registers the waker if a later poll brings a different one; tokio::time::Sleep does. Busy polling would pass a correctness test and use a whole CPU core while waiting, which is why the poll-count test is there.
