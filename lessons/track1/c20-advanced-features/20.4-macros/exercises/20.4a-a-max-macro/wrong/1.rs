macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        if $x > max!($($rest),+) { $x } else { max!($($rest),+) }
    }};
}

fn main() {
    println!("{} {}", max!(3), max!(3, 9, 2));
}

#[cfg(test)]
mod tests {
    #[test]
    fn picks_largest() {
        assert_eq!(max!(1, 5, 3, 4), 5);
        assert_eq!(max!(-1), -1);
        assert_eq!(max!("pear", "apple"), "pear");
    }
}
