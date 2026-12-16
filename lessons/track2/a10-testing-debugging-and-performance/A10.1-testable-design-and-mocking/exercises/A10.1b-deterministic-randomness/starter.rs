pub fn pick_with(names: &[&str], n: usize, below: &mut impl FnMut(usize) -> usize) -> Vec<String> {
    todo!()
}

fn main() {
    // Always the last one that is left, to show the idea. Real randomness comes with rand.
    println!("{:?}", pick_with(&["a", "b", "c", "d"], 2, &mut |n| n - 1));
}
