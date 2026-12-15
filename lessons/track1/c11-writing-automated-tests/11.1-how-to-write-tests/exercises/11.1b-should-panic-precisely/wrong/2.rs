#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "score above 100")]
    fn too_high() {
        Grade::new(101);
    }

    #[test]
    #[should_panic(expected = "score is zero")]
    fn zero() {
        Grade::new(0);
    }

    #[test]
    fn valid() {
        assert_eq!(Grade::new(80).value(), 80);
    }
}
