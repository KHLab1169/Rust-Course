# Examples for A14.4

## Worked example: A UDP round trip on localhost

UDP sends independent datagrams with no delivery or ordering guarantee, which suits metrics, games and discovery protocols. QUIC builds reliability, encryption (TLS 1.3) and multiple streams on top of UDP; quinn implements it on Tokio, and it's what HTTP/3 runs on. hyper is the HTTP implementation inside axum and reqwest: you reach for it directly only for proxies or unusual servers.

## Example 1: Datagrams keep their boundaries

Each `recv_from` returns exactly one datagram, so message boundaries survive; with TCP the three writes could arrive as one read of "onetwothree", which is why TCP protocols need framing (a length prefix or a delimiter). On localhost these arrive in order, but across a real network UDP may drop or reorder them.
