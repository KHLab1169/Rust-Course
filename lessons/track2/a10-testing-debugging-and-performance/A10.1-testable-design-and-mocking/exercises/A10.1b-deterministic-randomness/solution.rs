use rand::seq::SliceRandom;
use rand::Rng;

pub fn pick_winners(names: &[&str], n: usize, rng: &mut impl Rng) -> Vec<String> {
    names.choose_multiple(rng, n).map(|s| s.to_string()).collect()
}

fn main() {
    let mut rng = rand::thread_rng();
    println!("{:?}", pick_winners(&["a", "b", "c", "d"], 2, &mut rng));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};
    use std::collections::HashSet;

    #[test]
    fn repeatable_with_seed() {
        let names = ["ana", "bo", "cy", "dee", "eli"];
        let a = pick_winners(&names, 3, &mut StdRng::seed_from_u64(42));
        let b = pick_winners(&names, 3, &mut StdRng::seed_from_u64(42));
        assert_eq!(a, b);
        assert_eq!(a.iter().collect::<HashSet<_>>().len(), 3);
    }
}