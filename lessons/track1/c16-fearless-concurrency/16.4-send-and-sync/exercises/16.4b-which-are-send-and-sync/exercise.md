# Which are Send and Sync

Write a function fn assert_send<T: Send>() {} and fn assert_sync<T: Sync>() {}, then call them for i32, String, Vec<u8>, Arc<Mutex<i32>>, Rc<i32> and Cell<i32>. Note which calls fail and why.

## Hints

- These empty generic functions compile only if T has the bound.
- Call them as assert_send::<String>();
- Comment out the ones that fail and write the reason next to each.

## Explanation

This trick of compile-time assertions with empty generic functions is common in library tests. Cell is Send but not Sync, which shows the two traits really are different questions.

## Checklist

- Write a function fn assert_send<T: Send>() {} and fn assert_sync<T: Sync>() {}
- Call them for i32, String, Vec<u8>, Arc<Mutex<i32>>, Rc<i32> and Cell<i32>
- Note which calls fail and why
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
