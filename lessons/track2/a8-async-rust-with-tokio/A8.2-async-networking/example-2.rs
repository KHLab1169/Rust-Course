use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut s, _) = listener.accept().await.unwrap();
        let mut all = Vec::new();
        s.read_to_end(&mut all).await.unwrap();
        String::from_utf8(all).unwrap()
    });
    let mut c = TcpStream::connect(addr).await.unwrap();
    for msg in ["hello", "world", "again"] {
        c.write_all(msg.as_bytes()).await.unwrap();       // three writes...
    }
    drop(c);
    let received = server.await.unwrap();
    println!("server received one undelimited stream: {received:?}");
    println!("framed with newlines it could be split: {:?}", "hello\nworld\nagain\n".lines().collect::<Vec<_>>());
}