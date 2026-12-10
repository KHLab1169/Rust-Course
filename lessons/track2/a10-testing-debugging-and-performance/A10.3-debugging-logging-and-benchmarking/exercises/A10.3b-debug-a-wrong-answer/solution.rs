fn second_largest(v: &[i32]) -> Option<i32> {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup(); // [5, 5, 3] -> [3, 5]
    let i = s.len().checked_sub(2)?;
    s.get(i).copied()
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