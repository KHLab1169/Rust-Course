#[derive(Debug, Clone, Copy)]
enum Province {
    Quebec,
    Ontario,
    BritishColumbia,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(Province),
}

fn cents(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(province) => {
            println!("  a commemorative quarter from {province:?}!");
            25
        }
    }
}

fn describe(reading: Option<i32>) -> String {
    match reading {
        None => "no reading".to_string(),
        Some(t) if t < -20 => format!("{t}°: dangerously cold"),
        Some(t @ -20..=0) => format!("{t}°: freezing"),
        Some(1 | 2 | 3) => "barely above zero".to_string(),
        Some(t) => format!("{t}°"),
    }
}

fn main() {
    let purse = [Coin::Quarter(Province::Quebec), Coin::Dime, Coin::Penny, Coin::Quarter(Province::Ontario)];
    let mut total = 0;
    for coin in &purse {
        total += cents(coin);
    }
    println!("total: {total} cents");
    for r in [None, Some(-31), Some(-5), Some(2), Some(18)] {
        println!("{}", describe(r));
    }
    let _ = Province::BritishColumbia;
}