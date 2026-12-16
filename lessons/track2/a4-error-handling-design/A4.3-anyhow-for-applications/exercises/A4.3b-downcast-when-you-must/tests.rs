//! Hidden tests for exercise A4.3b, "Downcast when you must".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// An empty name
#[test]
fn case_01() {
    let e = check("").expect_err("check(\"\") should be an error");
    assert_eq!(e.downcast_ref::<ValidationError>(), Some(&ValidationError("name is empty".into())), "the error from check(\"\")");
}

/// A missing file
#[test]
fn case_02() {
    let e = check("no-such-folder/no-such-file").expect_err("check of a file that doesn't exist should be an error");
    assert!(e.downcast_ref::<std::io::Error>().is_some(), "the error for a missing file should be the io::Error itself, got {e:?}");
}

/// A name that exists
#[test]
fn case_03() {
    let folder = std::env::temp_dir().display().to_string();
    if let Err(e) = check(&folder) {
        panic!("check of something that exists should be Ok, got {e:?}");
    }
}

/// Describes by type
#[test]
fn case_04() {
    assert_eq!(describe(&ValidationError("too long".into())), "user mistake: invalid: too long", "describe of a ValidationError");
    let other = std::io::Error::other("invalid: disk label");
    assert_eq!(describe(&other), "system problem: invalid: disk label", "describe of an io::Error whose text starts with \"invalid\"");
}
