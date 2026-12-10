#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale),               // prints and still returns 60
        height: 50,
    };
    dbg!(&rect);                               // borrow: rect stays usable
    let area = rect.width * rect.height;
    println!("area = {area}");
}