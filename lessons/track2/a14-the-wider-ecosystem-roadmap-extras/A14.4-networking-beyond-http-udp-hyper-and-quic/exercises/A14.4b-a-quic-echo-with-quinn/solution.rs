// Outline of the measurement (full quinn setup follows its examples):
//
// let start = Instant::now();
// for i in 0..1000 {
//     let (mut send, mut recv) = connection.open_bi().await?;
//     send.write_all(format!("msg {i}").as_bytes()).await?;
//     send.finish()?;
//     let reply = recv.read_to_end(1024).await?;
//     assert_eq!(reply, format!("msg {i}").as_bytes());
// }
// println!("QUIC, one connection: {:?}", start.elapsed());
//
// let start = Instant::now();
// for i in 0..1000 {
//     let mut tcp = TcpStream::connect(addr).await?;   // a new handshake every time
//     tcp.write_all(format!("msg {i}").as_bytes()).await?;
//     ...
// }
// println!("TCP, new connection each time: {:?}", start.elapsed());