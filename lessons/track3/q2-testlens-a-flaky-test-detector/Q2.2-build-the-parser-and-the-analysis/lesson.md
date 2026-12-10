# Build the parser and the analysis

Parse JUnit XML with roxmltree into CaseResult values, then aggregate results across runs into per-test statistics with flaky and broken classification.

## Idea

With the model defined, the work is parsing and aggregation. **roxmltree** is a fast, read-only XML parser that builds a tree you can query: `Document::parse(text)?` then `doc.descendants().filter(|n| n.has_tag_name("testcase"))`, reading attributes with `node.attribute("name")` and checking children for `failure`, `error` and `skipped`. It returns a descriptive error for malformed files (with a position for most syntax errors), which the tool should report with the file name and then **skip** rather than abort: one corrupted artefact shouldn't hide the other 49 runs.

Aggregation folds every run into per-test statistics: a `HashMap<String, TestStats>` where each entry collects the verdict history (in run order), pass/fail counts and durations. From those, compute each test's classification, pass rate and **median duration**, and also suite-level facts a QA lead cares about, such as the slowest tests.

Parsing must be robust to real-world variations: nested `<testsuites>`, missing `time` attributes, `time` values with commas in some locales, `<error>` used instead of `<failure>`, and `<system-out>` noise. Tests with small inline XML documents pin each variation down.

## How

- `roxmltree::Document::parse(&text)?`; iterate `descendants()` for `testcase` nodes.
- `attribute("time").and_then(|t| t.parse().ok()).unwrap_or(0.0)` for optional numbers.
- Report and skip malformed files; never abort the whole analysis.
- Fold runs into `HashMap<String, TestStats>` keeping history in order.
- Derive classifications, pass rates and medians from the stats.

## Common mistakes

**Aborting on the first bad report.** Report it with its position and continue with the rest.

**Treating only `<failure>` as failed.** `<error>` is a failure too.

**Losing run order.** Classification depends on the sequence; keep histories ordered.

## Key points

- roxmltree parses XML into a queryable tree with descriptive errors.
- Be lenient with real-world variations and test each one.
- Aggregate runs into per-test histories, counts and durations.
- Skip bad inputs, never the whole analysis.
