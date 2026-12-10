pub struct Grade(u8);

impl Grade {
    pub fn new(score: u8) -> Grade {
        if score > 100 {
            panic!("score above 100: {score}");
        }
        if score == 0 {
            panic!("score is zero");
        }
        Grade(score)
    }
    pub fn value(&self) -> u8 {
        self.0
    }
}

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