//! Hidden tests for exercise 12.4a, "Wire up ignore_case".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn config(ignore_case: bool) -> Config {
    Config { query: String::from("rUsT"), file_path: String::new(), ignore_case }
}

const TEXT: &str = "Rust:\nsafe, fast, productive.\nTrust me.";

/// Build reads the arguments
#[test]
fn case_01() {
    let c = Config::build(&args(&["minigrep", "to", "poem.txt"])).expect("three arguments should be Ok");
    assert_eq!((c.query.as_str(), c.file_path.as_str()), ("to", "poem.txt"), "query and file_path");
    assert_eq!(Config::build(&args(&["minigrep", "to"])).err(), Some("not enough arguments"), "two arguments");
}

/// IGNORE_CASE turns it on
#[test]
fn case_02() {
    // The tests run one at a time, so changing the environment here is safe.
    unsafe { std::env::set_var("IGNORE_CASE", "1") };
    let on = Config::build(&args(&["minigrep", "to", "poem.txt"])).unwrap().ignore_case;
    unsafe { std::env::remove_var("IGNORE_CASE") };
    let off = Config::build(&args(&["minigrep", "to", "poem.txt"])).unwrap().ignore_case;
    assert!(on, "with IGNORE_CASE set, ignore_case should be true");
    assert!(!off, "with IGNORE_CASE unset, ignore_case should be false");
}

/// Case-insensitive search
#[test]
fn case_03() {
    assert_eq!(search_case_insensitive("rUsT", TEXT), vec!["Rust:", "Trust me."], "search_case_insensitive(\"rUsT\", ...)");
}

/// matching_lines follows the setting
#[test]
fn case_04() {
    assert_eq!(matching_lines(&config(true), TEXT), vec!["Rust:", "Trust me."], "with ignore_case true");
    assert!(matching_lines(&config(false), TEXT).is_empty(), "with ignore_case false, rUsT matches nothing");
}

/// Errors go to standard error
// forbid: [["\\bprintln!\\([^;]*\\);\\s*process::exit", "an error message printed with println! (use eprintln! so it goes to standard error)"]]
