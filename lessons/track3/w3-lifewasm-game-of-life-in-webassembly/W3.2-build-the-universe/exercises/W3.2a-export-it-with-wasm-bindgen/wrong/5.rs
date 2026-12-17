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
        // xorshift never leaves 0, so a seed of 0 would give the same value for every cell
        let mut state = width.max(1);
        let cells = (0..width * height).map(|_| xorshift(&mut state).is_multiple_of(4) as u8).collect();
        Universe { width, height, cells }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Where the cells start in memory: JavaScript reads width * height bytes from here.
    pub fn cells_ptr(&self) -> *const u8 {
        self.cells.as_ptr()
    }

    pub fn toggle(&mut self, row: u32, col: u32) {
        let i = (row * self.width + col) as usize;
        self.cells[i] ^= 1;
    }

    /// One generation, on a grid that wraps round at the edges.
    pub fn tick(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        let old = &self.cells;
        let next: Vec<u8> = (0..w * h)
            .map(|i| {
                let (r, c) = (i / w, i % w);
                let mut n = 0;
                for dr in [h - 1, 0, 1] {
                    for dc in [w - 1, 0, 1] {
                        if dr != 0 || dc != 0 {
                            n += old[((r + dr) % h) * w + (c + dc) % w];
                        }
                    }
                }
                matches!((old[i], n), (1, 2) | (1, 3) | (0, 3)) as u8
            })
            .collect();
        self.cells = next;
    }
}

/* The rest of your project, with wasm-bindgen (src/lib.rs: the same code with the attributes, and a native test):

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Universe { width: u32, height: u32, cells: Vec<u8> }

fn xorshift(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

#[wasm_bindgen]
impl Universe {
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32, seed: u32) -> Universe {
        let mut s = seed.max(1);
        let cells = (0..width * height).map(|_| xorshift(&mut s).is_multiple_of(4) as u8).collect();
        Universe { width, height, cells }
    }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn cells_ptr(&self) -> *const u8 { self.cells.as_ptr() }
    pub fn toggle(&mut self, row: u32, col: u32) {
        let i = (row * self.width + col) as usize;
        self.cells[i] ^= 1;
    }
    pub fn tick(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        let old = &self.cells;
        let next: Vec<u8> = (0..w * h)
            .map(|i| {
                let (r, c) = (i / w, i % w);
                let mut n = 0;
                for dr in [h - 1, 0, 1] {
                    for dc in [w - 1, 0, 1] {
                        if dr != 0 || dc != 0 {
                            n += old[((r + dr) % h) * w + (c + dc) % w];
                        }
                    }
                }
                matches!((old[i], n), (1, 2) | (1, 3) | (0, 3)) as u8
            })
            .collect();
        self.cells = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_seed_and_toggle() {
        let a = Universe::new(16, 16, 42);
        let b = Universe::new(16, 16, 42);
        assert_eq!(a.cells, b.cells);
        let mut u = Universe::new(4, 4, 7);
        let before = u.cells[5];
        u.toggle(1, 1);
        assert_ne!(u.cells[5], before);
    }
}
*/
