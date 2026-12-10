use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// What the compiler builds from:
//     async fn add_later(x: u32) -> u32 { let y = ready_soon(10).await; x + y }
// written out by hand: an enum with one variant per place the function can be paused.
enum AddLater {
    Start { x: u32 },
    Waiting { x: u32, inner: ReadySoon },
    Done,
}

struct ReadySoon {
    value: u32,
    polled: bool,
}

impl Future for ReadySoon {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.polled {
            return Poll::Ready(self.value);
        }
        self.polled = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

impl Future for AddLater {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        loop {
            match &mut *self {
                AddLater::Start { x } => {
                    let x = *x;
                    *self = AddLater::Waiting { x, inner: ReadySoon { value: 10, polled: false } };
                }
                AddLater::Waiting { x, inner } => match Pin::new(inner).poll(cx) {
                    Poll::Pending => return Poll::Pending, // paused here, state kept in the enum
                    Poll::Ready(y) => {
                        let sum = *x + y;
                        *self = AddLater::Done;
                        return Poll::Ready(sum);
                    }
                },
                AddLater::Done => panic!("polled after completion"),
            }
        }
    }
}

fn main() {
    let mut f = pin!(AddLater::Start { x: 5 });
    let mut cx = Context::from_waker(Waker::noop());
    println!("{:?}", f.as_mut().poll(&mut cx));
    println!("{:?}", f.as_mut().poll(&mut cx));
}