# Networking beyond HTTP: UDP, hyper and QUIC

Work below and beside HTTP frameworks: UDP sockets in the standard library, hyper as the HTTP engine under axum and reqwest, and QUIC (the transport under HTTP/3) with quinn, including when each is the right tool.

## Idea

HTTP frameworks hide the network, but some tools need to work below or beside them. **UDP** (`std::net::UdpSocket`) sends independent datagrams: no connection, no guarantee of delivery or order, and very low overhead. It suits metrics (StatsD), discovery, games and DNS. **TCP** gives a reliable ordered byte stream, and HTTP/1.1 and HTTP/2 run on it.

**QUIC** combines the two ideas: it runs on UDP but provides reliable, encrypted (TLS 1.3) connections with many independent streams, so one lost packet doesn't stall unrelated requests. HTTP/3 runs on QUIC, and **quinn** is the main Rust implementation, built on Tokio. **hyper** is the HTTP library inside axum and reqwest; you use it directly when building proxies or protocol-level tools.

For testing, the same rules as always apply: bind port 0 for a free port, set read timeouts so a lost packet can't hang a test, and never assume UDP delivery.

## How

- UDP: `UdpSocket::bind("127.0.0.1:0")`, `send_to`, `recv_from`, `set_read_timeout`.
- TCP: `TcpListener` / `TcpStream` (std) or their Tokio versions.
- QUIC: quinn `Endpoint`, `connect`, `open_bi` for a bidirectional stream; certificates via rustls (rcgen for tests).
- hyper directly for proxies; reqwest and axum for everyday clients and servers.

## Common mistakes

**Assuming UDP delivery or order.** Add sequence numbers and retries, or use QUIC.

**No read timeout** on a UDP socket in tests: one lost packet hangs the suite.

**Treating TCP reads as messages.** A read can return part of a message or several messages.

## Key points

- UDP: datagrams, no guarantees, low overhead.
- QUIC (quinn): reliable encrypted streams over UDP; HTTP/3's transport.
- hyper is the engine under axum and reqwest.
- Port 0 and timeouts keep network tests reliable.
