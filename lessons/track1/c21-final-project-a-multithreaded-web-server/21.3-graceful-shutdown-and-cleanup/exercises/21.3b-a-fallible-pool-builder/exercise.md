# A fallible pool builder

Replace ThreadPool::new's assert with ThreadPool::build(size) -> Result<ThreadPool, PoolCreationError>, where PoolCreationError is your own error type implementing Display and std::error::Error.

## Hints

- #[derive(Debug)] pub struct PoolCreationError(String);
- impl std::fmt::Display for PoolCreationError, then an empty impl std::error::Error for PoolCreationError {}. That empty impl is all it takes to make it a standard error type that ? and Box<dyn Error> accept.
- Return Err for size 0, otherwise Ok(the pool).

## Explanation

The book suggests exactly this improvement. A library should let the caller decide what to do about a bad configuration value, and implementing std::error::Error lets the error work with ? and Box<dyn Error>.

## Checklist

- Replace ThreadPool::new's assert with ThreadPool::build(size) -> Result<ThreadPool, PoolCreationError>, where PoolCreationError is your own error type implementing Display and std::error::Error
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
