# Practice: Parse a request, build a response

Write the HTTP pieces of the book's web server as testable functions.

Specification:
- parse_request_line(line) returns Some((method, path)) for a line like "GET /hello HTTP/1.1", borrowing from line, or None if it doesn't have exactly three parts or the last part doesn't start with "HTTP/".
- response(status: u16, body: &str) -> String returns "HTTP/1.1 STATUS REASON\r\nContent-Length: N\r\n\r\nBODY", with the reason "OK" for 200, "Not Found" for 404 and "Internal Server Error" otherwise. N is the body length in bytes.

Examples:
- parse_request_line("GET / HTTP/1.1") returns Some(("GET", "/"))
- response(200, "hi") is "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi"

Edge cases: the length of "é" is 2 bytes.

## Hints

- Split the line on whitespace and match the parts with a slice pattern.
- HTTP lines end with \r\n, and an empty line separates headers from the body.
- Content-Length counts bytes, which is what str::len gives.

## Explanation

Pulling parsing and formatting out of handle_connection means they can be tested without opening a socket. Content-Length in bytes matters: a browser reading a character count would stop early on any non-ASCII text.
