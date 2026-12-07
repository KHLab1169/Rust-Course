"""Weekly chapter challenges for Track 1: one bigger exercise per chapter that mixes its lessons.
Each one uses only what that chapter and the ones before it teach."""

from ..rspec import EXERCISES, ex


def ch(lid, title, *a, **k):
    ex(lid, title, *a, eid=lid + "x", **k)
    EXERCISES[-1]["title"] = "Weekly challenge: " + title
    EXERCISES[-1]["chapter"] = lid.split(".")[0]


# ---------------------------------------------------------------- chapter 3
ch(
    "3.5",
    "FizzBuzz, counted",
    "This challenge mixes chapter 3: a function, a for loop over a range, if/else and a tuple.\n\n"
    "Write fizz_counts(n) that looks at every number from 1 to n and returns a tuple (fizz, buzz, fizzbuzz):\n"
    "- fizz counts numbers divisible by 3 but not 5\n- buzz counts numbers divisible by 5 but not 3\n- fizzbuzz counts numbers divisible by both.\n\n"
    "Examples:\n- fizz_counts(15) returns (4, 2, 1)\n- fizz_counts(5) returns (1, 1, 0)\n\n"
    "Edge cases: fizz_counts(0) returns (0, 0, 0).",
    "// Written for you: pub lets the tests use these items. Lesson 7.2 explains it.\n// Replace each todo!() with your code.\n"
    + r"""pub fn fizz_counts(n: u32) -> (u32, u32, u32) {
    todo!()
}
""",
    r"""pub fn fizz_counts(n: u32) -> (u32, u32, u32) {
    let mut fizz = 0;
    let mut buzz = 0;
    let mut both = 0;
    for i in 1..=n {
        if i % 15 == 0 {
            both += 1;
        } else if i % 3 == 0 {
            fizz += 1;
        } else if i % 5 == 0 {
            buzz += 1;
        }
    }
    (fizz, buzz, both)
}
""",
    [
        ("Up to 15", 'assert_eq!(fizz_counts(15), (4, 2, 1), "fizz_counts(15)");'),
        ("Up to 5", 'assert_eq!(fizz_counts(5), (1, 1, 0), "fizz_counts(5)");'),
        ("Zero", 'assert_eq!(fizz_counts(0), (0, 0, 0), "fizz_counts(0)");'),
        ("Up to 100", 'assert_eq!(fizz_counts(100), (27, 14, 6), "fizz_counts(100)");'),
    ],
    [
        ("for i in 1..=n", "for i in 1..n"),
        (
            "if i % 15 == 0 {\n            both += 1;\n        } else if i % 3 == 0",
            "if i % 3 == 0 {\n            fizz += 1;\n        } else if i % 15 == 0",
        ),
    ],
    [
        "Keep three mut counters and loop with for i in 1..=n (the = includes n).",
        "Test the both-case first: i % 15 == 0. Otherwise a multiple of 15 is caught by the % 3 test.",
        "The last line is the tuple (fizz, buzz, both), with no semicolon.",
    ],
    "The order of the tests is the whole puzzle: the most specific case has to come first. 1..n would stop before n, so fizz_counts(15) would miss the 15.",
)

