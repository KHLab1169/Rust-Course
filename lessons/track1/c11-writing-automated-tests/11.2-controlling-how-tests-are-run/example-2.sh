$ cargo test split
running 2 tests
test tests::split_even ... ok
test tests::split_with_remainder ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out

$ cargo test -- --ignored
running 1 test
test tests::big_prime ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out

$ cargo test small_primes -- --show-output
running 1 test
test tests::small_primes ... ok

successes:

---- tests::small_primes stdout ----
this print is captured because the test passes

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out