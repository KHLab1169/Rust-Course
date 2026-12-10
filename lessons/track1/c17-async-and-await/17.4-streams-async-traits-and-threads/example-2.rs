use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Countdown {
    remaining: u32,
    polls: u32,
}

impl Future for Countdown {
    type Output = String;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<String> {
        self.polls += 1;
        if self.remaining == 0 {
            Poll::Ready(format!("liftoff after {} polls", self.polls))
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();          // ask to be polled again
            Poll::Pending
        }
    }
}

#[tokio::main]
async fn main() {
    let message = Countdown { remaining: 3, polls: 0 }.await;
    println!("{message}");
    let boxed: Pin<Box<dyn Future<Output = String>>> = Box::pin(Countdown { remaining: 1, polls: 0 });
    println!("{}", boxed.await);
}