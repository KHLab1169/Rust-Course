# Decide and justify

For each case, decide panic or Result and write one sentence why: (1) a config file is missing, (2) a function gets a negative length that its docs forbid, (3) parsing a number typed by a user, (4) a hard-coded IP address string in your code fails to parse.

## Hints

- Ask whether the failure is expected in normal use or a sign of a bug.
- User input and the file system fail all the time in normal use.
- A literal you wrote yourself can only fail if your code is wrong.

## Explanation

The book's rule of thumb is that panics are for states your code should never reach, and Result is for failures that can happen even when everything is written correctly.

## Checklist

- For each case, decide panic or Result and write one sentence why: (1) a config file is missing, (2) a function gets a negative length that its docs forbid, (3) parsing a number typed by a user, (4) a hard-coded IP address string in your code fails to parse
- You could explain each point out loud to someone else
