//! Hidden tests for exercise A8.5b, "Real HTTP, politely".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Codes
#[test]
fn case_01() {
    for code in [200, 204, 299] {
        assert_eq!(status_for(code), Status::Ok(code), "status_for({code})");
    }
    for code in [199, 301, 404, 500] {
        assert_eq!(status_for(code), Status::Broken(code), "status_for({code})");
    }
}

/// Links in a page
#[test]
fn case_02() {
    let page = r##"<a href="https://a.test/x">a</a> <a href="#top">top</a>
    <a class="big" href="http://b.test">b</a> <a href="/about">about</a> https://not-a-link.test"##;
    assert_eq!(find_urls(page), ["https://a.test/x", "http://b.test"], "the URLs of a page with four links, two of them on the web");
}

/// A plain list
#[test]
fn case_03() {
    assert_eq!(find_urls("https://a.test\n\n# a note\n  http://b.test/y \n"), ["https://a.test", "http://b.test/y"], "the URLs of a plain list with a blank line and a note");
    assert_eq!(find_urls("https://a.test\r\nhttps://b.test\r\n"), ["https://a.test", "https://b.test"], "the URLs of a list with Windows line endings");
}

/// Nothing to find
#[test]
fn case_04() {
    assert!(find_urls("").is_empty(), "an empty file has no URLs");
    assert!(find_urls(r##"<a href="#top">top</a> <a href="mail.html">mail</a>"##).is_empty(), "a page whose links all stay on the site has no URLs to check");
}
