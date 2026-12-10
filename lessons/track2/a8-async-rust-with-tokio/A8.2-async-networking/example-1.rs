use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

async fn handle(socket: TcpStream, id: usize) {
    let (reader, mut writer) = socket.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let reply = match line.as_str() {
            "PING" => "PONG".to_string(),
            l if l.starts_with("ECHO ") => l[5..].to_uppercase(),
            _ => format!("ERR unknown command {line:?}"),
        };
        if writer.write_all(format!("[conn {id}] {reply}\n").as_bytes()).await.is_err() {
            break;
        }
    }
}

async fn client(addr: std::net::SocketAddr, commands: &[&str]) -> Vec<String> {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let mut replies = Vec::new();
    for cmd in commands {
        writer.write_all(format!("{cmd}\n").as_bytes()).await.unwrap();
        replies.push(lines.next_line().await.unwrap().unwrap());
    }
    replies
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for id in 1.. {
            let (socket, _) = listener.accept().await.unwrap();
            tokio::spawn(handle(socket, id));           // one task per connection
        }
    });
    let (a, b) = tokio::join!(client(addr, &["PING", "ECHO hello"]), client(addr, &["ECHO tokio", "DANCE"]));
    let mut all = a.into_iter().chain(b).collect::<Vec<_>>();
    all.sort_by_key(|s| s.split("] ").nth(1).unwrap_or("").to_string());
    for line in all {
        println!("{}", line.split("] ").nth(1).unwrap());
    }
}