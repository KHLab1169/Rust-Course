use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn respond(request_line: &str) -> (&'static str, &'static str, String) {
    match request_line {
        "GET / HTTP/1.1" => ("200 OK", "text/html", "<h1>Hello!</h1>".to_string()),
        "GET /health HTTP/1.1" => ("200 OK", "application/json", r#"{"status":"ok"}"#.to_string()),
        _ => ("404 NOT FOUND", "text/html", "<h1>Not found</h1>".to_string()),
    }
}

fn handle_connection(mut stream: TcpStream) {
    let Some(Ok(line)) = BufReader::new(&stream).lines().next() else { return };
    let (status, ctype, body) = respond(&line);
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    for stream in listener.incoming().flatten() {
        handle_connection(stream);
    }
}
// $ curl -i http://127.0.0.1:7878/health
// HTTP/1.1 200 OK
// Content-Type: application/json
// Content-Length: 15
//
// {"status":"ok"}