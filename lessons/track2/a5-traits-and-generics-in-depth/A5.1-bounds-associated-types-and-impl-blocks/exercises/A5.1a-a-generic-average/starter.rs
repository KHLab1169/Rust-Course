fn average<I>(items: I) -> Option<f64>
where
    I: IntoIterator,
    I::Item: Into<f64>,
{
    todo!()
}

fn main() {
    println!("{:?}", average(vec![1u32, 2, 3, 4]));
    println!("{:?}", average([2.5f32, 3.5]));
    println!("{:?}", average((1..=10u8).filter(|n| n % 2 == 0)));
}
