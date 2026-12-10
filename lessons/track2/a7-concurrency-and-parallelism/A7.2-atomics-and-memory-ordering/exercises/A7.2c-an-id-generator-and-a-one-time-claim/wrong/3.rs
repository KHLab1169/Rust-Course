use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    pub fn new(start: u64) -> Self {
        IdGen {
            next: AtomicU64::new(start),
        }
    }

    pub fn next(&self) -> u64 {
        // One indivisible read-and-add: no other thread can get the same value.
        self.next.fetch_add(1, Ordering::Relaxed)
    }
}

#[derive(Default)]
pub struct Prize {
    winner: AtomicU32,
}

impl Prize {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn claim(&self, id: u32) -> Result<(), u32> {
        // Write id only if the value is still 0; either way we learn what was there.
        self.winner
            .compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ()).map_err(|_| id)
    }

    pub fn winner(&self) -> Option<u32> {
        match self.winner.load(Ordering::Acquire) {
            0 => None,
            id => Some(id),
        }
    }
}