# ---------------------------------------------------------------- chapter 4
ch(
    "4.4",
    "The longest word, as a slice",
    "This challenge mixes chapter 4: borrowing a &str and returning a slice of it, like first_word in lesson 4.4.\n\n"
    "Write longest_word(text) that returns the longest word in text as a slice of text (no new String).\n\n"
    "Specification:\n- Words are separated by single spaces.\n- If several words tie, return the first.\n\n"
    'Examples:\n- longest_word("the quick brown fox") returns "quick"\n- longest_word("hi") returns "hi"\n\n'
    'Edge cases: an empty text returns "".',
    "// Written for you: pub lets the tests use these items. Lesson 7.2 explains it.\n// Replace each todo!() with your code.\n"
    + r"""pub fn longest_word(text: &str) -> &str {
    todo!()
}
""",
    r"""pub fn longest_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut best = &text[0..0];
    let mut start = 0;
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            if i - start > best.len() {
                best = &text[start..i];
            }
            start = i + 1;
        }
    }
    if text.len() - start > best.len() {
        best = &text[start..];
    }
    best
}
""",
    [
        (
            "A sentence",
            'assert_eq!(longest_word("the quick brown fox"), "quick", "longest_word(\\"the quick brown fox\\")");',
        ),
        ("One word", 'assert_eq!(longest_word("hi"), "hi", "longest_word(\\"hi\\")");'),
        (
            "Longest at the end",
            'assert_eq!(longest_word("a bb ccc"), "ccc", "longest_word(\\"a bb ccc\\")");',
        ),
        (
            "Ties keep the first",
            'assert_eq!(longest_word("abc xyz ab"), "abc", "longest_word(\\"abc xyz ab\\")");',
        ),
        ("Empty", 'assert_eq!(longest_word(""), "", "longest_word(\\"\\")");'),
    ],
    [
        ("    if text.len() - start > best.len() {\n        best = &text[start..];\n    }\n", ""),
        ("if i - start > best.len()", "if i - start >= best.len()"),
    ],
    [
        "Walk the bytes with for (i, &item) in bytes.iter().enumerate(), as first_word does.",
        "Remember where the current word started; at each space, compare i - start with the best length so far.",
        "After the loop, the last word has no space after it: compare it too. Slices like &text[start..i] borrow from text.",
    ],
    "Returning &str tied to the input means the caller gets a view into its own text, with no allocation. The last word is the classic miss: it is only finished by the end of the text, not by a space.",
)

# ---------------------------------------------------------------- chapter 5
ch(
    "5.3",
    "Rectangles with methods",
    "This challenge mixes chapter 5: a struct, methods that borrow self, and an associated function.\n\n"
    "Complete the Rect struct's impl block.\n\n"
    "Specification:\n- area() and perimeter() return u32.\n- can_hold(&other) is true if other fits strictly inside (both sides smaller).\n"
    "- Rect::square(size) builds a square.\n\n"
    "Examples:\n- Rect { width: 3, height: 4 }.area() is 12 and perimeter() is 14\n- Rect::square(5).can_hold(&Rect { width: 4, height: 2 }) is true\n\n"
    "Edge cases: a rectangle can't hold one of the same size.",
    "// Written for you: pub lets the tests use these items. Lesson 7.2 explains it.\n// Replace each todo!() with your code.\n"
    + r"""struct Rect {
    width: u32,
    height: u32,
}

impl Rect {
    pub fn area(&self) -> u32 {
        todo!()
    }

    pub fn perimeter(&self) -> u32 {
        todo!()
    }

    pub fn can_hold(&self, other: &Rect) -> bool {
        todo!()
    }

    pub fn square(size: u32) -> Rect {
        todo!()
    }
}
""",
    r"""struct Rect {
    width: u32,
    height: u32,
}

impl Rect {
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    pub fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }

    pub fn can_hold(&self, other: &Rect) -> bool {
        self.width > other.width && self.height > other.height
    }

    pub fn square(size: u32) -> Rect {
        Rect { width: size, height: size }
    }
}
""",
    [
        (
            "Area and perimeter",
            'let r = Rect { width: 3, height: 4 };\nassert_eq!(r.area(), 12, "area of 3 x 4");\nassert_eq!(r.perimeter(), 14, "perimeter of 3 x 4");',
        ),
        ("A square", 'let s = Rect::square(5);\nassert_eq!((s.width, s.height), (5, 5), "Rect::square(5)");'),
        (
            "can_hold",
            'assert!(Rect::square(5).can_hold(&Rect { width: 4, height: 2 }), "5x5 holds 4x2");\nassert!(!Rect { width: 4, height: 2 }.can_hold(&Rect::square(5)), "4x2 does not hold 5x5");',
        ),
        (
            "Same size",
            'assert!(!Rect::square(3).can_hold(&Rect::square(3)), "a rectangle can\'t hold one of the same size");',
        ),
    ],
    [
        ("2 * (self.width + self.height)", "self.width + self.height"),
        (
            "self.width > other.width && self.height > other.height",
            "self.width >= other.width && self.height >= other.height",
        ),
    ],
    [
        "Methods take &self and read fields with self.width.",
        "can_hold compares both sides with > and joins them with &&.",
        "An associated function has no self: Rect::square(size) returns Rect { width: size, height: size }.",
    ],
    "Borrowing &self lets you call the methods as often as you like without giving the rectangle away. Associated functions like square are Rust's constructors: called on the type, not on a value.",
)

