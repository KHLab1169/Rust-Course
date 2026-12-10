fn main() {
    let report = String::from("quarterly numbers");
    let send = move || {
        let sent = report;                   // moves the String out of the closure
        println!("sent: {sent}");
    };
    send();
    send();
}