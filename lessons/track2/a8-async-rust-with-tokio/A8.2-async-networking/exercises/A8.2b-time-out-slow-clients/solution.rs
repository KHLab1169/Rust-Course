use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

async fn handle(stream: TcpStream) -> std::io::Result<()> {
    let (r, mut w) = stream.into_split();
    let mut lines = BufReader::new(r).lines();
    loop {
        match timeout(Duration::from_secs(5), lines.next_line()).await {
            Ok(Ok(Some(line))) => w.write_all(format!("echo: {line}\n").as_bytes()).await?,
            Ok(Ok(None)) => return Ok(()),  // client closed the connection
            Ok(Err(e)) => return Err(e),
            Err(_) => {
                w.write_all(b"idle for 5s, goodbye\n").await?;
                return Ok(());
            }
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7000").await?;
    println!("try: nc 127.0.0.1 7000");
    loop {
        let (s, _) = listener.accept().await?;
        tokio::spawn(handle(s));
    }
}