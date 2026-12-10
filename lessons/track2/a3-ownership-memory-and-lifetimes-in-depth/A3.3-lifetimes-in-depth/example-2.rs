fn keep_forever<T: std::fmt::Debug + Send + 'static>(value: T) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || println!("{value:?}"))
}

fn main() {
    let name = String::from("Ferris");
    let borrowed: &str = &name;
    keep_forever(borrowed).join().unwrap();
}