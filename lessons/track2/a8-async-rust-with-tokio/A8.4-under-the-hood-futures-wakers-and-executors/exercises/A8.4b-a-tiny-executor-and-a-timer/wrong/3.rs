use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Wakes the thread that is running block_on.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            // Sleep until a waker unparks us. park can also return early (a spurious wake-up);
            // that only costs one extra poll.
            Poll::Pending => thread::park(),
        }
    }
}

pub struct Delay {
    deadline: Instant,
    started: bool,
}

impl Delay {
    pub fn new(duration: Duration) -> Self {
        Delay {
            deadline: Instant::now() + duration,
            started: false,
        }
    }
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.started && Instant::now() >= self.deadline {
            return Poll::Ready(());
        }
        if !self.started {
            self.started = true;
            let (deadline, waker) = (self.deadline, cx.waker().clone());
            thread::spawn(move || {
                thread::sleep(deadline.saturating_duration_since(Instant::now()));
                waker.wake();
            });
        }
        Poll::Pending
    }
}
