use std::rc::Rc;

fn main() {
    let scores = Rc::new(vec![10, 20]);
    let other = Rc::clone(&scores);
    scores.push(30);
    println!("{other:?}");
}