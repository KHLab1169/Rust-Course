#[derive(Debug)]
enum Province { Quebec, Ontario }

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(Province),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(p) => {
            println!("Quarter from {p:?}");
            25
        }
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    println!("{}", value_in_cents(Coin::Quarter(Province::Quebec)));
    println!("{:?} {:?}", plus_one(Some(5)), plus_one(None));
    let roll = 9;
    match roll {
        3 => println!("hat"),
        7 => println!("lose hat"),
        other => println!("move {other} spaces"),
    }
}