# Read a whole folder

Write fn load_dir(path: &Path) -> anyhow::Result<Vec<Vec<CaseResult>>> that parses every .xml file in a folder (one run per file), sorted by file name, adding the file name as context to any parse error. Test it with a temporary folder.

Write the folder walk here first, with the parser passed in as a function and plain String errors, so the tests can run it on folders of their own. Then, in your own project, write load_dir with parse_junit and anyhow's with_context, and your own test.

Specification:
- pub fn load_runs<T>(path: &Path, parse: impl Fn(&str) -> Result<T, String>) -> Result<Vec<T>, String> reads every file in the folder whose extension is xml, gives each file's text to parse, and returns the results in file-name order.
- When parse fails, load_runs returns Err with a message that names the file and keeps the parser's message.
- When the folder or a file can't be read, load_runs returns Err too.

Examples:
- A folder with b.xml and a.xml gives [parse(text of a.xml), parse(text of b.xml)].
- If b.xml can't be parsed, the message could be "parsing /tmp/reports/b.xml: unexpected end of file".

Edge cases: files that aren't .xml are ignored. A folder with no .xml file gives an empty Vec.

## Hints

- std::fs::read_dir gives entries; keep those whose extension is xml.
- Sort the paths so runs are in a predictable order.
- Here: .map_err(|e| format!("parsing {}: {e}", p.display())). In your project: .with_context(|| format!("parsing {}", p.display()))

## Explanation

Collecting an iterator of Result into Result<Vec<_>> stops at the first error, and the context names the exact file. For nested folders, the walkdir crate replaces read_dir.

## Checklist

- Write fn load_dir(path: &Path) -> anyhow::Result<Vec<Vec<CaseResult>>> that parses every .xml file in a folder (one run per file), sorted by file name, adding the file name as context to any parse error
- Files that aren't .xml are ignored, and the runs come back in file-name order
- A test with one broken file finds its name in the error
- Test it with a temporary folder
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