# ---------------------------------------------------------------- chapter 6
ch(
    "6.3",
    "Shapes and maybe-shapes",
    "This challenge mixes chapter 6: an enum with data, match, Option and if let.\n\n"
    "Specification:\n- area(&shape) returns the area as f64: a Circle(r) is PI * r * r (use std::f64::consts::PI), a Rect(w, h) is w * h, a Square(s) is s * s.\n"
    '- describe(maybe) takes an Option<&Shape>: for Some, return "area 12.0" with one decimal ({:.1}); for None, return "no shape".\n\n'
    'Examples:\n- area(&Shape::Rect(3.0, 4.0)) is 12.0\n- describe(Some(&Shape::Circle(1.0))) is "area 3.1"\n- describe(None) is "no shape"',
    "// Replace each todo!() with your code.\n"
    + r"""use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Square(f64),
}

fn area(shape: &Shape) -> f64 {
    todo!()
}

fn describe(maybe: Option<&Shape>) -> String {
    todo!()
}
""",
    r"""use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Square(f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => PI * r * r,
        Shape::Rect(w, h) => w * h,
        Shape::Square(s) => s * s,
    }
}

fn describe(maybe: Option<&Shape>) -> String {
    if let Some(shape) = maybe {
        format!("area {:.1}", area(shape))
    } else {
        String::from("no shape")
    }
}
""",
    [
        (
            "Areas",
            'assert_eq!(area(&Shape::Rect(3.0, 4.0)), 12.0, "Rect(3, 4)");\nassert_eq!(area(&Shape::Square(2.5)), 6.25, "Square(2.5)");\nassert!((area(&Shape::Circle(2.0)) - 4.0 * std::f64::consts::PI).abs() < 1e-9, "Circle(2)");',
        ),
        (
            "describe Some",
            'assert_eq!(describe(Some(&Shape::Circle(1.0))), "area 3.1", "describe(Some(Circle(1)))");\nassert_eq!(describe(Some(&Shape::Rect(3.0, 4.0))), "area 12.0", "describe(Some(Rect(3, 4)))");',
        ),
        ("describe None", 'assert_eq!(describe(None), "no shape", "describe(None)");'),
    ],
    [
        ("Shape::Square(s) => s * s,", "Shape::Square(s) => s * 4.0,"),
        ('format!("area {:.1}", area(shape))', 'format!("area {}", area(shape))'),
    ],
    [
        "match on shape with one arm per variant; the arm binds the data, like Shape::Rect(w, h).",
        "match must cover every variant, which is how Rust stops you forgetting Square.",
        "In describe, if let Some(shape) = maybe { ... } else { ... } handles both cases.",
    ],
    "Putting the data inside the enum variants means a Rect can't exist without its two sides. match checks every variant is handled; if let is the short form when you only care about one pattern.",
)

