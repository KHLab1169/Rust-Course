# A JSON health endpoint

Add a route GET /health that returns {"status":"ok"} with a Content-Type application/json header, and test it with curl -i http://127.0.0.1:7878/health.

## Hints

- Match on the request line with a match on string slices.
- Return the content type as part of the tuple and add a Content-Type header line.
- Each header ends with \r\n, and the headers end with one extra \r\n.

## Explanation

Pulling the routing into a pure respond function means you can unit test it without opening sockets. Health endpoints like this are what load balancers and uptime monitors call.

## Checklist

- Add a route GET /health that returns {"status":"ok"} with a Content-Type application/json header, and test it with curl -i http://127.0.0.1:7878/health
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
