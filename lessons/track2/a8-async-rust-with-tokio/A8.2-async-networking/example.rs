use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

async fn handle(stream: TcpStream) -> std::io::Result<()> {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    while let Some(line) = lines.next_line().await? {
        write.write_all(format!("echo: {}\n", line.to_uppercase()).as_bytes()).await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;   // port 0: pick a free port
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            tokio::spawn(handle(stream));                     // one task per connection
        }
    });

    let mut client = TcpStream::connect(addr).await?;
    client.write_all(b"hello\nrust\n").await?;
    client.shutdown().await?;                                 // no more data from us
    let mut reply = String::new();
    tokio::io::AsyncReadExt::read_to_string(&mut client, &mut reply).await?;
    print!("{reply}");
    Ok(())
}