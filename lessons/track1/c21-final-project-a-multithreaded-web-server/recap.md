# Recap: Final project: a multithreaded web server

## Summary

- TcpListener::bind and incoming accept connections; BufReader reads the request line by line.
- An HTTP response is a status line, headers ending in a blank line, then the body.
- A single-threaded server blocks on slow requests; a fixed-size thread pool fixes that safely.
- Workers share one receiver through Arc<Mutex<Receiver<Job>>>; jobs are Box<dyn FnOnce() + Send + 'static>.
- Drop for the pool closes the channel first, then joins every worker, giving a graceful shutdown.

## Functions

| Call | What it does |
| --- | --- |
| TcpListener::bind("127.0.0.1:7878") | Listen for TCP connections. |
| listener.incoming() | Iterate over incoming connections. |
| BufReader::new(&stream).lines() | Read text lines from a stream. |
| stream.write_all(bytes) | Send the whole response. |
| type Job = Box<dyn FnOnce() + Send + 'static> | A boxed job a thread can run once. |
| self.sender.take() | Move the sender out to drop it during shutdown. |
| workers.drain(..) | Move every worker out of the Vec to join it. |

## Next

You have finished the book. Track 2 deepens each topic the way roadmap.sh/rust lays it out, and Track 3 builds portfolio projects.

## Explore further

- Serve static files from a folder, with the right Content-Type for each extension.
- Rebuild the server with Tokio or axum (Track 2, A12) and compare the code size.

## Repository

rust-thread-pool-server

## For your CV

- Implemented an HTTP/1.1 server in Rust from raw TCP sockets with a custom thread pool, graceful shutdown and a companion load-testing client.
