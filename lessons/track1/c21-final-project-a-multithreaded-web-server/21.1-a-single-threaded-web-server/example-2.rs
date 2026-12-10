use std::net::TcpListener;

fn main() {
    let first = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let taken = first.local_addr().unwrap();
    println!("first listener bound to a port chosen by the OS: {}", taken.port() > 0);
    match TcpListener::bind(taken) {
        Ok(_) => println!("unexpectedly bound twice"),
        Err(e) => println!("second bind failed: {} ({:?})", e, e.kind()),
    }
}