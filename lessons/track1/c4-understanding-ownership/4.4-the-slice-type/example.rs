fn first_word(s: &str) -> &str {
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

fn main() {
    let sentence = String::from("hello world");
    let word = first_word(&sentence);      // &String coerces to &str
    let lit = first_word("ownership rules"); // a literal is already &str
    println!("{word} / {lit}");

    let nums = [1, 2, 3, 4, 5];
    let middle: &[i32] = &nums[1..4];
    println!("{middle:?}");
}