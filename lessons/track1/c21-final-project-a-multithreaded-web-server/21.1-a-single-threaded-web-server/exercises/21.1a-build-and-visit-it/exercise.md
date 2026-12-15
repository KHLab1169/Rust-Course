# Build and visit it

Create the hello project with hello.html and 404.html, run it, and open http://127.0.0.1:7878 and http://127.0.0.1:7878/nope in a browser. Then print each request line to the terminal.

## Hints

- The HTML files go in the project folder, next to Cargo.toml.
- Add println!("Request: {request_line}"); in handle_connection.
- Browsers also request /favicon.ico, so you will see extra lines.

## Explanation

Returning early instead of unwrapping the request line keeps the server alive when a browser opens a connection and closes it without sending anything, which happens more than you would think.

## Checklist

- Create the hello project with hello.html and 404.html, run it, and open http://127.0.0.1:7878 and http://127.0.0.1:7878/nope in a browser
- / shows hello.html, and /nope shows 404.html with a 404 status
- The terminal shows a line for each request, including the browser's own for /favicon.ico
- Then print each request line to the terminal
- cargo build shows no warnings
- cargo clippy has nothing to report
