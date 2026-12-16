use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type Db = Arc<Mutex<HashMap<String, String>>>;

pub fn execute(db: &Db, line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    assert!(words.len() > 1, "incomplete command");
    let mut map = db.lock().unwrap();
    match words.as_slice() {
        ["SET", key, value] => {
            map.insert(key.to_string(), value.to_string());
            "OK".into()
        }
        ["GET", key] => map.get(*key).cloned().unwrap_or_else(|| "NOT_FOUND".into()),
        ["DEL", key] if map.remove(*key).is_some() => "OK".into(),
        ["DEL", _] => "NOT_FOUND".into(),
        _ => "ERR unknown command".into(),
    }
}

/* The rest of your project, with tokio (this main replaces the one below):

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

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
    let db = Db::default();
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
    c.read_to_string(&mut out).await?;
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
*/

fn main() {
    let db = Db::default();
    for line in ["SET lang rust", "GET lang", "DEL lang", "GET lang"] {
        println!("{line} -> {}", execute(&db, line));
    }
}
