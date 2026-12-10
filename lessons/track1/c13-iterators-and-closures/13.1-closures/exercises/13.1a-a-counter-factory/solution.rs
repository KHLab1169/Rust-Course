fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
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