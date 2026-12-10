# Do the refactor

Split your minigrep into src/lib.rs (Config, build, run) and src/main.rs. Running it with one argument must print "Problem parsing arguments: not enough arguments" and exit with status 1.

## Hints

- main.rs needs use minigrep::Config; or calls through minigrep::.
- After running, echo $? (or $LASTEXITCODE on PowerShell) shows the exit status.
- The clone calls in build are fine; Chapter 13 removes them with iterators.

## Explanation

The book calls this pattern separation of concerns. It is the same reason test teams prefer thin UI layers over business logic, the logic can be exercised without the interface.

## Checklist

- Split your minigrep into src/lib.rs (Config, build, run) and src/main.rs
- Running it with one argument must print "Problem parsing arguments: not enough arguments" and exit with status 1
- You could explain each point out loud to someone else
