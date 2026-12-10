# Tune a release profile

Add a [profile.release] section that sets lto = true, codegen-units = 1 and panic = "abort". Compare the release binary size of the guessing game before and after.

## Hints

- These lines go in Cargo.toml, not in a .rs file.
- Run cargo build --release before and after and compare target/release sizes.
- Add strip = true as well to remove debug symbols.

## Explanation

These settings usually shrink the program and can speed it up, at the cost of longer compile times. They matter most for tools you hand out to other people.

## Checklist

- Add a [profile.release] section that sets lto = true, codegen-units = 1 and panic = "abort"
- Compare the release binary size of the guessing game before and after
- You could explain each point out loud to someone else
