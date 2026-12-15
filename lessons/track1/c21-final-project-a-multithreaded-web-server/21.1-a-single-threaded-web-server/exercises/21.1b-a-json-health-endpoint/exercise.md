# A JSON health endpoint

Add a route GET /health that returns {"status":"ok"} with a Content-Type: application/json header, and write response, which builds the whole HTTP response for a request line. Then try it with curl -i http://127.0.0.1:7878/health.

Specification:
- fn respond(request_line: &str) -> (&'static str, &'static str, String) returns the status, the content type and the body. The routes for / and for everything else are written for you; add "GET /health HTTP/1.1", which returns "200 OK", "application/json" and {"status":"ok"}.
- fn response(request_line: &str) -> String returns "HTTP/1.1 <status>", then a Content-Type header and a Content-Length header with the body's length in bytes, then a blank line, then the body. Each line ends with \r\n.
- handle_connection, written for you, sends response(&line) to the browser.

Examples:
- response("GET /health HTTP/1.1") is "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\n\r\n{\"status\":\"ok\"}".

Edge cases: any other request, such as "GET /nope HTTP/1.1" or "POST /health HTTP/1.1", gets "404 NOT FOUND" with text/html.

## Hints

- Add a match arm for the exact request line "GET /health HTTP/1.1".
- r#"{"status":"ok"}"# writes the JSON without escaping its quotes.
- In response, format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n\r\n{body}", body.len())

## Explanation

Pulling the routing into a pure respond function means you can unit test it without opening sockets. Health endpoints like this are what load balancers and uptime monitors call.
