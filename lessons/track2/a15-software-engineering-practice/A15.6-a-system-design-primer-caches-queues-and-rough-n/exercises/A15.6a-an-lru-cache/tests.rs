//! Hidden tests for exercise A15.6a, "An LRU cache".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Get and put
#[test]
fn case_01() {
    let mut c = LruCache::new(2);
    assert!(c.is_empty());
    assert_eq!(c.get(&"a"), None);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.get(&"a"), Some(&1));
    assert_eq!(c.get(&"b"), Some(&2));
    c.put("a", 10);
    assert_eq!(c.get(&"a"), Some(&10), "put replaces the value");
    assert_eq!(c.len(), 2);
}

/// The least recently used entry is dropped
#[test]
fn case_02() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    c.get(&"a");
    c.put("c", 3);
    assert_eq!(c.get(&"b"), None, "b was used least recently");
    assert_eq!(c.get(&"a"), Some(&1));
    assert_eq!(c.get(&"c"), Some(&3));
    assert_eq!(c.len(), 2);
    c.put("a", 5);
    c.put("d", 4);
    assert_eq!(c.get(&"c"), None, "put also counts as a use, so c is now the oldest");
    assert_eq!(c.get(&"a"), Some(&5));
}

/// Hits, misses and the hit rate
#[test]
fn case_03() {
    let mut c = LruCache::new(2);
    assert_eq!(c.hit_rate(), 0.0);
    c.put(1, "one");
    c.get(&1);
    c.get(&9);
    c.get(&1);
    c.get(&8);
    assert_eq!((c.hits, c.misses), (2, 2));
    assert_eq!(c.hit_rate(), 0.5);
}

/// Capacity one
#[test]
fn case_04() {
    let mut c = LruCache::new(1);
    c.put("x".to_string(), 1);
    c.put("y".to_string(), 2);
    assert_eq!(c.len(), 1);
    assert_eq!(c.get(&"x".to_string()), None);
    assert_eq!(c.get(&"y".to_string()), Some(&2));
}

/// Zero capacity is refused
#[test]
#[should_panic(expected = "capacity")]
fn case_05() {
    let _ = LruCache::<u8, u8>::new(0);
}
