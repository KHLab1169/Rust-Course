fn main() {
    println!("Target OS: {}, architecture: {}", std::env::consts::OS, std::env::consts::ARCH);
    println!("A usize here is {} bytes", std::mem::size_of::<usize>());
    println!("Built with debug checks: {}", cfg!(debug_assertions));
}