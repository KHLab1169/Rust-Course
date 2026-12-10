# Examples for 21.1

## Worked example: Serving hello.html and a 404 page

HTTP is plain text over TCP. A response is a status line, headers, a blank line (\r\n\r\n) and the body; Content-Length tells the browser where the body ends. Port 7878 needs no admin rights. This server handles one connection at a time, which the next lesson shows is a problem.

## Example 1: A server and a client in one program

The server read only the request line and matched on it to pick a status and body, then wrote a response with a correct `Content-Length`. A client in the same program sent two raw HTTP requests, so the whole exchange is visible: 200 for `/` and 404 for anything else. Binding to port 0 lets the operating system choose a free port.

## Example 2: Binding can fail, so handle it

Binding the same address twice fails with `AddrInUse`, the same error you get when another program already uses your port. A real server reports this clearly (and exits with an error) instead of crashing on `unwrap`.
