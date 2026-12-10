use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Checked(String),
    Skipped(String),
}

/// Work through the URLs with `workers` tasks until done or until `stop` turns true.
/// Checks already running are allowed to finish; URLs not started yet are reported as skipped.
pub async fn run_until_stopped(urls: Vec<String>, workers: usize, stop: watch::Receiver<bool>) -> Vec<Outcome> {
    let queue = std::sync::Arc::new(tokio::sync::Mutex::new(urls.into_iter()));
    let mut set = JoinSet::new();
    for _ in 0..workers.max(1) {
        let (queue, stop) = (queue.clone(), stop.clone());
        set.spawn(async move {
            let mut out = Vec::new();
            loop {
                let next = queue.lock().await.next();
                let Some(url) = next else { break };
                if *stop.borrow() {
                    out.push(Outcome::Skipped(url));
                    continue;
                }
                tokio::time::sleep(Duration::from_millis(100)).await; // the real check goes here
                out.push(Outcome::Checked(url));
            }
            out
        });
    }
    let mut all = Vec::new();
    while let Some(part) = set.join_next().await {
        all.extend(part.expect("worker panicked"));
    }
    all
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
        let checked = out.iter().filter(|o| matches!(o, Outcome::Checked(_))).count();
        assert_eq!(checked, 6, "the 4 finished and the 2 in flight are checked");
    }

    #[tokio::test(start_paused = true)]
    async fn without_a_stop_everything_is_checked() {
        let (_tx, rx) = watch::channel(false);
        let out = run_until_stopped(vec!["a".into(), "b".into(), "c".into()], 8, rx).await;
        assert!(out.iter().all(|o| matches!(o, Outcome::Checked(_))));
    }

    #[test]
    fn exit_codes() {
        assert_eq!(exit_code(0, 0), 0);
        assert_eq!(exit_code(3, 0), 1);
        assert_eq!(exit_code(3, 2), 2);
    }
}