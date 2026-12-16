#[derive(Debug, PartialEq)]
pub enum Outcome {
    Checked { url: String, ok: bool },
    Skipped(String),
}

/// One worker: checks URLs until there are none left. Once `stopped` says so, the rest are skipped.
pub async fn work(urls: impl Iterator<Item = String>, stopped: impl Fn() -> bool, check: impl AsyncFn(&str) -> bool) -> Vec<Outcome> {
    let mut out = Vec::new();
    let stop = stopped();
    for url in urls {
        if stop {
            out.push(Outcome::Skipped(url));
        } else {
            let ok = check(&url).await;
            out.push(Outcome::Checked { url, ok });
        }
    }
    out
}

/// The exit code a CI job sees: 0 all good, 1 broken links found, 2 interrupted before the end.
pub fn exit_code(broken: usize, skipped: usize) -> i32 {
    if skipped > 0 {
        2
    } else if broken > 0 {
        1
    } else {
        0
    }
}

/* The rest of your project, with tokio:

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;

/// Stands in for part b's Checker: takes 100 ms, and URLs containing "broken" fail.
async fn check(url: &str) -> bool {
    tokio::time::sleep(Duration::from_millis(100)).await;
    !url.contains("broken")
}

/// Work through the URLs with `workers` tasks until done or until `stop` turns true.
pub async fn run_until_stopped(urls: Vec<String>, workers: usize, stop: watch::Receiver<bool>) -> Vec<Outcome> {
    let queue = Arc::new(Mutex::new(urls.into_iter()));
    let mut set = JoinSet::new();
    for _ in 0..workers.max(1) {
        let (queue, stop) = (queue.clone(), stop.clone());
        // Each worker takes its next URL from the shared list.
        let urls = std::iter::from_fn(move || queue.lock().unwrap().next());
        set.spawn(async move { work(urls, || *stop.borrow(), check).await });
    }
    let mut all = Vec::new();
    while let Some(part) = set.join_next().await {
        all.extend(part.expect("worker panicked"));
    }
    all
}

#[tokio::main]
async fn main() {
    let (tx, rx) = watch::channel(false);
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            eprintln!("stopping: finishing the checks already running");
            let _ = tx.send(true);
        }
    });
    let urls = std::env::args().skip(1).collect(); // linkcheck URL URL ...
    let results = run_until_stopped(urls, 2, rx).await;
    let (mut broken, mut skipped) = (0, 0);
    for outcome in &results {
        match outcome {
            Outcome::Checked { url, ok: true } => println!("ok       {url}"),
            Outcome::Checked { url, ok: false } => {
                broken += 1;
                println!("broken   {url}");
            }
            Outcome::Skipped(url) => {
                skipped += 1;
                println!("skipped  {url}");
            }
        }
    }
    println!("{} links: {broken} broken, {skipped} skipped", results.len());
    std::process::exit(exit_code(broken, skipped));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn stopping_skips_what_has_not_started() {
        let (tx, rx) = watch::channel(false);
        let urls: Vec<String> = (0..10).map(|i| format!("u{i}")).collect();
        let run = tokio::spawn(run_until_stopped(urls, 2, rx));
        tokio::time::sleep(Duration::from_millis(250)).await; // about 2 rounds of 2 checks
        tx.send(true).unwrap();
        let out = run.await.unwrap();
        assert_eq!(out.len(), 10, "every URL is reported");
        let checked = out.iter().filter(|o| matches!(o, Outcome::Checked { .. })).count();
        assert_eq!(checked, 6, "the 4 finished and the 2 in flight are checked");
    }

    #[tokio::test(start_paused = true)]
    async fn without_a_stop_everything_is_checked() {
        let (_tx, rx) = watch::channel(false);
        let out = run_until_stopped(vec!["a".into(), "b".into(), "c".into()], 8, rx).await;
        assert!(out.iter().all(|o| matches!(o, Outcome::Checked { .. })));
    }
}
*/
