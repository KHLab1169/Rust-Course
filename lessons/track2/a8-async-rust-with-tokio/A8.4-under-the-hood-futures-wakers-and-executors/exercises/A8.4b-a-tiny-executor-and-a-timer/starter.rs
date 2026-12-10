use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

pub fn block_on<F: Future>(future: F) -> F::Output {
    todo!()
}

pub struct Delay {
    deadline: Instant,
    started: bool,
}

impl Delay {
    pub fn new(duration: Duration) -> Self {
        todo!()
    }
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        todo!()
    }
}
