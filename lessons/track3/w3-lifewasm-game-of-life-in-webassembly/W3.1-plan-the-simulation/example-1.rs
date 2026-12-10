struct Grid { width: usize, height: usize, cells: Vec<u8> }

impl Grid {
    fn index(&self, row: usize, col: usize) -> usize { row * self.width + col }

    fn live_neighbours(&self, row: usize, col: usize) -> u8 {
        let mut count = 0;
        for dr in [self.height - 1, 0, 1] {
            for dc in [self.width - 1, 0, 1] {
                if dr == 0 && dc == 0 { continue; }
                let r = (row + dr) % self.height;              // wraps: row 0 - 1 becomes the last row
                let c = (col + dc) % self.width;
                count += self.cells[self.index(r, c)];
            }
        }
        count
    }
}

fn main() {
    let (w, h) = (5, 4);
    let mut g = Grid { width: w, height: h, cells: vec![0; w * h] };
    for (r, c) in [(0, 0), (0, 4), (3, 0), (3, 4)] {               // one live cell in each corner
        let i = g.index(r, c);
        g.cells[i] = 1;
    }
    for r in 0..h {
        let row: String = (0..w).map(|c| if g.cells[g.index(r, c)] == 1 { '#' } else { '.' }).collect();
        let counts: Vec<u8> = (0..w).map(|c| g.live_neighbours(r, c)).collect();
        println!("{row}   neighbours {counts:?}");
    }
    println!("cell (1, 2) lives at index {} of {}", g.index(1, 2), g.cells.len());
}