//! Hidden tests for exercise A14.3b, "Give minigrep a proper CLI".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// The text without its escape codes, and the pieces that were in colour.
fn read_codes(text: &str) -> (String, Vec<String>) {
    let mut parts = text.split("\x1b[");
    let mut plain = parts.next().unwrap_or_default().to_string();
    let mut coloured = Vec::new();
    for part in parts {
        let (code, rest) = part.split_once('m').unwrap_or_else(|| panic!("an escape code has no m at its end in {text:?}"));
        if !code.is_empty() && code != "0" {
            if !rest.is_empty() {
                coloured.push(rest.to_string());
            }
        }
        plain.push_str(rest);
    }
    (plain, coloured)
}

/// When to colour
#[test]
fn case_01() {
    for (choice, terminal, expected) in [
        (Color::Always, true, true),
        (Color::Always, false, true),
        (Color::Never, true, false),
        (Color::Never, false, false),
        (Color::Auto, true, true),
        (Color::Auto, false, false),
    ] {
        assert_eq!(use_color(choice, terminal), expected, "use_color({choice:?}, {terminal})");
    }
}

/// Colours every match
#[test]
fn case_02() {
    for (line, query, matches) in [("to be or not to be", "to", 2), ("so it goes", "it", 1), ("naïve café", "é", 1)] {
        let out = highlight(line, query, true);
        let (plain, coloured) = read_codes(&out);
        assert_eq!(plain, line, "highlight({line:?}, {query:?}, true) without its escape codes");
        assert_eq!(coloured, vec![query.to_string(); matches], "the coloured pieces of highlight({line:?}, {query:?}, true)");
        assert!(out.matches("\x1b[0m").count() >= matches, "each match should be followed by the reset code \\x1b[0m, but the output was {out:?}");
    }
}

/// Without colour
#[test]
fn case_03() {
    assert_eq!(highlight("to be or not to be", "to", false), "to be or not to be", "highlight with color = false");
    assert_eq!(highlight("to be", "xyz", true), "to be", "highlight when nothing matches");
    assert_eq!(highlight("to be", "", true), "to be", "highlight with an empty query");
    assert_eq!(highlight("TO BE", "to", true), "TO BE", "highlight of \"to\" in \"TO BE\"");
}
