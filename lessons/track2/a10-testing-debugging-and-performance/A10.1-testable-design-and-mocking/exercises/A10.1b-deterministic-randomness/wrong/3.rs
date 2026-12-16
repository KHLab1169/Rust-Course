pub fn pick_with(names: &[&str], n: usize, below: &mut impl FnMut(usize) -> usize) -> Vec<String> {
    let mut left = names.to_vec();
    let mut winners = Vec::new();
    while winners.len() < n && !left.is_empty() {
        let i = below(left.len() - 1);
        winners.push(left.swap_remove(i).to_string());
    }
    winners
}

/* The rest of your project, with rand 0.9 (cargo add rand@0.9):

use rand::Rng;

pub fn pick_winners(names: &[&str], n: usize, rng: &mut impl Rng) -> Vec<String> {
    pick_with(names, n, &mut |k| rng.random_range(0..k))
    // or, without pick_with: use rand::seq::IndexedRandom; and then
    // names.choose_multiple(rng, n).map(|s| s.to_string()).collect()
}

fn main() {
    println!("{:?}", pick_winners(&["a", "b", "c", "d"], 2, &mut rand::rng()));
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
*/

fn main() {
    // Always the last one that is left, to show the idea. Real randomness comes with rand.
    println!("{:?}", pick_with(&["a", "b", "c", "d"], 2, &mut |n| n - 1));
}
