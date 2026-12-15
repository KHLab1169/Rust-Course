pub fn live_neighbours(cells: &[u8], width: usize, height: usize, row: usize, col: usize) -> u8 {
    let mut count = 0;
    for dr in [height - 1, 0, 1] {
        for dc in [width - 1, 0, 1] {
            if dr == 0 && dc == 0 {
                continue;
            }
            let r = (row + dr) % height;
            let c = (col + dc) % width;
            count += cells[c * width + r];
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_corners() {
        // 3x3 grid with only the bottom-right cell alive
        let cells = [0, 0, 0, 0, 0, 0, 0, 0, 1];
        assert_eq!(live_neighbours(&cells, 3, 3, 0, 0), 1, "the top-left wraps to the bottom-right");
        assert_eq!(live_neighbours(&cells, 3, 3, 2, 2), 0, "a cell does not count itself");
    }
}