# ---------------------------------------------------------------- chapter 8
ch(
    "8.3",
    "The most common word",
    "This challenge mixes chapter 8: a HashMap of counts, String and &str, and a Vec.\n\n"
    "Write counts(text) and most_common(text).\n\n"
    "Specification:\n- Words are separated by whitespace and compared in lower case.\n- counts returns a HashMap<String, usize> of word to count.\n"
    "- most_common returns Some((word, count)) for the most frequent word, or None for an empty text. For a tie, return the word that comes first alphabetically.\n\n"
    'Examples:\n- most_common("the cat The dog") returns Some(("the".to_string(), 2))\n- most_common("b a") returns Some(("a".to_string(), 1))\n\n'
    'Edge cases: most_common("") returns None.',
    r"""use std::collections::HashMap;

pub fn counts(text: &str) -> HashMap<String, usize> {
    todo!()
}

pub fn most_common(text: &str) -> Option<(String, usize)> {
    todo!()
}
""",
    r"""use std::collections::HashMap;

pub fn counts(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word.to_lowercase()).or_insert(0);
        *count += 1;
    }
    map
}

pub fn most_common(text: &str) -> Option<(String, usize)> {
    let mut best: Option<(String, usize)> = None;
    for (word, count) in counts(text) {
        let better = match &best {
            None => true,
            Some((w, c)) => count > *c || (count == *c && word < *w),
        };
        if better {
            best = Some((word, count));
        }
    }
    best
}
""",
    [
        (
            "Counts",
            'let c = counts("the cat The dog");\nassert_eq!(c.get("the"), Some(&2), "\\"the\\" appears twice");\nassert_eq!(c.get("cat"), Some(&1));\nassert_eq!(c.len(), 3, "three different words");',
        ),
        ("Most common", 'assert_eq!(most_common("the cat The dog"), Some(("the".to_string(), 2)));'),
        (
            "Ties are alphabetical",
            'assert_eq!(most_common("b a c a b"), Some(("a".to_string(), 2)));\nassert_eq!(most_common("b a"), Some(("a".to_string(), 1)));',
        ),
        ("Empty", 'assert_eq!(most_common(""), None, "most_common(\\"\\")");'),
    ],
    [
        ("map.entry(word.to_lowercase())", "map.entry(word.to_string())"),
        ("count > *c || (count == *c && word < *w)", "count > *c || (count == *c && word > *w)"),
    ],
    [
        "entry(key).or_insert(0) gives a &mut to the count; add 1 through *count += 1.",
        "Loop over counts(text) and keep the best (word, count) in an Option.",
        "A pair is better if its count is higher, or equal with a word that is smaller (word < other).",
    ],
    "entry().or_insert() is the idiomatic counter: one lookup that inserts when missing. A HashMap has no order, so the tie-break has to be explicit or the answer would change from run to run.",
)

# ---------------------------------------------------------------- chapter 9
ch(
    "9.3",
    "Parse settings with Result and ?",
    "This challenge mixes chapter 9: returning Result, custom error messages and the ? operator.\n\n"
    "Specification:\n- parse_line(line) splits key=value and returns Ok((key, number)) with key trimmed and value parsed as i32.\n"
    '- Errors (as String): no = gives "missing ="; an empty key gives "empty key"; a value that isn\'t a number gives "bad number: VALUE" (value trimmed).\n'
    "- total(lines) parses every line with ? and returns the sum of the values, or the first error.\n\n"
    'Examples:\n- parse_line(" width = 80") returns Ok(("width".to_string(), 80))\n- parse_line("depth=deep") returns Err("bad number: deep".to_string())\n- total(&["a=1", "b=2"]) returns Ok(3)\n\n'
    "Edge cases: total(&[]) returns Ok(0).",
    r"""pub fn parse_line(line: &str) -> Result<(String, i32), String> {
    todo!()
}

pub fn total(lines: &[&str]) -> Result<i32, String> {
    todo!()
}
""",
    r"""pub fn parse_line(line: &str) -> Result<(String, i32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(String::from("missing ="));
    };
    let key = key.trim();
    if key.is_empty() {
        return Err(String::from("empty key"));
    }
    let value = value.trim();
    match value.parse::<i32>() {
        Ok(n) => Ok((key.to_string(), n)),
        Err(_) => Err(format!("bad number: {value}")),
    }
}

pub fn total(lines: &[&str]) -> Result<i32, String> {
    let mut sum = 0;
    for line in lines {
        let (_, n) = parse_line(line)?;
        sum += n;
    }
    Ok(sum)
}
""",
    [
        ("A good line", 'assert_eq!(parse_line(" width = 80"), Ok(("width".to_string(), 80)));'),
        (
            "Errors",
            'assert_eq!(parse_line("width 80"), Err("missing =".to_string()));\nassert_eq!(parse_line(" =3"), Err("empty key".to_string()));\nassert_eq!(parse_line("depth=deep"), Err("bad number: deep".to_string()));',
        ),
        ("Total", 'assert_eq!(total(&["a=1", "b=2", "c=-4"]), Ok(-1));\nassert_eq!(total(&[]), Ok(0));'),
        (
            "Total stops at the first error",
            'assert_eq!(total(&["a=1", "oops", "b=x"]), Err("missing =".to_string()));',
        ),
    ],
    [
        (
            '    let key = key.trim();\n    if key.is_empty() {\n        return Err(String::from("empty key"));\n    }\n',
            "    let key = key.trim();\n",
        ),
        ('Err(_) => Err(format!("bad number: {value}")),', "Err(_) => Ok((key.to_string(), 0)),"),
    ],
    [
        "split_once('=') returns an Option of the two halves; let ... else returns the missing = error.",
        "Trim both halves; check the key before parsing the value.",
        "value.parse::<i32>() gives a Result: match it to build your own message. In total, parse_line(line)? hands any error straight back.",
    ],
    "Each failure gets its own message, so the caller can tell the user exactly what is wrong. The ? operator keeps total short: the first bad line ends the function with that line's error.",
)

