//! Hidden tests for exercise A4.2b, "Wrap a lower layer".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A profile
#[test]
fn case_01() {
    match profile(1, true) {
        Ok(text) => assert_eq!(text, "profile of Noor", "profile(1, true)"),
        Err(e) => panic!("profile(1, true) should be Ok, got Err({e:?})"),
    }
}

/// A storage error is wrapped
#[test]
fn case_02() {
    let e = profile(9, true).expect_err("profile(9, true) should be an error");
    assert!(matches!(e, ServiceError::Storage(StorageError::NotFound(9))), "profile(9, true) should be Storage(NotFound(9)), got {e:?}");
    assert_eq!(e.to_string(), "storage failure", "the message of a Storage error, which leaves the cause to source()");
}

/// The source
#[test]
fn case_03() {
    let e = ServiceError::Storage(StorageError::NotFound(4));
    let source = e.source().expect("source() of a Storage error should be the StorageError, got None");
    assert_eq!(source.downcast_ref::<StorageError>(), Some(&StorageError::NotFound(4)), "source() of Storage(NotFound(4))");
    assert!(ServiceError::NotAuthorized.source().is_none(), "source() of NotAuthorized should be None");
}

/// Not authorised
#[test]
fn case_04() {
    for id in [1, 9] {
        let e = profile(id, false).expect_err("profile should be an error when admin is false");
        assert!(matches!(e, ServiceError::NotAuthorized), "profile({id}, false) should be NotAuthorized, got {e:?}");
        assert_eq!(e.to_string(), "not authorised", "the message of NotAuthorized");
    }
}

/// ? converts
#[test]
fn case_05() {
    fn service_code() -> Result<String, ServiceError> {
        Ok(storage::load(5)?)
    }
    let e = service_code().expect_err("load(5) should fail");
    assert!(matches!(e, ServiceError::Storage(StorageError::NotFound(5))), "a StorageError passed on with ? should become Storage(NotFound(5)), got {e:?}");
}
