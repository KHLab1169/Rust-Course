# Owned or borrowed for threads

Write fn spawn_all(names: &[&str]) -> Vec<JoinHandle<usize>> that starts a thread per name returning its length. Explain why passing the &str straight into thread::spawn fails, and fix it by moving owned Strings into the threads.

## Hints

- thread::spawn needs F: 'static, and a &str borrowed from the caller is not.
- Convert with let owned = name.to_string(); before spawning.
- Collect the handles and join them in the test.

## Explanation

The borrowed &str might be gone by the time the thread runs, so the 'static bound rejects it. Owning the data (or using thread::scope, which waits) are the two standard fixes.

## Checklist

- Write fn spawn_all(names: &[&str]) -> Vec<JoinHandle<usize>> that starts a thread per name returning its length
- Explain why passing the &str straight into thread::spawn fails, and fix it by moving owned Strings into the threads
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
