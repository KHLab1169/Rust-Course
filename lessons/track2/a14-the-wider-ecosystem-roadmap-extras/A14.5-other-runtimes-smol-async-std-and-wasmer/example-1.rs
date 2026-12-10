use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Pending the first time, Ready the second, like I/O that isn't ready yet.
struct NotYet {
    polled: bool,
}

impl Future for NotYet {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.polled {
            Poll::Ready("data arrived")
        } else {
            self.polled = true;
            cx.waker().wake_by_ref(); // "poll me again"
            Poll::Pending
        }
    }
}

fn main() {
    let mut fut = std::pin::pin!(NotYet { polled: false });
    let mut cx = Context::from_waker(Waker::noop());
    let mut round = 0;
    loop {
        round += 1;
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => {
                println!("poll {round}: ready with {v:?}");
                break;
            }
            Poll::Pending => println!("poll {round}: pending"),
        }
    }
}