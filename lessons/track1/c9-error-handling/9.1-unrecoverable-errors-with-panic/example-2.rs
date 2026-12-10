fn main() {
    let port: u16 = "8080".parse().expect("port must be a number");
    println!("port {port}");
    let retries: u32 = "three".parse().expect("retries must be a number");
    println!("retries {retries}");
}