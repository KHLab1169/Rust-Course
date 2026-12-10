pub fn my_sort(v: &mut Vec<i32>) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j - 1] > v[j] {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn sorted_and_same_as_std(input in prop::collection::vec(any::<i32>(), 0..100)) {
            let mut mine = input.clone();
            my_sort(&mut mine);
            prop_assert_eq!(mine.len(), input.len());
            prop_assert!(mine.windows(2).all(|w| w[0] <= w[1]));
            let mut expected = input;
            expected.sort();
            prop_assert_eq!(mine, expected);
        }
    }
}