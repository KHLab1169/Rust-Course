#[derive(PartialEq)]
struct Money(u32);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equal_money() {
        assert_eq!(Money(5), Money(5));
    }
}

fn main() {}