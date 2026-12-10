fn main() {
    let users: f64 = 500_000.0;
    let requests_per_user_per_day = 30.0;
    let peak_factor = 5.0;
    let average = users * requests_per_user_per_day / 86_400.0;
    let peak = average * peak_factor;
    println!("average {average:.0} req/s, peak about {peak:.0} req/s");

    let one_server = 800.0; // measured with a load test
    let servers = (peak / one_server).ceil() as u32 + 1; // plus one spare
    println!("app servers needed: {servers}");

    let (db_ms, cache_ms) = (30.0, 0.5);
    for hit_rate in [0.0, 0.5, 0.9, 0.99] {
        let avg = hit_rate * cache_ms + (1.0 - hit_rate) * (cache_ms + db_ms);
        println!("hit rate {:>3.0}%: average read {avg:>5.1} ms, database sees {:>3.0}% of reads", hit_rate * 100.0, (1.0 - hit_rate) * 100.0);
    }

    let bytes_per_row = 400.0;
    let rows_per_day = users * 2.0;
    println!("storage: about {:.0} GB a year", bytes_per_row * rows_per_day * 365.0 / 1e9);
}