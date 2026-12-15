fn second_largest(v: &[i32]) -> Option<i32> {
    let mut s = v.to_vec();
    s.sort();
    s.get(s.len() - 2).copied()
}

fn main() {
    println!("{:?}", second_largest(&[5, 5, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cases() {
        assert_eq!(second_largest(&[5, 5, 3]), Some(3));
        assert_eq!(second_largest(&[1, 9, 4]), Some(4));
        assert_eq!(second_largest(&[7]), None);
        assert_eq!(second_largest(&[]), None);
    }
}
