#[derive(PartialEq, Debug)]
struct Shoe { size: u32, style: String }

fn shoes_in_size(shoes: Vec<Shoe>, size: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == size).collect()
}

struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 { None } else { self.0 -= 1; Some(self.0 + 1) }
    }
}

fn main() {
    let v = vec![1, 2, 3];
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    let total: i32 = v.iter().sum();
    println!("{doubled:?} {total}");

    let shoes = vec![
        Shoe { size: 10, style: "sneaker".into() },
        Shoe { size: 13, style: "sandal".into() },
        Shoe { size: 10, style: "boot".into() },
    ];
    println!("{:?}", shoes_in_size(shoes, 10));

    let pairs: Vec<(char, u32)> = "abc".chars().zip(Countdown(3)).collect();
    println!("{pairs:?}");
    let evens: u32 = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).sum();
    println!("sum of even squares = {evens}");
}