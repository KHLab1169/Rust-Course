use std::net::UdpSocket;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    // Port 0: let the operating system pick free ports, as tests should.
    let server = UdpSocket::bind("127.0.0.1:0")?;
    let client = UdpSocket::bind("127.0.0.1:0")?;
    server.set_read_timeout(Some(Duration::from_secs(2)))?;
    client.set_read_timeout(Some(Duration::from_secs(2)))?;

    client.send_to(b"ping 1", server.local_addr()?)?;

    let mut buf = [0u8; 512];
    let (n, from) = server.recv_from(&mut buf)?;
    let msg = String::from_utf8_lossy(&buf[..n]).to_string();
    println!("server got {msg:?}");
    server.send_to(msg.replace("ping", "pong").as_bytes(), from)?;

    let (n, _) = client.recv_from(&mut buf)?;
    println!("client got {:?}", String::from_utf8_lossy(&buf[..n]));
    println!("UDP has no connection: each datagram is addressed separately");
    Ok(())
}