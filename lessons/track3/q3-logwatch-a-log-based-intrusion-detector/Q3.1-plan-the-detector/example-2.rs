fn fixed_bucket_alert(times: &[u64], n: usize, w: u64) -> bool {
    let mut counts = std::collections::HashMap::new();
    times.iter().any(|t| {
        let c = counts.entry(t / w).or_insert(0);
        *c += 1;
        *c >= n
    })
}

fn sliding_alert(times: &[u64], n: usize, w: u64) -> bool {
    times.windows(n).any(|win| win[n - 1] - win[0] < w)
}

fn main() {
    let burst = [50, 52, 55, 58, 61, 63, 66];        // 7 failures in 16 seconds, across the 60 s boundary
    println!("rule: 5 failures within 60 s");
    println!("fixed one-minute buckets alert? {}", fixed_bucket_alert(&burst, 5, 60));
    println!("sliding window alerts?          {}", sliding_alert(&burst, 5, 60));
    let slow = [0, 40, 80, 120, 160, 200];            // one failure every 40 s
    println!("slow trickle, sliding window?   {}", sliding_alert(&slow, 5, 60));
}