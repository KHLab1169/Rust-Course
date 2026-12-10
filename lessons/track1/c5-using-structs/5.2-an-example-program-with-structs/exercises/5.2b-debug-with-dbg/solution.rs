#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rects = [
        Rectangle { width: 2, height: 3 },
        Rectangle { width: 4, height: 5 },
        Rectangle { width: 6, height: 1 },
    ];
    let mut total = 0;
    for r in &rects {
        total += dbg!(r.width * r.height);
    }
    println!("total area = {total}");
}