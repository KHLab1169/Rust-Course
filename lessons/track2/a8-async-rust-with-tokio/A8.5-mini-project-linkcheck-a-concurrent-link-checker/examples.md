# Examples for A8.5

## Worked example: The plan in code: one Status per URL, one report, one exit code

Start a tool by writing down its outputs. Everything else in linkcheck (concurrency, timeouts, rate limits, shutdown) exists to fill this list quickly and politely; a non-zero exit code lets CI fail the build when links break.

## Example 1: Finding the links to check, grouped by host

Grouping by host lets the checker give each server its own token bucket from A8.3, so a page with 200 links to one site does not hammer it while links to other sites wait. A real crawler would parse HTML with a crate such as scraper and resolve relative links with the url crate; this splitting is enough for a first version.
