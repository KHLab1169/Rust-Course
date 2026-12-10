pub struct Universe { pub width: usize, pub height: usize, cells: Vec<u8>, next: Vec<u8> }

impl Universe {
    pub fn new(width: usize, height: usize, live: &[(usize, usize)]) -> Self {
        let mut cells = vec![0; width * height];
        for &(r, c) in live { cells[r * width + c] = 1; }
        Universe { width, height, next: cells.clone(), cells }
    }

    fn neighbours(&self, r: usize, c: usize) -> u8 {
        let mut n = 0;
        for dr in [self.height - 1, 0, 1] {
            for dc in [self.width - 1, 0, 1] {
                if (dr, dc) != (0, 0) {
                    n += self.cells[((r + dr) % self.height) * self.width + (c + dc) % self.width];
                }
            }
        }
        n
    }

    pub fn tick(&mut self) {
        for r in 0..self.height {
            for c in 0..self.width {
                let alive = self.cells[r * self.width + c] == 1;
                self.next[r * self.width + c] = match (alive, self.neighbours(r, c)) {
                    (true, 2) | (true, 3) | (false, 3) => 1,
                    _ => 0,
                };
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
    }

    pub fn live(&self) -> Vec<(usize, usize)> {
        (0..self.cells.len()).filter(|&i| self.cells[i] == 1).map(|i| (i / self.width, i % self.width)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_is_still() {
        let block = [(1, 1), (1, 2), (2, 1), (2, 2)];
        let mut u = Universe::new(6, 6, &block);
        u.tick();
        assert_eq!(u.live(), block.to_vec());
    }

    #[test]
    fn blinker_has_period_two() {
        let mut u = Universe::new(5, 5, &[(2, 1), (2, 2), (2, 3)]);
        u.tick();
        assert_eq!(u.live(), vec![(1, 2), (2, 2), (3, 2)]);
        u.tick();
        assert_eq!(u.live(), vec![(2, 1), (2, 2), (2, 3)]);
    }

    #[test]
    fn glider_moves_one_cell_diagonally_every_four_ticks() {
        let glider = [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)];
        let mut u = Universe::new(8, 8, &glider);
        for _ in 0..4 { u.tick(); }
        let shifted: Vec<_> = glider.iter().map(|&(r, c)| (r + 1, c + 1)).collect();
        let mut live = u.live();
        live.sort();
        let mut expected = shifted;
        expected.sort();
        assert_eq!(live, expected);
    }

    #[test]
    fn glider_wraps_around_the_edges() {
        let glider = [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)];
        let mut u = Universe::new(6, 6, &glider);
        for _ in 0..24 { u.tick(); }                      // 6 cells diagonally = a full lap
        let mut live = u.live();
        live.sort();
        assert_eq!(live, { let mut g = glider.to_vec(); g.sort(); g });
    }
}