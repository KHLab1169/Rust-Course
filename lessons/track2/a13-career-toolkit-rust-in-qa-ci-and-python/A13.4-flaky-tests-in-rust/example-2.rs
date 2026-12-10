use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    // Two tests both binding 127.0.0.1:8080 fail at random when they run at the same time.
    // Binding port 0 asks the operating system for any free port.
    let a = TcpListener::bind("127.0.0.1:0")?;
    let b = TcpListener::bind("127.0.0.1:0")?;
    let (pa, pb) = (a.local_addr()?.port(), b.local_addr()?.port());
    println!("two servers, two different ports: {}", pa != pb && pa != 0 && pb != 0);
    Ok(())
}