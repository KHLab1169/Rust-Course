# Owned or borrowed for threads

The starter's spawn_all doesn't compile: it moves a &str borrowed from the caller into thread::spawn. Fix it by moving an owned String into each thread, and explain the error in a comment.

Specification:
- fn spawn_all(names: &[&str]) -> Vec<JoinHandle<usize>> starts one thread per name, in order. Each thread returns the length of its name in bytes.
- Each thread owns a String copy of its name.
- Add a comment saying why the &str couldn't go into the thread: it isn't graded.

Examples:
- Joining spawn_all(&["ada", "grace"]) gives [3, 5].

Edge cases: spawn_all(&[]) returns no handles. Lengths are in bytes: "é" has length 2.

## Hints

- thread::spawn needs F: 'static, and a &str borrowed from the caller is not.
- Convert with let owned = name.to_string(); before spawning.
- Collect the handles and join them in the test.

## Explanation

The borrowed &str might be gone by the time the thread runs, so the 'static bound rejects it. Owning the data (or using thread::scope, which waits) are the two standard fixes.
