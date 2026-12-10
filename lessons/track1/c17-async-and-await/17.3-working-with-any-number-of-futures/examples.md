# Examples for 17.3

## Worked example: join_all, select! and timeout

join_all keeps the results in the same order as the input. select! runs whichever branch finishes first and drops the others, which cancels them. A future that never reaches an await point never gives other tasks a turn, so heavy computation belongs in tokio::task::spawn_blocking or a regular thread.

## Example 1: join_all, select! and timeout

`join_all` ran three fetches concurrently and returned results in the order of the input, not the order they finished. `select!` took whichever mirror finished first and dropped the other future. `timeout` abandoned the slow fetch after 20 ms and let the fast one through.

## Example 2: A JoinSet collects results as they finish

Results arrived in completion order: the thumbnail first, then the failing email task, then the report. A panic inside one task did not bring down the others; `join_next` reported it as an error the program could handle. Tokio still prints the panic message to standard error, as seen above, but the program carries on.
