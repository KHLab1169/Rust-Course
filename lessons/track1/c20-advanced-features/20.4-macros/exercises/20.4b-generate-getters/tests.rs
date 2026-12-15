//! Hidden tests for exercise 20.4b, "Generate getters".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Config's getters
#[test]
fn case_01() {
    let c = Config { host: "localhost".into(), port: 8080, verbose: true };
    assert_eq!(c.host(), "localhost", "c.host()");
    assert_eq!(*c.port(), 8080, "*c.port()");
    assert!(*c.verbose(), "*c.verbose()");
}

/// Another struct, with a trailing comma
#[test]
fn case_02() {
    getters!(Point { x: i32, y: i32, });
    let p = Point { x: 3, y: -4 };
    assert_eq!((*p.x(), *p.y()), (3, -4), "the getters of a Point with x 3 and y -4");
}
