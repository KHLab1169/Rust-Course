//! Hidden tests for exercise 17.4c, "Practice: An async trait and a fake for tests".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

/// Fake fetcher
#[test]
fn case_01() {
    let fake = FakeFetcher { pages: HashMap::from([(1, "home".to_string())]) };
    assert_eq!(block_on(fake.fetch(1)), Ok("home".to_string()));
    assert_eq!(block_on(fake.fetch(9)), Err("not found: 9".to_string()));
}

/// Pages and errors
#[test]
fn case_02() {
    let fake = FakeFetcher { pages: HashMap::from([(1, "p1".to_string()), (2, "p2".to_string())]) };
    assert_eq!(block_on(fetch_all(&fake, &[1, 3, 2])), (vec!["p1".to_string(), "p2".to_string()], vec!["not found: 3".to_string()]));
}

/// Any Fetcher works
#[test]
fn case_03() {
    struct Always;
    impl Fetcher for Always {
        async fn fetch(&self, id: u32) -> Result<String, String> { Ok(format!("page {id}")) }
    }
    assert_eq!(block_on(fetch_all(&Always, &[])), (vec![], vec![]));
    assert_eq!(block_on(fetch_all(&Always, &[7])).0, vec!["page 7".to_string()]);
}
