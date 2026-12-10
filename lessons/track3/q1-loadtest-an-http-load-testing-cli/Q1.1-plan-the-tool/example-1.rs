use std::time::Duration;

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn main() {
    // 1,000 requests: most are fast, 3% hit a slow database query
    let mut lat: Vec<Duration> = (0..1000)
        .map(|i| if i % 33 == 0 { Duration::from_millis(1200 + (i % 7) * 10) } else { Duration::from_millis(18 + (i % 9)) })
        .collect();
    lat.sort();
    let mean = lat.iter().sum::<Duration>() / lat.len() as u32;
    println!("mean   {:>6} ms   <- looks healthy", mean.as_millis());
    for p in [50.0, 95.0, 99.0, 99.9] {
        println!("p{:<5} {:>6} ms", p, percentile(&lat, p).as_millis());
    }
    let slow = lat.iter().filter(|d| **d > Duration::from_millis(500)).count();
    println!("{slow} users in 1000 waited over half a second");
}