# ---------------------------------------------------------------- chapter 10
ch(
    "10.4",
    "A generic maximum and a trait with a default",
    "This challenge mixes chapter 10: a generic function with a bound, returning a reference, and a trait with a default method.\n\n"
    "Specification:\n- largest(list) works for any T: PartialOrd and returns Option<&T>: the first largest item, or None for an empty slice.\n"
    '- The trait Describe has name(&self) -> String (required) and describe(&self) -> String with a default body returning "This is NAME."\n'
    '- Implement Describe for Dog (name is its field) using the default describe, and for Robot overriding describe to return "Beep. I am MODEL."\n\n'
    'Examples:\n- largest(&[3, 9, 2]) is Some(&9); largest(&["pear", "apple"]) is Some(&"pear")\n- Dog { name: "Rex".to_string() }.describe() is "This is Rex."',
    r"""pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    todo!()
}

pub trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        todo!()
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Robot {
    pub model: String,
}

impl Describe for Dog {
    fn name(&self) -> String {
        todo!()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        todo!()
    }
}
""",
    r"""pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    let mut best = list.first()?;
    for item in list {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

pub trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        format!("This is {}.", self.name())
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Robot {
    pub model: String,
}

impl Describe for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        self.model.clone()
    }

    fn describe(&self) -> String {
        format!("Beep. I am {}.", self.model)
    }
}
""",
    [
        (
            "Numbers",
            "assert_eq!(largest(&[3, 9, 2]), Some(&9));\nassert_eq!(largest(&[1.5, -2.0]), Some(&1.5));",
        ),
        (
            "Strings and empty",
            'assert_eq!(largest(&["pear", "apple"]), Some(&"pear"));\nlet empty: [i32; 0] = [];\nassert_eq!(largest(&empty), None);',
        ),
        (
            "Default describe",
            'let d = Dog { name: "Rex".to_string() };\nassert_eq!(d.describe(), "This is Rex.");',
        ),
        (
            "Overridden describe",
            'let r = Robot { model: "R2".to_string() };\nassert_eq!(r.name(), "R2");\nassert_eq!(r.describe(), "Beep. I am R2.");',
        ),
    ],
    [
        ("if item > best {", "if item < best {"),
        ('format!("This is {}.", self.name())', 'String::from("This is it.")'),
    ],
    [
        "list.first()? returns None early for an empty slice, otherwise a reference to the first item.",
        "Compare references with >: PartialOrd works through &T.",
        'A default method can call required ones: format!("This is {}.", self.name()).',
    ],
    "Returning Option<&T> avoids copying and handles the empty case honestly. A default method written once in the trait serves every type that doesn't override it, while Robot shows overriding is just writing the method again.",
)

