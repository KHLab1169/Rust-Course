use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {
    left: u32,
    polls: u32,
}

impl Countdown {
    pub fn new(n: u32) -> Self {
        Countdown { left: n, polls: 0 }
    }
}

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // Countdown holds only numbers, so it is Unpin and we can change it through the Pin.
        self.polls += 1;
        if self.left <= 1 {
            return Poll::Ready(self.polls);
        }
        self.left -= 1;
        cx.waker().wake_by_ref(); // not done yet: ask to be polled again
        Poll::Pending
    }
}
