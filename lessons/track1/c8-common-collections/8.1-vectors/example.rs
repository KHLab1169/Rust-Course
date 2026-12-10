#[derive(Debug)]
enum Cell { Int(i32), Text(String) }

fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(6);
    let mut w = vec![1, 2, 3];

    let third: &i32 = &w[2];
    println!("third is {third}, maybe tenth: {:?}", w.get(9));

    for x in &mut w {
        *x *= 10;              // change every element in place
    }
    println!("{v:?} {w:?} popped {:?}", w.pop());

    let row = vec![Cell::Int(3), Cell::Text(String::from("blue"))];
    println!("{row:?}");
}