# ---------------------------------------------------------------- chapter 13
ch(
    "13.3",
    "A pass list with iterators",
    "This challenge mixes chapter 13: closures and iterator adaptors (filter, map, collect) and sorting with a key closure.\n\n"
    "Write pass_list(scores, pass_mark) that takes a slice of (name, score) pairs and returns the lines for everyone at or above pass_mark.\n\n"
    'Specification:\n- Each line is "NAME: SCORE".\n- Sort from highest score to lowest; equal scores keep their original order (Rust\'s sort is stable).\n\n'
    'Examples:\n- pass_list(&[("ana", 72), ("bo", 40), ("cy", 91)], 50) returns ["cy: 91", "ana: 72"]\n\n'
    "Edge cases: nobody passing returns an empty Vec.",
    r"""pub fn pass_list(scores: &[(&str, u32)], pass_mark: u32) -> Vec<String> {
    todo!()
}
""",
    r"""pub fn pass_list(scores: &[(&str, u32)], pass_mark: u32) -> Vec<String> {
    let mut passed: Vec<&(&str, u32)> = scores.iter().filter(|(_, s)| *s >= pass_mark).collect();
    passed.sort_by_key(|p| std::cmp::Reverse(p.1));
    passed.iter().map(|(name, score)| format!("{name}: {score}")).collect()
}
""",
    [
        (
            "Example",
            'assert_eq!(pass_list(&[("ana", 72), ("bo", 40), ("cy", 91)], 50), vec!["cy: 91", "ana: 72"]);',
        ),
        ("Pass mark is inclusive", 'assert_eq!(pass_list(&[("dee", 50)], 50), vec!["dee: 50"]);'),
        (
            "Stable ties",
            'assert_eq!(pass_list(&[("x", 60), ("y", 80), ("z", 60)], 0), vec!["y: 80", "x: 60", "z: 60"]);',
        ),
        ("Nobody passes", 'assert!(pass_list(&[("bo", 10)], 50).is_empty());'),
    ],
    [("*s >= pass_mark", "*s > pass_mark"), ("std::cmp::Reverse(p.1)", "p.1")],
    [
        "scores.iter().filter(|(_, s)| *s >= pass_mark) keeps the passing pairs; collect them into a Vec.",
        "passed.sort_by_key(|p| std::cmp::Reverse(p.1)) sorts by score, highest first: Reverse flips the order of whatever it wraps.",
        'Finish with .iter().map(|(name, score)| format!("{name}: {score}")).collect().',
    ],
    "Each step says what it does: filter, sort, format. Wrapping the key in std::cmp::Reverse is the idiomatic way to sort descending, and because the sort is stable, equal scores stay in their original order.",
)

# ---------------------------------------------------------------- chapter 16
ch(
    "16.3",
    "Sum in parallel with threads",
    "This challenge mixes chapter 16: spawning threads, moving data into them and joining their results.\n\n"
    "Write parallel_sum(data, parts) that splits data into parts chunks, sums each chunk on its own thread, and adds the results.\n\n"
    "Specification:\n- Use std::thread::spawn with a move closure, and join every handle.\n- parts is at least 1; chunks may be uneven (use chunks(size) with size rounded up).\n\n"
    "Examples:\n- parallel_sum(vec![1, 2, 3, 4, 5], 2) returns 15\n- parallel_sum((1..=1000).collect(), 4) returns 500500\n\n"
    "Edge cases: an empty Vec returns 0.",
    r"""use std::thread;

pub fn parallel_sum(data: Vec<u64>, parts: usize) -> u64 {
    todo!()
}
""",
    r"""use std::thread;

pub fn parallel_sum(data: Vec<u64>, parts: usize) -> u64 {
    if data.is_empty() {
        return 0;
    }
    let size = data.len().div_ceil(parts);
    let mut handles = Vec::new();
    for chunk in data.chunks(size) {
        let chunk = chunk.to_vec();
        handles.push(thread::spawn(move || chunk.iter().sum::<u64>()));
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}
""",
    [
        ("Small", "assert_eq!(parallel_sum(vec![1, 2, 3, 4, 5], 2), 15);"),
        ("A thousand", "assert_eq!(parallel_sum((1..=1000).collect(), 4), 500500);"),
        ("More parts than items", "assert_eq!(parallel_sum(vec![7, 8], 5), 15);"),
        ("Empty", "assert_eq!(parallel_sum(Vec::new(), 3), 0);"),
    ],
    [
        (
            "handles.into_iter().map(|h| h.join().unwrap()).sum()",
            "handles.into_iter().map(|h| h.join().unwrap()).max().unwrap_or(0)",
        ),
        ("let size = data.len().div_ceil(parts);", "let size = data.len() / parts;"),
    ],
    [
        "data.len().div_ceil(parts) gives a chunk size that covers everything.",
        "For each chunk, copy it with to_vec() and move it into thread::spawn(move || ...).",
        "Collect the JoinHandles in a Vec, then join each one and sum the results.",
    ],
    "Moving an owned copy into each thread satisfies the borrow checker without Arc, because no thread outlives its data. Joining every handle both waits for the work and returns each partial sum.",
)
