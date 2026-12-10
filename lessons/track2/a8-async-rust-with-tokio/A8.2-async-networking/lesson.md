# Async networking

A TCP echo server with TcpListener and one task per connection, a client with TcpStream, splitting streams into reader and writer halves, framing lines with BufReader, and timeouts.

## Idea

Async shines for network services. **`tokio::net::TcpListener::bind(addr).await`** opens a listening socket, and `listener.accept().await` waits for the next connection, returning a `TcpStream` and the client's address. The idiomatic server **spawns one task per connection**, so thousands of mostly idle connections cost little memory.

Reading and writing use the `AsyncReadExt`/`AsyncWriteExt` traits (`read`, `write_all`, `read_to_end`). For line-based protocols, wrap the read half in **`BufReader`** and use `.lines()` (`next_line().await` returns `Ok(Some(line))`, or `Ok(None)` when the client disconnects). **`stream.into_split()`** (or `split` for borrowed halves) separates the read and write halves so a task can read while another writes.

Clients use **`TcpStream::connect(addr).await`**. Real protocols need **framing**: TCP is a byte stream with no message boundaries, so messages are delimited by newlines, length prefixes or a format's own structure. For anything beyond simple line protocols, `tokio_util::codec` provides framing (`LinesCodec`, `LengthDelimitedCodec`), and higher-level crates (hyper, axum, tonic) build HTTP and gRPC on top.

## How

- `let listener = TcpListener::bind("127.0.0.1:0").await?;` `let (socket, addr) = listener.accept().await?;`
- One task per connection: `tokio::spawn(handle(socket))`.
- `let (r, mut w) = socket.into_split();` `BufReader::new(r).lines()`.
- `next_line().await` → `Ok(None)` when the peer disconnects.
- Frame messages: newline, length prefix, or `tokio_util::codec`.

## Common mistakes

**Handling connections sequentially in the accept loop.** One slow client blocks all others. Spawn a task each.

**Assuming one `read` equals one message.** TCP has no boundaries; frame your protocol.

**Ignoring write errors.** The client may have gone; stop the handler cleanly.

## Key points

- `TcpListener::accept` in a loop, one spawned task per connection.
- Split streams into read and write halves; BufReader for lines.
- `next_line` returning `None` means the peer disconnected.
- Frame messages explicitly; TCP is a byte stream.
