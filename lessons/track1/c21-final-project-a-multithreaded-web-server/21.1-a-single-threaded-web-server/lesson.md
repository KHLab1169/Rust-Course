# A single-threaded web server

Listen on a port with TcpListener, read an HTTP request line with BufReader, write a valid response with a status line, headers and an HTML body, and route / versus everything else.

## Idea

The final project builds a web server from scratch with only the standard library, which shows what frameworks do underneath. HTTP runs over **TCP**: a client opens a connection, sends a text **request**, and the server sends back a text **response**. `TcpListener::bind("127.0.0.1:7878")` claims a port, and `listener.incoming()` yields a `TcpStream` for each connection.

An HTTP request starts with a **request line**, `GET /index.html HTTP/1.1`, followed by headers and a blank line. Wrapping the stream in a `BufReader` and reading lines until the empty one gives you the request; often only the first line matters for routing. A response starts with a **status line**, `HTTP/1.1 200 OK`, then headers such as `Content-Length` (how many bytes of body follow), a blank line, and the body. Every line ends with `\r\n`.

The first version serves `hello.html` for `GET /` and a 404 page for everything else, choosing the status line and file with a `match` on the request line. It handles one connection at a time, and binding can fail (for example when the port is already in use, or a port below 1024 needs administrator rights), so real code handles that error instead of unwrapping.

## How

- `let listener = TcpListener::bind(addr)?;` `for stream in listener.incoming()`.
- Read the request line: `BufReader::new(&stream).lines().next()`.
- Response: status line, `Content-Length: N`, blank line, body; lines end with `\r\n`.
- Route with `match request_line.as_str() { "GET / HTTP/1.1" => ..., _ => 404 }`.
- Write with `stream.write_all(response.as_bytes())`.

## Common mistakes

**Forgetting `Content-Length` or the blank line.** Browsers wait or show garbage. Follow the format exactly, with `\r\n`.

**Reading the whole request before responding.** Read up to the blank line; the body comes after.

**Unwrapping `bind`.** Ports may be in use or need privileges; report the error.

## Key points

- `TcpListener::bind` and `incoming()` accept TCP connections.
- An HTTP request starts with a request line; read it with a BufReader.
- A response is a status line, headers, a blank line and a body.
- Route by matching on the request line; handle bind errors.
