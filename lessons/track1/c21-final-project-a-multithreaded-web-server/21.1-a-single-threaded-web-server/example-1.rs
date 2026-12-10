use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle(mut stream: TcpStream) {
    let request_line = BufReader::new(&stream).lines().next().unwrap().unwrap();
    let (status, body) = match request_line.as_str() {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "<h1>Hello!</h1><p>Hi from Rust</p>"),
        _ => ("HTTP/1.1 404 NOT FOUND", "<h1>Oops!</h1><p>Sorry, I don't know what you asked for.</p>"),
    };
    let response = format!("{status}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{body}", body.len());
    stream.write_all(response.as_bytes()).unwrap();
}

fn get(addr: std::net::SocketAddr, path: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();        // port 0: any free port
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        for stream in listener.incoming().take(2) {                    // serve two requests, then stop
            handle(stream.unwrap());
        }
    });
    for path in ["/", "/missing"] {
        let response = get(addr, path);
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        println!("GET {path:9} -> {} | body: {body}", head.lines().next().unwrap());
    }
    server.join().unwrap();
}