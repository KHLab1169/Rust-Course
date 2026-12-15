use std::sync::atomic::{AtomicU32, Ordering};

static COUNT: AtomicU32 = AtomicU32::new(0);

fn make_counter() -> impl FnMut() -> u32 {
    || COUNT.fetch_add(1, Ordering::SeqCst) + 1
}

fn main() {
    let mut next = make_counter();
    println!("{} {} {}", next(), next(), next());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_counters() {
        let mut a = make_counter();
        let mut b = make_counter();
        a();
        a();
        assert_eq!(a(), 3);
        assert_eq!(b(), 1);
    }
}
