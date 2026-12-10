// The question: "Why doesn't this compile, and how would you fix it?"
//
//     let mut scores = vec![90, 70, 85];
//     let best = &scores[0];      // immutable borrow starts here
//     scores.push(60);            // error[E0502]: cannot borrow `scores` as mutable
//     println!("{best}");         // ...because the immutable borrow is still used here
//
// The answer: push may reallocate the vector and move its items, which would leave
// `best` pointing at freed memory. Rust refuses while the borrow is still alive.

fn main() {
    let mut scores = vec![90, 70, 85];

    // Fix 1: copy the value out (i32 is Copy), so no borrow is held.
    let best = scores[0];
    scores.push(60);
    println!("fix 1: best = {best}, scores = {scores:?}");

    // Fix 2: finish using the borrow before changing the vector.
    let top = scores.iter().max().copied();
    scores.push(100);
    println!("fix 2: top before push = {top:?}, len = {}", scores.len());

    // Fix 3: keep an index instead of a reference.
    let i = scores.iter().position(|&s| s == 85).unwrap();
    scores.push(75);
    println!("fix 3: scores[{i}] = {}", scores[i]);
}