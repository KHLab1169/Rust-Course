use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    pub fn new(start: u64) -> Self {
        todo!()
    }

    pub fn next(&self) -> u64 {
        todo!()
    }
}

#[derive(Default)]
pub struct Prize {
    winner: AtomicU32,
}

impl Prize {
    pub fn new() -> Self {
        todo!()
    }

    pub fn claim(&self, id: u32) -> Result<(), u32> {
        todo!()
    }

    pub fn winner(&self) -> Option<u32> {
        todo!()
    }
}
