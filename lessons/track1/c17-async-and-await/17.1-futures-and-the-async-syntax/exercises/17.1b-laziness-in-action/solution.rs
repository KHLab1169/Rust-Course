#[tokio::main]
async fn main() {
    let f = async {
        println!("running f");
        42
    };
    println!("before await");
    println!("f returned {}", f.await);

    let g = async {
        println!("running g"); // never printed
    };
    drop(g);
    println!("g was dropped without running");
}