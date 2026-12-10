# Recap: testlens: a flaky test detector

## Summary

- JUnit XML is the common format for test results; roxmltree parses it into a tree you can query.
- Model verdicts, results and classifications as enums and structs, and define flaky precisely.
- Aggregate with a HashMap keyed by a stable test id, then sort with total_cmp for floats.
- Collecting Results stops at the first error; anyhow context names the failing file.
- A pure exit-code function turns the tool into a CI quality gate with an allow-list.

## Functions

| Call | What it does |
| --- | --- |
| roxmltree::Document::parse(xml) | Parse XML into a read-only tree. |
| doc.descendants().filter(\|n\| n.has_tag_name("testcase")) | Find elements anywhere. |
| node.attribute("name") | Read an attribute. |
| a.total_cmp(&b) | Total ordering for floats. |
| iter.collect::<Result<Vec<_>>>() | Stop at the first error. |
| std::process::ExitCode | Report the gate result to CI. |

## Next

Q3 builds a log-based intrusion detector.

## Explore further

- Add an HTML report with a pass-rate sparkline per test.
- Detect tests whose duration is trending upwards across runs.

## Repository

testlens

## For your CV

- Built testlens, a Rust CLI that parses JUnit XML from [N] CI runs and classifies flaky versus broken tests, used as a CI quality gate with an allow-list.
- Identified [X] flaky tests in [project], cutting false CI failures by [Y]% after fixes.
