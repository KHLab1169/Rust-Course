//! Hidden tests for exercise A4.1b, "Walk the error chain".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Two levels
#[test]
fn case_01() {
    let err = Outer("x1".parse::<u16>().unwrap_err());
    assert_eq!(report(&err), "invalid configuration\n  caused by: invalid digit found in string", "report of Outer wrapping a ParseIntError");
}

/// No source
#[test]
fn case_02() {
    let err = "".parse::<u8>().unwrap_err();
    assert_eq!(report(&err), "cannot parse integer from empty string", "report of a ParseIntError on its own");
}

/// Three levels
#[test]
fn case_03() {
    #[derive(Debug)]
    struct Top(Outer);
    impl fmt::Display for Top {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "could not start")
        }
    }
    impl Error for Top {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }
    let err = Top(Outer("99999".parse::<u16>().unwrap_err()));
    assert_eq!(
        report(&err),
        "could not start\n  caused by: invalid configuration\n  caused by: number too large to fit in target type",
        "report of a three-level chain"
    );
}
