use rayon::prelude::*;

fn main() {
    let mut total = 0u64;
    (1..1000u64).into_par_iter().for_each(|n| {
        total += n;
    });
    println!("{total}");
}