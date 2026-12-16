/// In your project this is the Status of your linkcheck library.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

/// The status for the code of an HTTP reply.
pub fn status_for(code: u16) -> Status {
    if (200..300).contains(&code) { Status::Ok(code) } else { Status::Broken(code) }
}

/// The links of an HTML page (href="http..."), or one URL per line for any other file.
/// Good enough for tidy pages; a real HTML parser such as the scraper crate handles the rest.
pub fn find_urls(text: &str) -> Vec<String> {
    let is_web = |s: &&str| s.starts_with("http://") || s.starts_with("https://");
    if text.contains("href=\"") {
        let links = text.split("href=\"").skip(1).filter_map(|rest| rest.split('"').next());
        links.filter(is_web).map(String::from).collect()
    } else {
        text.lines().map(str::trim).filter(is_web).map(String::from).collect()
    }
}

/* The rest of your project, src/main.rs (this main replaces the one below).
The library holds part a (check_all, Checker, Options, Status) and A8.3's TokenBucket.

use linkcheck::{check_all, Checker, Options, Status, TokenBucket};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::Instant;

pub struct Http {
    client: reqwest::Client,
    started: Instant,
    buckets: Mutex<HashMap<String, TokenBucket>>,
}

impl Http {
    pub fn new() -> reqwest::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent("linkcheck/0.1 (+https://github.com/you/linkcheck)")
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()?;
        Ok(Http { client, started: Instant::now(), buckets: Mutex::new(HashMap::new()) })
    }

    /// Wait until this host has a token: one request, then two more each second.
    async fn wait_for_turn(&self, host: &str) {
        loop {
            let now = self.started.elapsed();
            let ready = {
                let mut buckets = self.buckets.lock().unwrap();
                buckets.entry(host.to_string()).or_insert_with(|| TokenBucket::new(1, 2)).try_acquire(now)
            }; // unlocked here, before the await
            if ready {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

impl Checker for Http {
    fn check(&self, url: &str) -> impl Future<Output = Status> + Send {
        let url = url.to_string();
        async move {
            let host = match reqwest::Url::parse(&url) {
                Ok(parsed) => parsed.host_str().unwrap_or_default().to_string(),
                Err(e) => return Status::Failed(e.to_string()),
            };
            self.wait_for_turn(&host).await;
            let mut reply = self.client.head(&url).send().await;
            // HEAD is cheaper, but some servers refuse it: fall back to GET on 405.
            if matches!(&reply, Ok(r) if r.status() == reqwest::StatusCode::METHOD_NOT_ALLOWED) {
                self.wait_for_turn(&host).await; // a second request needs its own token
                reply = self.client.get(&url).send().await;
            }
            match reply {
                Ok(r) => status_for(r.status().as_u16()),
                Err(e) => Status::Failed(e.to_string()),
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: linkcheck FILE")?;
    let urls = find_urls(&std::fs::read_to_string(&path)?);
    // Waiting for a token counts towards the timeout. At 2 a second, 8 checks on one host wait
    // about 4 seconds, so 15 leaves time for the reply.
    let opts = Options { concurrency: 8, timeout: Duration::from_secs(15) };
    let results = check_all(Arc::new(Http::new()?), urls, &opts).await;

    let broken: Vec<_> = results.iter().filter(|(_, status)| !matches!(status, Status::Ok(_))).collect();
    println!("{} links checked, {} broken", results.len(), broken.len());
    for (url, status) in broken {
        let reason = match status {
            Status::Broken(code) => format!("HTTP {code}"),
            Status::TimedOut => "timed out".to_string(),
            Status::Failed(why) => format!("failed: {why}"),
            Status::Ok(_) => continue,
        };
        println!("{reason:<12} {url}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links_in_html_and_in_plain_lists() {
        let html = r##"<a href="https://a.test/x">a</a> <a href="#top">top</a> <a href="http://b.test">b</a>"##;
        assert_eq!(find_urls(html), ["https://a.test/x", "http://b.test"]);
        assert_eq!(find_urls("https://a.test\n\n# a note\n http://b.test \n"), ["https://a.test", "http://b.test"]);
    }

    #[tokio::test(start_paused = true)]
    async fn each_host_gets_two_requests_a_second() {
        let http = Http::new().unwrap();
        let start = Instant::now();
        for _ in 0..5 {
            http.wait_for_turn("a.test").await;
        }
        assert!(start.elapsed() >= Duration::from_secs(2), "four waits of half a second");
        let before = Instant::now();
        http.wait_for_turn("b.test").await;
        assert_eq!(before.elapsed(), Duration::ZERO, "another host has its own bucket");
    }
}
*/

fn main() {
    let page = r##"<a href="https://a.test/x">a</a> <a href="#top">top</a>"##;
    println!("{:?}", find_urls(page));
    println!("{:?} {:?}", status_for(200), status_for(404));
}
