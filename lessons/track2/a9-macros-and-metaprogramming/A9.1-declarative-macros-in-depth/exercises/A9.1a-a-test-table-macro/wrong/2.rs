pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[allow(unused_macros)] // only the tests use it
macro_rules! test_cases {
    ($($name:ident: ($a:expr, $b:expr) => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_ne!(add($a, $b), $expected, "add({}, {})", $a, $b);
            }
        )*
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    test_cases! {
        add_small: (1, 2) => 3,
        add_negative: (-5, 2) => -3,
        add_zero: (0, 0) => 0,
    }
}
