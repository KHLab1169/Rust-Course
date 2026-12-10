use std::net::UdpSocket;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let a = UdpSocket::bind("127.0.0.1:0")?;
    let b = UdpSocket::bind("127.0.0.1:0")?;
    b.set_read_timeout(Some(Duration::from_secs(2)))?;
    for msg in ["one", "two", "three"] {
        a.send_to(msg.as_bytes(), b.local_addr()?)?;
    }
    let mut buf = [0u8; 64];
    for _ in 0..3 {
        let (n, _) = b.recv_from(&mut buf)?;
        println!("datagram of {n} bytes: {}", String::from_utf8_lossy(&buf[..n]));
    }
    Ok(())
}