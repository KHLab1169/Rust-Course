use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn race(threads: u32) -> (u32, usize) {
    let prize = AtomicU32::new(0);
    let wins = thread::scope(|s| {
        let hs: Vec<_> = (1..=threads)
            .map(|id| {
                let prize = &prize;
                s.spawn(move || prize.compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire).is_err())
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).filter(|&won| won).count()
    });
    (prize.load(Ordering::Acquire), wins)
}

fn main() {
    let (winner, wins) = race(16);
    println!("thread {winner} won ({wins} winner)");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exactly_one() {
        let (winner, wins) = race(32);
        assert_eq!(wins, 1);
        assert!((1..=32).contains(&winner));
    }
}
