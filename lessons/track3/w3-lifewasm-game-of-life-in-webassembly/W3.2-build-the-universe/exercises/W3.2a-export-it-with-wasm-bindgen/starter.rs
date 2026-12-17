pub struct Universe {
    width: u32,
    height: u32,
    cells: Vec<u8>,
}

fn xorshift(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

impl Universe {
    /// A grid of width by height cells, each 0 (dead) or 1 (alive), filled pseudo-randomly from the seed.
    pub fn new(width: u32, height: u32, seed: u32) -> Universe {
        todo!()
    }

    pub fn width(&self) -> u32 {
        todo!()
    }

    pub fn height(&self) -> u32 {
        todo!()
    }

    /// Where the cells start in memory: JavaScript reads width * height bytes from here.
    pub fn cells_ptr(&self) -> *const u8 {
        todo!()
    }

    pub fn toggle(&mut self, row: u32, col: u32) {
        todo!()
    }

    /// One generation.
    pub fn tick(&mut self) {
        todo!()
    }
}
