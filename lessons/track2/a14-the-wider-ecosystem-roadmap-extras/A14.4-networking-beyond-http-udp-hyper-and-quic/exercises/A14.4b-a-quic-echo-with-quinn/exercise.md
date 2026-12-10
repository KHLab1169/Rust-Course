# A QUIC echo with quinn

Follow quinn's examples to build an echo server and client on localhost with a self-signed certificate (rcgen). The client opens one bidirectional stream per message. Then measure: send 1,000 small messages over one QUIC connection and over 1,000 new TCP connections, and compare the total time.

## Hints

- quinn's repository has client.rs and server.rs examples to start from.
- rcgen::generate_simple_self_signed(vec!["localhost".into()]) creates a test certificate.
- Use std::time::Instant around each run, in release mode.

## Explanation

Opening streams on one QUIC connection avoids a handshake per message, so it's usually much faster than new TCP connections; reusing one TCP connection would close most of the gap. Measuring it yourself, and explaining why, is the kind of concrete result that stands out in a performance-testing discussion.

## Checklist

- The echo server and client work on localhost
- Messages use one stream each on a single connection
- You measured both cases in release mode and wrote down the numbers and the reason
