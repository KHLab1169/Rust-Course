// Broken version (does not compile):
//     println!("City: Montreal);
// rustc reports: error: unterminated double quote string
//   --> hello.rs:3:14
// Fixed version:
fn main() {
    println!("Name: Kev");
    println!("City: Montreal");
}