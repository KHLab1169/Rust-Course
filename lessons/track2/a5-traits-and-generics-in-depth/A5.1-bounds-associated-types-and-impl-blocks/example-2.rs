fn total(items: &Vec<u32>) -> u32 {
    items.iter().sum()
}

fn main() {
    println!("{}", total(&[1, 2, 3]));
    println!("{}", total(&(1..=10).collect()));
}