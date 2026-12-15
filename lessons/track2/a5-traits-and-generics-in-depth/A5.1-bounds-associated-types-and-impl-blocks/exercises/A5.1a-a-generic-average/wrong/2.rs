fn average<I>(items: I) -> Option<f64>
where
    I: IntoIterator,
    I::Item: Into<f64>,
{
    let (sum, n) = items.into_iter().fold((0.0, 1usize), |(s, n), x| (s + x.into(), n + 1));
    if n == 1 { None } else { Some(sum / n as f64) }
}

fn main() {
    println!("{:?}", average(vec![1u32, 2, 3, 4]));
    println!("{:?}", average([2.5f32, 3.5]));
    println!("{:?}", average((1..=10u8).filter(|n| n % 2 == 0)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_values() {
        assert_eq!(average(Vec::<u32>::new()), None);
        assert_eq!(average([1u16, 3]), Some(2.0));
    }
}
