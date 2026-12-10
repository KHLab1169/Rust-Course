enum Payment {
    Cash,
    Card { last4: String },
    GiftCard(u32),
}

fn fee(p: &Payment) -> u32 {
    match p {
        Payment::Cash => 0,
        Payment::Card { .. } => 30,
    }
}

fn main() {
    println!("{}", fee(&Payment::Cash));
}