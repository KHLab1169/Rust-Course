fn main() {
    let price: Option<u32> = Some(250);
    let with_tax = price * 115 / 100;
    println!("{with_tax}");
}