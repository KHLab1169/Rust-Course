use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// A future that is not ready the first time it is polled.
struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.yielded {
            Poll::Ready("done")
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref(); // "poll me again"
            Poll::Pending
        }
    }
}

async fn steps() -> u32 {
    let a = YieldOnce { yielded: false }.await;
    let b = YieldOnce { yielded: false }.await;
    println!("  inside the async fn: {a}, {b}");
    42
}

fn main() {
    // An executor in its simplest form: poll until Ready, counting the polls.
    let mut task = pin!(steps());
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        match task.as_mut().poll(&mut cx) {
            Poll::Pending => println!("poll {polls}: Pending"),
            Poll::Ready(v) => {
                println!("poll {polls}: Ready({v})");
                break;
            }
        }
    }
}