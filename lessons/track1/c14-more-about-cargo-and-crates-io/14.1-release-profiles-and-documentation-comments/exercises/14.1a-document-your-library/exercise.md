# Document your library

Add doc comments with an Examples section to the public functions of your textstats crate from Chapter 11, plus a crate-level //! comment. Run cargo test and cargo doc --open.

## Hints

- Put //! lines at the very top of src/lib.rs.
- Doc tests refer to the crate by name, textstats::word_count.
- cargo test prints a separate Doc-tests section at the end.

## Explanation

Good docs show one realistic example per function and mention when it panics or returns an error. Because examples are tested, they double as a regression suite for your public API.

## Checklist

- Add doc comments with an Examples section to the public functions of your textstats crate from Chapter 11, plus a crate-level //! comment
- Run cargo test and cargo doc --open
- You could explain each point out loud to someone else
