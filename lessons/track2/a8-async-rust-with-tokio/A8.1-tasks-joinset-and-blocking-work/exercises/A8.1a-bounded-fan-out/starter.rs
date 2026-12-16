/// What run_bounded needs from a set of running jobs. In your project, a JoinSet does this.
pub trait Jobs {
    /// Starts the job with this id.
    fn spawn(&mut self, id: u64);
    /// How many started jobs haven't been collected yet.
    fn running(&self) -> usize;
    /// Waits for the next job to finish and returns its result, or None when no job is left.
    fn join_next(&mut self) -> impl Future<Output = Option<u64>>;
}

pub async fn run_bounded<J: Jobs>(set: &mut J, jobs: u64, limit: usize) -> Vec<u64> {
    todo!()
}
