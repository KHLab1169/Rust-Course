# Read a whole folder

Write fn load_dir(path: &Path) -> anyhow::Result<Vec<Vec<CaseResult>>> that parses every .xml file in a folder (one run per file), sorted by file name, adding the file name as context to any parse error. Test it with a temporary folder.

## Hints

- std::fs::read_dir gives entries; keep those whose extension is xml.
- Sort the paths so runs are in a predictable order.
- .with_context(|| format!("parsing {}", p.display()))

## Explanation

Collecting an iterator of Result into Result<Vec<_>> stops at the first error, and the context names the exact file. For nested folders, the walkdir crate replaces read_dir.

## Checklist

- Write fn load_dir(path: &Path) -> anyhow::Result<Vec<Vec<CaseResult>>> that parses every .xml file in a folder (one run per file), sorted by file name, adding the file name as context to any parse error
- Test it with a temporary folder
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
