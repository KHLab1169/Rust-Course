$ cargo test                         # all tests, in parallel
$ cargo test -- --test-threads=1     # one at a time (shared files, ports...)
$ cargo test -- --show-output        # also print stdout of passing tests
$ cargo test add                     # only tests whose name contains "add"
$ cargo test -- --ignored            # only tests marked #[ignore]
$ cargo test -- --include-ignored    # everything