pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[allow(unused_macros)] // only the tests use it
macro_rules! test_cases {
    ($($name:ident: ($a:expr, $b:expr) => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                todo!()
            }
        )*
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    test_cases! {
        add_small: (1, 2) => 3,
    }
}
