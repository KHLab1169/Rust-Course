fn consume(data: Vec<u8>) -> usize {
    data.len()                          // `data` is dropped (and freed) here
}

fn main() {
    let payload = vec![1, 2, 3];
    let n = consume(payload);
    println!("{n} bytes; first is {}", payload[0]);
}