use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("Listening on http://127.0.0.1:7878");
    for stream in listener.incoming() {
        handle_connection(stream.unwrap());
    }
}

fn handle_connection(mut stream: TcpStream) {
    let request_line = match BufReader::new(&stream).lines().next() {
        Some(Ok(line)) => line,
        _ => return, // the browser closed the connection early
    };
    println!("Request: {request_line}");
    let (status, file) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };
    let body = fs::read_to_string(file).unwrap_or_else(|_| format!("<h1>{file} not found on disk</h1>"));
    let response = format!("{status}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    let _ = stream.write_all(response.as_bytes());
}