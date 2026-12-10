# Examples for A8.2

## Worked example: A line-based echo server and client in one program

Each connection gets its own lightweight task, so a server can hold thousands of connections on a few threads. into_split gives independent read and write halves. Binding to port 0 lets the OS pick a free port, which is handy in tests.

## Example 1: A line-based echo server and two clients in one program

The accept loop spawned a task per connection, and two clients talked to the server concurrently through `join!`. Each connection split its stream to read lines and write replies, and `next_line` returning `None` would end the handler when a client disconnects. Connection numbers depend on timing, so they are stripped and the replies sorted for stable output.

## Example 2: TCP has no message boundaries

Three separate writes arrived as one run of bytes, "helloworldagain", with nothing marking where each message ended: TCP delivers a byte stream, not messages. Protocols therefore frame their messages, with delimiters like newlines or with length prefixes, which is what codecs automate.
