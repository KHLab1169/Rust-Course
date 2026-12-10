use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn one_request() -> std::io::Result<Duration> {
    let start = Instant::now();
    let mut s = TcpStream::connect("127.0.0.1:7878")?;
    s.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut body = String::new();
    s.read_to_string(&mut body)?;
    Ok(start.elapsed())
}

fn main() {
    let (tx, rx) = mpsc::channel();
    for _ in 0..20 {
        let tx = tx.clone();
        thread::spawn(move || {
            let _ = tx.send(one_request());
        });
    }
    drop(tx);
    let times: Vec<Duration> = rx.iter().filter_map(Result::ok).collect();
    let slowest = times.iter().max().copied().unwrap_or_default();
    println!("{} ok, slowest {:?}", times.len(), slowest);
}