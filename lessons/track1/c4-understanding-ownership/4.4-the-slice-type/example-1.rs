fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

fn main() {
    let owned = String::from("hello wonderful world");
    println!("{:?} {:?} {:?}", first_word(&owned), first_word("literal works too"), first_word(&owned[6..]));
    println!("{:?} {:?} {:?}", &owned[..5], &owned[16..], &owned[6..15]);

    let array = [1, 2, 3, 4, 5];
    let vector = vec![10, 20, 30];
    println!("{} {} {}", sum(&array), sum(&vector), sum(&array[1..3]));

    let word = "café";
    println!("{} bytes, {} chars", word.len(), word.chars().count());
    println!("is byte 4 a char boundary? {}", word.is_char_boundary(4));
}