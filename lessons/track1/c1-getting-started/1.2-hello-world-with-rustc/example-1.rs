fn main() {
    let name = "Ferris";
    let age = 9;
    let height = 0.2875;
    println!("Hello, {name}!");
    println!("{} is {} years old", name, age);
    println!("height: {height:.2} m, padded: [{age:>4}] [{age:<4}] [{age:04}]");
    println!("debug form of a string: {name:?}");
    eprintln!("this line goes to standard error");
}