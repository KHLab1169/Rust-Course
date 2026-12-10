use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

type Db = Arc<Mutex<HashMap<String, String>>>;

fn execute(db: &Db, line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut map = db.lock().unwrap();
    match words.as_slice() {
        ["SET", k, v] => {
            map.insert(k.to_string(), v.to_string());
            "OK".into()
        }
        ["GET", k] => map.get(*k).cloned().unwrap_or_else(|| "NOT_FOUND".into()),
        ["DEL", k] => if map.remove(*k).is_some() { "OK".into() } else { "NOT_FOUND".into() },
        _ => "ERR unknown command".into(),
    }
}

async fn handle(stream: TcpStream, db: Db) -> std::io::Result<()> {
    let (r, mut w) = stream.into_split();
    let mut lines = BufReader::new(r).lines();
    while let Some(line) = lines.next_line().await? {
        let reply = execute(&db, &line); // lock released before the await below
        w.write_all(format!("{reply}\n").as_bytes()).await?;
    }
    Ok(())
}

async fn start() -> std::io::Result<std::net::SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let db: Db = Arc::new(Mutex::new(HashMap::new()));
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            tokio::spawn(handle(s, Arc::clone(&db)));
        }
    });
    Ok(addr)
}

async fn send(addr: std::net::SocketAddr, cmds: &str) -> std::io::Result<String> {
    let mut c = TcpStream::connect(addr).await?;
    c.write_all(cmds.as_bytes()).await?;
    c.shutdown().await?;
    let mut out = String::new();
    tokio::io::AsyncReadExt::read_to_string(&mut c, &mut out).await?;
    Ok(out)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = start().await?;
    print!("{}", send(addr, "SET lang rust\nGET lang\nDEL lang\nGET lang\n").await?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn shared_between_connections() {
        let addr = start().await.unwrap();
        send(addr, "SET a 1\n").await.unwrap();
        assert_eq!(send(addr, "GET a\n").await.unwrap(), "1\n");
    }
}