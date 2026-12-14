//! Hidden tests for exercise 7.3a, "Tidy the imports".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One nested use statement
// forbid: [["^\\s*use std::collections::\\w+;", "a separate use line for a collection (nest them inside use std::{...})"], ["^\\s*use std::io;", "a separate use line for io (nest it inside use std::{...})"], ["collections::\\*", "a glob import (list the names)"]]
