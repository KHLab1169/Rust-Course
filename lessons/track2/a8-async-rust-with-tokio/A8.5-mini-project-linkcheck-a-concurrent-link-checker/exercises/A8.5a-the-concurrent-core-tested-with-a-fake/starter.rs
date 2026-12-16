#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

/// The checks that are running. In your project, a JoinSet does this.
pub trait Running {
    /// Starts checking a URL; index is its place in the list.
    fn start(&mut self, index: usize, url: &str);
    /// How many started checks haven't been collected yet.
    fn in_flight(&self) -> usize;
    /// Waits for the next check to finish, in any order, or None when none is left.
    fn next_done(&mut self) -> impl Future<Output = Option<(usize, Status)>>;
}

/// Check every URL with at most `concurrency` checks in flight. Results come back in the order of `urls`.
pub async fn check_limited<R: Running>(running: &mut R, urls: Vec<String>, concurrency: usize) -> Vec<(String, Status)> {
    todo!()
}
