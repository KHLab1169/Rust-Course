# A fallible pool builder

Replace ThreadPool::new's assert with ThreadPool::build(size) -> Result<ThreadPool, PoolCreationError>, where PoolCreationError is your own error type implementing Display and std::error::Error.

Specification:
- #[derive(Debug)] pub struct PoolCreationError(String) holds the reason.
- Display for PoolCreationError shows "cannot create thread pool: <reason>", and impl std::error::Error for PoolCreationError {} makes it a standard error.
- pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> returns Err with the reason "size must be at least 1" when size is 0, and Ok(the pool) otherwise. It replaces new.
- execute works as before.

Examples:
- ThreadPool::build(0) is an Err that displays as "cannot create thread pool: size must be at least 1".
- ThreadPool::build(2) is Ok, and the pool runs the jobs it's given.

Edge cases: the error can go in a Box<dyn std::error::Error>, so ? works with it in a function that returns one.

## Hints

- #[derive(Debug)] pub struct PoolCreationError(String);
- impl std::fmt::Display for PoolCreationError, then an empty impl std::error::Error for PoolCreationError {}.
- Return Err for size 0, otherwise build the pool as new did and wrap it in Ok.

## Explanation

The book suggests exactly this improvement. A library should let the caller decide what to do about a bad configuration value, and implementing std::error::Error lets the error work with ? and Box<dyn Error>.
