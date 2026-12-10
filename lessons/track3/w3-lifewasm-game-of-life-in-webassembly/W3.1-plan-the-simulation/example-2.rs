struct Universe { width: u32, height: u32, cells: Vec<u8> }

impl Universe {
    fn cells_ptr(&self) -> *const u8 { self.cells.as_ptr() }      // exported to JS in the wasm build
    fn width(&self) -> u32 { self.width }
    fn height(&self) -> u32 { self.height }
}

fn main() {
    let mut u = Universe { width: 8, height: 2, cells: vec![0; 16] };
    for i in [1, 2, 3, 9, 10, 11] { u.cells[i] = 1; }
    // In the browser:
    //   const cells = new Uint8Array(memory.buffer, universe.cells_ptr(), width * height);
    //   const alive = cells[row * width + col] === 1;
    let len = (u.width() * u.height()) as usize;
    let view = unsafe { std::slice::from_raw_parts(u.cells_ptr(), len) };   // the same view, from Rust
    for row in view.chunks(u.width() as usize) {
        println!("{}", row.iter().map(|&c| if c == 1 { "■" } else { "·" }).collect::<String>());
    }
    println!("{} bytes shared, {} alive, no copying", view.len(), view.iter().filter(|&&c| c == 1).count());
}