fn parse_rle(rle: &str) -> Vec<(usize, usize)> {
    let (mut live, mut row, mut col, mut run) = (Vec::new(), 0, 0, 0usize);
    for ch in rle.chars() {
        match ch {
            '0'..='9' => run = run * 10 + ch.to_digit(10).unwrap() as usize,
            'b' | 'o' | '$' => {
                let n = run.max(1);
                match ch {
                    'b' => col += n,
                    'o' => { for k in 0..n { live.push((row, col + k)); } col += n; }
                    _ => { row += n; col = 0; }
                }
                run = 0;
            }
            '!' => break,
            _ => {}
        }
    }
    live
}

fn step(cells: &[u8], next: &mut [u8], w: usize, h: usize) {
    for r in 0..h {
        for c in 0..w {
            let mut n = 0;
            for dr in [h - 1, 0, 1] { for dc in [w - 1, 0, 1] {
                if (dr, dc) != (0, 0) { n += cells[((r + dr) % h) * w + (c + dc) % w]; }
            } }
            next[r * w + c] = matches!((cells[r * w + c], n), (1, 2) | (_, 3)) as u8;
        }
    }
}

fn main() {
    let (w, h) = (10, 6);
    let mut cells = vec![0u8; w * h];
    let mut next = cells.clone();
    for (r, c) in parse_rle("bo$2bo$3o!") {                 // a glider in RLE
        cells[(r + 1) * w + c + 1] = 1;                     // inserted at row 1, column 1
    }
    for generation in [0, 4] {
        if generation == 4 {
            for _ in 0..4 {
                step(&cells, &mut next, w, h);
                std::mem::swap(&mut cells, &mut next);         // no allocation per tick
            }
        }
        println!("generation {generation}:");
        for row in cells.chunks(w) {
            println!("  {}", row.iter().map(|&c| if c == 1 { '■' } else { '·' }).collect::<String>());
        }
    }
}