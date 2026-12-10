#[derive(Debug)]
enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

/// The report a run ends with, and the exit code a CI job sees.
fn report(results: &[(&str, Status)]) -> i32 {
    let mut broken = 0;
    for (url, status) in results {
        let problem = match status {
            Status::Ok(code) => {
                println!("ok     {url} ({code})");
                continue;
            }
            Status::Broken(code) => format!("HTTP {code}"),
            Status::Failed(why) => why.clone(),
            Status::TimedOut => "no answer in time".to_string(),
        };
        broken += 1;
        println!("BROKEN {url}: {problem}");
    }
    println!("{} checked, {broken} broken", results.len());
    i32::from(broken > 0)
}

fn main() {
    let results = [
        ("https://docs.rs/tokio", Status::Ok(200)),
        ("https://example.com/old-page", Status::Broken(404)),
        ("https://unreachable.test/", Status::Failed("dns error".into())),
        ("https://slow.example/", Status::TimedOut),
    ];
    let code = report(&results);
    println!("exit code {code}");
}