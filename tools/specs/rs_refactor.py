"""Refactoring exercises: the starter works but is written the long way. Keep the tests passing and
clean it up; a static check (rsgrade "forbid" cases) confirms the clean-up."""

from ..rspec import EXERCISES, ex


def rf(lid, title, prompt, messy, clean, cases, forbid, hints, explain, bad=()):
    ex(
        lid,
        title,
        prompt,
        messy,
        clean,
        cases,
        [messy] + list(bad),
        hints,
        explain,
        eid=lid + "r",
        loose=True,
    )
    e = EXERCISES[-1]
    e["title"] = "Refactor: " + title
    e["spec"]["cases"].append({"name": "Cleaned up", "forbid": forbid})


rf(
    "8.3",
    "Tidy the word helpers",
    "This code works and its tests pass. Your job is to make it read the way experienced Rust developers write it, "
    "without changing what it does.\n\n"
    'Clean up:\n- Loop over a slice with for w in words, not words.iter().\n- Make an empty String with String::new(), not String::from("").\n\n'
    "The tests check the behaviour stays the same, and a last check reads your code for the two patterns.",
    r"""use std::collections::HashMap;

pub fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in words.iter() {
        let mut key = String::from("");
        key.push_str(w);
        map.insert(key, w.len());
    }
    map
}

pub fn shout_all(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for w in words.iter() {
        let mut s = String::from("");
        s.push_str(&w.to_uppercase());
        s.push('!');
        out.push(s);
    }
    out
}
""",
    r"""use std::collections::HashMap;

pub fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in words {
        map.insert(w.to_string(), w.len());
    }
    map
}

pub fn shout_all(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for w in words {
        let mut s = String::new();
        s.push_str(&w.to_uppercase());
        s.push('!');
        out.push(s);
    }
    out
}
""",
    [
        (
            "Lengths",
            'let m = word_lengths(&["hi", "rust"]);\nassert_eq!(m.get("rust"), Some(&4));\nassert_eq!(m.len(), 2);',
        ),
        (
            "Shouting",
            'assert_eq!(shout_all(&["hi", "you"]), vec!["HI!", "YOU!"]);\nassert!(shout_all(&[]).is_empty());',
        ),
    ],
    [
        [r"\bfor\s+[^{]+?\s+in\s+\w+\.iter\(\)", "a for loop over words.iter() (write for w in words)"],
        [r'String::from\(""\)', 'String::from("") (write String::new())'],
    ],
    [
        "A for loop over a slice reference already borrows each item: for w in words.",
        "String::new() makes an empty String without a literal.",
        "In word_lengths, w.to_string() makes the key in one step, so the empty String isn't needed at all.",
    ],
    "for w in words and words.iter() do the same thing; the shorter form is what most Rust code uses. "
    "String::new() says empty at a glance, and building the key with to_string() removes two lines.",
)

rf(
    "9.3",
    "Let ? handle the errors",
    "This code works and its tests pass, but every error goes through a hand-written match.\n\n"
    "Clean up:\n- Replace each match that returns Err(e) unchanged with the ? operator.\n\n"
    "The tests check the behaviour stays the same, and a last check reads your code for the pattern.",
    r"""use std::num::ParseIntError;

pub fn parse_pair(s: &str) -> Result<(i32, i32), ParseIntError> {
    let mut parts = s.split(',');
    let a = match parts.next().unwrap_or("").trim().parse::<i32>() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let b = match parts.next().unwrap_or("").trim().parse::<i32>() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    Ok((a, b))
}

pub fn sum_pairs(lines: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for line in lines {
        let (a, b) = match parse_pair(line) {
            Ok(p) => p,
            Err(e) => return Err(e),
        };
        total += a + b;
    }
    Ok(total)
}
""",
    r"""use std::num::ParseIntError;

pub fn parse_pair(s: &str) -> Result<(i32, i32), ParseIntError> {
    let mut parts = s.split(',');
    let a = parts.next().unwrap_or("").trim().parse::<i32>()?;
    let b = parts.next().unwrap_or("").trim().parse::<i32>()?;
    Ok((a, b))
}

pub fn sum_pairs(lines: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for line in lines {
        let (a, b) = parse_pair(line)?;
        total += a + b;
    }
    Ok(total)
}
""",
    [
        ("A pair", 'assert_eq!(parse_pair(" 3, 4"), Ok((3, 4)));'),
        ("A bad pair", 'assert!(parse_pair("3,x").is_err());\nassert!(parse_pair("").is_err());'),
        (
            "Sums",
            'assert_eq!(sum_pairs(&["1,2", "3,4"]), Ok(10));\nassert!(sum_pairs(&["1,2", "oops"]).is_err());\nassert_eq!(sum_pairs(&[]), Ok(0));',
        ),
    ],
    [
        [
            r"Err\(\s*(\w+)\s*\)\s*=>\s*(?:\{\s*)?return\s+Err\(\s*\1",
            "a match that returns Err(e) unchanged (use ?)",
        ]
    ],
    [
        "The ? operator after a Result gives the Ok value, or returns the Err from the function straight away.",
        "parse::<i32>() returns Result<i32, ParseIntError>, the same error type the functions return, so ? fits as is.",
        "let (a, b) = parse_pair(line)?; unpacks the pair and passes any error on.",
    ],
    "Each match was four lines of ceremony around one idea: give me the value or pass the error up. ? says exactly that, "
    "so the functions shrink to what they actually do.",
)

rf(
    "13.3",
    "Turn the loops into iterator chains",
    "These three functions work and their tests pass, but each is a loop with a running list, total or counter.\n\n"
    "Clean up:\n- evens_squared: filter, map and collect.\n- total_len: map and sum.\n- count_long: filter and count.\n\n"
    "The tests check the behaviour stays the same, and a last check makes sure no push, += or for loop is left.",
    r"""pub fn evens_squared(nums: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for n in nums {
        if n % 2 == 0 {
            out.push(n * n);
        }
    }
    out
}

pub fn total_len(words: &[&str]) -> usize {
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}

pub fn count_long(words: &[&str], min: usize) -> usize {
    let mut c = 0;
    for w in words {
        if w.len() >= min {
            c += 1;
        }
    }
    c
}
""",
    r"""pub fn evens_squared(nums: &[i32]) -> Vec<i32> {
    nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).collect()
}

pub fn total_len(words: &[&str]) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_long(words: &[&str], min: usize) -> usize {
    words.iter().filter(|w| w.len() >= min).count()
}
""",
    [
        (
            "Evens squared",
            "assert_eq!(evens_squared(&[1, 2, 3, 4, -2]), vec![4, 16, 4]);\nassert!(evens_squared(&[]).is_empty());",
        ),
        ("Total length", 'assert_eq!(total_len(&["ab", "cde", ""]), 5);'),
        (
            "Count long",
            'assert_eq!(count_long(&["a", "abcd", "abc"], 3), 2);\nassert_eq!(count_long(&[], 1), 0);',
        ),
    ],
    [
        [r"\.push\(", "a push loop (use filter, map and collect)"],
        [r"\+=", "a running total or counter (use sum() or count())"],
        [r"^\s*for\b", "a for loop"],
    ],
    [
        "nums.iter() gives references; filter's closure gets a reference to that, so *n % 2 == 0 reads the number.",
        "map(|w| w.len()).sum() adds the lengths; Rust knows the sum's type from the return type.",
        "filter(|w| w.len() >= min).count() counts the matches without a mut counter.",
    ],
    "Each chain names its steps: keep these, change them, gather them. There is no mutable state to get wrong, "
    "and an off-by-one in a counter simply can't happen.",
)
