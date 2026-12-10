$ testlens reports/ --min-runs 5 --fail-on-flaky --allow-list .testlens-allow
Analysed 20 runs, 412 tests (3 files skipped: invalid XML)

Flaky (new)        pass rate   runs   flips   median
  search::fuzzy        55%       20      9     0.84s
Regressed
  checkout::tax        since run 17          0.12s
Known flaky (allow-listed)
  login::sso_redirect  70%       20      6     2.10s   QA-412

Slowest tests: login::sso_redirect 2.10s, export::pdf 1.95s, search::fuzzy 0.84s
error: 2 new problems found (exit code 1)

$ testlens reports/ --json | jq '.flaky[] | .id'
"search::fuzzy"
"login::sso_redirect"