#[tokio::main]
async fn main() {
    let names = vec![String::from("ada"), String::from("ben")];
    let handle = tokio::spawn(async {
        println!("{}", names.len());
    });
    handle.await.unwrap();
}