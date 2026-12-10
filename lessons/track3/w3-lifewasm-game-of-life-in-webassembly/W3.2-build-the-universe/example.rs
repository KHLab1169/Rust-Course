pub struct Universe { width: usize, height: usize, cells: Vec<u8> }

impl Universe {
    pub fn from_pattern(width: usize, height: usize, live: &[(usize, usize)]) -> Self {
        let mut cells = vec![0; width * height];
        for &(r, c) in live { cells[r * width + c] = 1; }
        Universe { width, height, cells }
    }

    fn neighbours(&self, row: usize, col: usize) -> u8 {
        let (w, h) = (self.width, self.height);
        let mut n = 0;
        for dr in [h - 1, 0, 1] {
            for dc in [w - 1, 0, 1] {
                if dr == 0 && dc == 0 { continue; }
                n += self.cells[((row + dr) % h) * w + (col + dc) % w];
            }
        }
        n
    }

    pub fn tick(&mut self) {
        let mut next = self.cells.clone();
        for r in 0..self.height {
            for c in 0..self.width {
                let i = r * self.width + c;
                next[i] = match (self.cells[i], self.neighbours(r, c)) {
                    (1, 2) | (1, 3) | (0, 3) => 1,
                    _ => 0,
                };
            }
        }
        self.cells = next;
    }

    pub fn live(&self) -> Vec<(usize, usize)> {
        (0..self.cells.len()).filter(|&i| self.cells[i] == 1).map(|i| (i / self.width, i % self.width)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blinker_oscillates() {
        let mut u = Universe::from_pattern(5, 5, &[(2, 1), (2, 2), (2, 3)]);
        u.tick();
        assert_eq!(u.live(), vec![(1, 2), (2, 2), (3, 2)]);
        u.tick();
        assert_eq!(u.live(), vec![(2, 1), (2, 2), (2, 3)]);
    }

    #[test]
    fn glider_moves_diagonally() {
        let start = [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)];
        let mut u = Universe::from_pattern(8, 8, &start);
        for _ in 0..4 { u.tick(); }
        let mut moved: Vec<_> = start.iter().map(|&(r, c)| (r + 1, c + 1)).collect();
        moved.sort();
        assert_eq!(u.live(), moved);
    }
}